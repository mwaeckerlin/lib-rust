//! Sampling intervals and the validity of recorded values.

/// How the recorder stores a series, in seconds: it reads every `interval` and stores a value
/// when it differs from the last stored one, and at least every `keepalive`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    pub interval: i64,
    pub keepalive: i64,
}

impl Timing {
    /// The longest a stored value holds until the next stored sample: the keepalive plus one
    /// interval, since a round may come up to one interval late.
    pub fn hold(&self) -> i64 {
        self.keepalive.max(1) + self.interval.max(1)
    }

    /// Whether the recorder stores `value` read at `t`, after the last stored sample `last` of its
    /// series: a new series, a changed value (`None` is a value too), or an unchanged value whose
    /// next reading could come later than the keepalive after the last stored sample. With the
    /// rounds `spacing` apart, at least an interval, the next one is expected that much later; a
    /// round may take up to twice as long as the one before, so the margin is the spacing beyond the
    /// interval, and the gap stays within `hold`.
    pub fn stores(&self, last: Option<(i64, Option<f64>)>, t: i64, value: Option<f64>, spacing: i64) -> bool {
        let spacing = spacing.max(self.interval);
        match last {
            None => true,
            Some((at, stored)) => stored != value || t + 2 * spacing - self.interval - at > self.keepalive,
        }
    }

    /// The end of the stretch a stored sample at `t` holds: until the next sample `next` when
    /// that comes within `hold`; without a next sample, up to `hold` while `now` is within it,
    /// since the recorder may still store the next one; otherwise one interval, and the rest
    /// is a gap.
    pub fn held_until(&self, t: i64, next: Option<i64>, now: i64) -> i64 {
        match next {
            Some(next) if next - t <= self.hold() => next,
            None if now.saturating_sub(t) <= self.hold() => t + self.hold(),
            _ => t + self.interval.max(1),
        }
    }
}

/// The timings the samples were stored with, each from its time on; the first one also before
/// it, and `fallback` where none is recorded. A sample holds by the timing in effect at its time,
/// so a changed setting does not change how the samples before it read.
#[derive(Clone, Debug, PartialEq)]
pub struct Timings {
    periods: Vec<(i64, Timing)>,
}

impl Timings {
    pub fn new(mut periods: Vec<(i64, Timing)>, fallback: Timing) -> Timings {
        periods.sort_by_key(|p| p.0);
        if periods.is_empty() {
            periods.push((i64::MIN, fallback));
        }
        Timings { periods }
    }

    /// One timing for every sample.
    pub fn single(timing: Timing) -> Timings {
        Timings::new(Vec::new(), timing)
    }

    /// The timing in effect at `t`.
    pub fn at(&self, t: i64) -> Timing {
        let index = self.periods.partition_point(|p| p.0 <= t);
        self.periods[index.saturating_sub(1)].1
    }

    /// `Timing::held_until` with the timing in effect at `t`.
    pub fn held_until(&self, t: i64, next: Option<i64>, now: i64) -> i64 {
        self.at(t).held_until(t, next, now)
    }

    /// The longest hold of any timing: how far before a time a sample may hold into it.
    pub fn longest_hold(&self) -> i64 {
        self.periods.iter().map(|p| p.1.hold()).max().unwrap_or(1)
    }

    /// The earliest time of a sample that may still hold on at `now`: a sample stored later, or
    /// the lack of one, can still change how long it holds.
    pub fn open_from(&self, now: i64) -> i64 {
        let mut open = now;
        for (i, (since, timing)) in self.periods.iter().enumerate() {
            let until = self.periods.get(i + 1).map_or(i64::MAX, |p| p.0);
            let candidate = (*since).max(now.saturating_sub(timing.hold()));
            if candidate < until {
                open = open.min(candidate);
            }
        }
        open
    }
}

/// The gap markers to add when a stored value expires between observations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapMarkers {
    StoredOnly,
    BetweenSamples,
}

/// Minimum, time-weighted average and maximum of one series in one bucket, and the number of
/// stored values in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bucket {
    pub bucket: i64,
    pub min: Option<f64>,
    pub avg: Option<f64>,
    pub max: Option<f64>,
    pub n: i64,
    pub runs: Vec<CoveredRun>,
}

/// A continuously covered part of a bucket, from start (inclusive) to end (exclusive).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CoveredRun {
    pub start: i64,
    pub end: i64,
    pub min: f64,
    pub avg: f64,
    pub max: f64,
}

#[derive(Default)]
struct BucketValues {
    min: Option<f64>,
    max: Option<f64>,
    weighted: f64,
    seconds: i64,
    count: i64,
    runs: Vec<CoveredRun>,
}

/// The buckets of `length` seconds within `[from, to)` of one series, in time order. Every stored
/// value holds as `Timings::held_until` says, so a bucket without a stored sample gets the value
/// held into it. A bucket exists where a sample is stored or a value holds; one with only missing
/// values has no minimum, average or maximum. `samples` reach back the longest hold before `from`
/// and up to `now` or the longest hold after `to`, so every value holding into the range is known.
pub fn buckets(samples: &[(i64, Option<f64>)], timings: &Timings, length: i64, from: i64, to: i64, now: i64) -> Vec<Bucket> {
    let start = |t: i64| t - t.rem_euclid(length);
    let mut folded: std::collections::BTreeMap<i64, BucketValues> = std::collections::BTreeMap::new();
    for (i, (t, value)) in samples.iter().enumerate() {
        if *t >= to {
            break;
        }
        if *t >= from {
            let entry = folded.entry(start(*t)).or_default();
            entry.count += i64::from(value.is_some());
        }
        let Some(v) = value else { continue };
        // a value still holding counts up to the present, at least its own interval
        let own = *t + timings.at(*t).interval.max(1);
        let end = timings.held_until(*t, samples.get(i + 1).map(|s| s.0), now).min(to).min(now.max(own));
        let mut at = (*t).max(from);
        while at < end {
            let bucket = start(at);
            let until = (bucket + length).min(end);
            let entry = folded.entry(bucket).or_default();
            entry.min = Some(entry.min.map_or(*v, |m| m.min(*v)));
            entry.max = Some(entry.max.map_or(*v, |m| m.max(*v)));
            entry.weighted += v * (until - at) as f64;
            entry.seconds += until - at;
            if let Some(run) = entry.runs.last_mut().filter(|run| run.end == at) {
                run.min = run.min.min(*v);
                run.max = run.max.max(*v);
                run.avg += (*v - run.avg) * ((until - at) as f64 / (until - run.start) as f64);
                run.end = until;
            } else {
                entry.runs.push(CoveredRun { start: at, end: until, min: *v, avg: *v, max: *v });
            }
            at = until;
        }
    }
    folded
        .into_iter()
        .map(|(bucket, b)| Bucket { bucket, min: b.min, avg: (b.seconds > 0).then(|| b.weighted / b.seconds as f64), max: b.max, n: b.count, runs: b.runs })
        .collect()
}

/// The points of one series within `[from, to]` for a chart, the same as when every reading was
/// stored: each stored value once per interval from its sample on, for as long as it holds and
/// up to the present; a missing value is one point without value. `samples` reach back the
/// longest hold before `from` and the longest hold after `to`.
pub fn held_points(
    samples: &[(i64, Option<f64>)],
    timings: &Timings,
    from: i64,
    to: i64,
    now: i64,
    gap_markers: GapMarkers,
) -> Vec<(i64, Option<f64>)> {
    let mut points: Vec<(i64, Option<f64>)> = Vec::new();
    for (i, (t, value)) in samples.iter().enumerate() {
        if *t > to {
            break;
        }
        let interval = timings.at(*t).interval.max(1);
        let end = match value {
            Some(_) => timings.held_until(*t, samples.get(i + 1).map(|s| s.0), now).min(now.saturating_add(1)).max(*t + 1),
            None => *t + 1,
        };
        // the first reading time of this sample at or after `from`
        let mut at = if *t >= from { *t } else { *t + (from - *t + interval - 1) / interval * interval };
        while at < end && at <= to {
            points.push((at, *value));
            at += interval;
        }
        // A silent recorder has no stored null. Mark where the last valid reading expired,
        // before the next observation, even when the display later reduces the point count.
        if gap_markers == GapMarkers::BetweenSamples
            && value.is_some()
            && end >= from
            && end <= to
            && samples.get(i + 1).is_some_and(|s| end < s.0)
        {
            points.push((end, None));
        }
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_elapsed_hold_can_be_marked_between_observations() {
        let timings = Timings::single(Timing { interval: 60, keepalive: 120 });
        let samples = [(0, Some(4.0)), (600, Some(8.0))];
        assert_eq!(held_points(&samples, &timings, 0, 600, 600, GapMarkers::StoredOnly), samples);
        assert_eq!(held_points(&samples, &timings, 0, 600, 600, GapMarkers::BetweenSamples), [
            (0, Some(4.0)), (60, None), (600, Some(8.0)),
        ]);
    }
}
