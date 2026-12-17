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
