use crate::database::Dialect;
use mrw_time::sampling::{Timing, Timings, buckets};
use mrw_time::duration_seconds;
use serde::Serialize;
use sqlx::{AnyConnection, AnyPool, AssertSqlSafe, Row, any::AnyPoolOptions};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use std::time::Duration;
use tokio::{task::JoinHandle, time::Instant};

pub const BUCKET: i64 = 900;
pub const RAW_RANGE: i64 = 2 * 86400;
pub const CHANGES_PAGE: i64 = 50;
pub const MAINTENANCE_INTERVAL: Duration = Duration::from_secs(3600);
const AGGREGATE_CHUNK: i64 = 86400;

/// Starts the next hourly maintenance job once the preceding one has finished.
pub fn start_maintenance<F>(last_start: &mut Option<Instant>, job: &mut Option<JoinHandle<()>>, work: impl FnOnce() -> F)
where
    F: Future<Output = ()> + Send + 'static,
{
    if last_start.is_none_or(|at| at.elapsed() > MAINTENANCE_INTERVAL) && job.as_ref().is_none_or(JoinHandle::is_finished) {
        *job = Some(tokio::spawn(work()));
        *last_start = Some(Instant::now());
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StoreError {
    pub message: String,
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "history database: {}", self.message)
    }
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self { Self { message: error.to_string() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Raw,
    Aggregate,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Point {
    pub t: i64,
    pub v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

/// How to group points when reducing a history response to its point limit.
pub enum PointReduction {
    Groups,
    ConsecutiveValues,
}

pub fn thin(points: Vec<Point>, max: usize, reduction: PointReduction) -> Vec<Point> {
    if points.len() <= max || max == 0 {
        return points;
    }
    match reduction {
        PointReduction::Groups => points.chunks(points.len().div_ceil(max)).map(average).collect(),
        PointReduction::ConsecutiveValues => thin_runs(points, max),
    }
}

fn average(group: &[Point]) -> Point {
    let values = group.iter().filter_map(|point| point.v);
    let count = values.clone().count();
    Point {
        t: (group.iter().map(|point| i128::from(point.t)).sum::<i128>() / group.len() as i128) as i64,
        v: (count > 0).then(|| values.sum::<f64>() / count as f64),
        min: group.iter().filter_map(|point| point.min.or(point.v)).reduce(f64::min),
        max: group.iter().filter_map(|point| point.max.or(point.v)).reduce(f64::max),
    }
}

/// Keeps the separators between runs of valid values, even at a small point limit.
fn thin_runs(points: Vec<Point>, max: usize) -> Vec<Point> {
    let runs: Vec<_> = points.chunk_by(|first, second| first.v.is_some() == second.v.is_some()).collect();
    let mut out = Vec::with_capacity(max);
    if runs.len() > max {
        let values: Vec<_> = runs.iter().enumerate().filter(|(_, run)| run[0].v.is_some()).collect();
        let keep = usize::min(values.len(), max.div_ceil(2));
        for i in 0..keep {
            let index = if keep == 1 { values.len() - 1 } else { i * (values.len() - 1) / (keep - 1) };
            let (run, values) = values[index];
            if i > 0 {
                out.push(runs[run - 1][0].clone());
            }
            out.push(average(values));
        }
        return out;
    }
    let mut lo = 1;
    let mut hi = points.len();
    while lo < hi {
        let width = lo + (hi - lo) / 2;
        let needed: usize = runs.iter().map(|run| if run[0].v.is_some() { run.len().div_ceil(width) } else { 1 }).sum();
        if needed > max {
            lo = width + 1;
        } else {
            hi = width;
        }
    }
    for run in runs {
        if run[0].v.is_none() {
            out.push(run[0].clone());
        } else {
            out.extend(run.chunks(lo).map(average));
        }
    }
    out
}

macro_rules! query {
    ($dialect:expr, $statement:expr) => {
        sqlx::query(AssertSqlSafe($dialect.sql($statement)))
    };
}

pub async fn connect(url: &str) -> Result<(AnyPool, Dialect), StoreError> {
    let dialect = Dialect::of(url).map_err(|message| StoreError { message })?;
    sqlx::any::install_default_drivers();
    let pool = AnyPoolOptions::new()
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(30))
        .connect(url)
        .await
        .map_err(|error| StoreError { message: format!("cannot be reached: {error}") })?;
    Ok((pool, dialect))
}

pub fn change_key() -> String {
    let micros = mrw_time::unix_micros();
    format!("{micros:020}-{}", &crate::secrets::random_token()[..16])
}

pub async fn load_timings(pool: &AnyPool) -> Result<Vec<(i64, Timing)>, StoreError> {
    let rows = sqlx::query("SELECT since, interval_seconds, keepalive_seconds FROM recorder_timing ORDER BY since")
        .fetch_all(pool).await?;
    Ok(rows.iter().map(|row| Ok((row.try_get(0)?, Timing { interval: row.try_get(1)?, keepalive: row.try_get(2)? })))
        .collect::<Result<_, sqlx::Error>>()?)
}

pub async fn meta(dialect: Dialect, connection: &mut AnyConnection, name: &str) -> Result<Option<i64>, StoreError> {
    let row = query!(dialect, "SELECT amount FROM history_meta WHERE name = ?")
        .bind(name.to_owned()).fetch_optional(connection).await?;
    Ok(row.map(|row| row.try_get::<i64, _>(0)).transpose()?)
}

pub async fn set_meta(dialect: Dialect, connection: &mut AnyConnection, name: &str, amount: i64, exists: bool) -> Result<(), StoreError> {
    let statement = if exists { "UPDATE history_meta SET amount = ? WHERE name = ?" } else { "INSERT INTO history_meta (amount, name) VALUES (?, ?)" };
    query!(dialect, statement).bind(amount).bind(name.to_owned()).execute(connection).await?;
    Ok(())
}

pub async fn series_samples(dialect: Dialect, connection: &mut AnyConnection, key: &str, from: i64, to: i64) -> Result<Vec<(i64, Option<f64>)>, StoreError> {
    let rows = query!(dialect, "SELECT t, v FROM history_raw WHERE series = ? AND t >= ? AND t < ? ORDER BY t")
        .bind(key.to_owned()).bind(from).bind(to).fetch_all(connection).await?;
    Ok(rows.iter().map(|row| Ok((row.try_get(0)?, row.try_get(1)?))).collect::<Result<_, sqlx::Error>>()?)
}

pub fn raw_history(from: i64, to: i64, now: i64, retention: Option<Duration>) -> bool {
    to.saturating_sub(from) <= RAW_RANGE && retention.is_none_or(|duration| from >= now.saturating_sub(duration_seconds(duration)))
}

/// Both schemas store the bucket summary. The coverage column keeps the observed intervals.
#[derive(Clone, Copy)]
pub enum AggregateSchema {
    Summary,
    Coverage,
}

pub enum RawRetention {
    Keep,
    Before(i64),
    AggregatedBefore(i64),
}

pub struct HistoryRetention {
    pub raw: RawRetention,
    pub aggregate: Option<Duration>,
}

/// Stores the completed buckets and applies retention in one transaction.
pub async fn maintain_history(
    pool: &AnyPool,
    dialect: Dialect,
    now: i64,
    timings: &Timings,
    retention: HistoryRetention,
    schema: AggregateSchema,
) -> Result<(), StoreError> {
    let open = timings.open_from(now);
    let current = open - open.rem_euclid(BUCKET);
    let mut connection = pool.acquire().await?;
    if dialect == Dialect::MySql {
        // The recorder can still insert new samples while maintenance deletes old ones.
        sqlx::raw_sql("SET TRANSACTION ISOLATION LEVEL READ COMMITTED").execute(&mut *connection).await?;
    }
    let mut tx = sqlx::Connection::begin(&mut *connection).await?;
    let done = meta(dialect, &mut tx, "aggregated_until").await?.unwrap_or(0);
    if current > done {
        aggregate(dialect, &mut tx, done, current, now, timings, schema).await?;
        set_meta(dialect, &mut tx, "aggregated_until", current, true).await?;
    }
    let cutoff = match retention.raw {
        RawRetention::Keep => None,
        RawRetention::Before(before) => Some(before),
        RawRetention::AggregatedBefore(before) => Some(before.min(current.max(done))),
    };
    if let Some(before) = cutoff {
        query!(dialect, "DELETE FROM history_raw WHERE t < ?").bind(before).execute(&mut *tx).await?;
    }
    if let Some(duration) = retention.aggregate {
        query!(dialect, "DELETE FROM history_aggregate WHERE bucket < ?")
            .bind(now.saturating_sub(duration_seconds(duration)))
            .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Processes one day at a time and skips directly to the next populated interval.
async fn aggregate(
    dialect: Dialect,
    connection: &mut AnyConnection,
    from: i64,
    to: i64,
    now: i64,
    timings: &Timings,
    schema: AggregateSchema,
) -> Result<(), StoreError> {
    let insert = match schema {
        AggregateSchema::Summary => "INSERT INTO history_aggregate (series, bucket, vmin, vavg, vmax, n) VALUES (?, ?, ?, ?, ?, ?)",
        AggregateSchema::Coverage => "INSERT INTO history_aggregate (series, bucket, vmin, vavg, vmax, n, coverage_runs) VALUES (?, ?, ?, ?, ?, ?, ?)",
    };
    let hold = timings.longest_hold();
    let mut start = from;
    while start < to {
        let end = (start + AGGREGATE_CHUNK).min(to);
        let rows = query!(dialect, "SELECT series, t, v FROM history_raw WHERE t >= ? AND t < ? ORDER BY series, t")
            .bind(start - hold).bind(end + hold).fetch_all(&mut *connection).await?;
        if rows.is_empty() {
            let next = query!(dialect, "SELECT MIN(t) FROM history_raw WHERE t >= ?")
                .bind(end + hold).fetch_one(&mut *connection).await?;
            match next.try_get::<Option<i64>, _>(0)? {
                Some(next) => start = end.max(next - next.rem_euclid(BUCKET)),
                None => break,
            }
            continue;
        }
        let mut samples: BTreeMap<String, Vec<(i64, Option<f64>)>> = BTreeMap::new();
        for row in &rows {
            samples.entry(row.try_get(0)?).or_default().push((row.try_get(1)?, row.try_get(2)?));
        }
        for (series, list) in &samples {
            for b in buckets(list, timings, BUCKET, start, end, now) {
                let mut statement = query!(dialect, insert)
                    .bind(series.clone()).bind(b.bucket).bind(b.min).bind(b.avg).bind(b.max).bind(b.n);
                if matches!(schema, AggregateSchema::Coverage) {
                    let coverage = if b.runs.len() == 1 && b.runs[0].start == b.bucket && b.runs[0].end == b.bucket + BUCKET {
                        "[]".to_owned()
                    } else {
                        serde_json::to_string(&b.runs).map_err(|error| StoreError { message: format!("cannot encode aggregate coverage: {error}") })?
                    };
                    statement = statement.bind(coverage);
                }
                statement.execute(&mut *connection).await?;
            }
        }
        start = end;
    }
    Ok(())
}

pub async fn dialog_values(pool: &AnyPool) -> Result<BTreeMap<String, String>, StoreError> {
    let rows = sqlx::query("SELECT name, setting_value FROM operating_settings").fetch_all(pool).await?;
    Ok(rows.iter().map(|row| Ok((row.try_get(0)?, row.try_get(1)?))).collect::<Result<_, sqlx::Error>>()?)
}

pub async fn replace_dialog_value(
    dialect: Dialect,
    connection: &mut AnyConnection,
    name: &str,
    value: Option<&str>,
    time: i64,
    actor: Option<&str>,
) -> Result<(), StoreError> {
    query!(dialect, "DELETE FROM operating_settings WHERE name = ?")
        .bind(name.to_owned()).execute(&mut *connection).await?;
    if let Some(value) = value {
        query!(dialect, "INSERT INTO operating_settings (name, setting_value, changed_at, username) VALUES (?, ?, ?, ?)")
            .bind(name.to_owned()).bind(value.to_owned()).bind(time).bind(actor.map(str::to_owned)).execute(connection).await?;
    }
    Ok(())
}

pub fn validate_history_range(from: i64, to: i64, now: i64) -> Result<(), &'static str> {
    if from > to || from < 0 || to > now.saturating_add(86400) {
        Err("from and to must be seconds since 1970, from not after to, to not after tomorrow")
    } else {
        Ok(())
    }
}

pub async fn counts(pool: &AnyPool) -> Result<(i64, i64), StoreError> {
    let raw = sqlx::query("SELECT COUNT(*) FROM history_raw").fetch_one(pool).await?;
    let aggregate = sqlx::query("SELECT COUNT(*) FROM history_aggregate").fetch_one(pool).await?;
    Ok((raw.try_get(0)?, aggregate.try_get(0)?))
}

type Stored = (i64, Option<f64>);

#[derive(Default)]
pub struct SampleCache {
    last: Mutex<HashMap<String, Stored>>,
    last_round: Mutex<Option<i64>>,
    store_all: AtomicBool,
    timings: Mutex<Vec<(i64, Timing)>>,
}

impl SampleCache {
    pub async fn load_history(&self, pool: &AnyPool) -> Result<(), StoreError> {
        let timings = load_timings(pool).await?;
        *self.timings.lock().expect("timings lock") = timings;
        self.load_last(pool).await
    }

    pub fn timings(&self, fallback: Timing) -> Timings {
        Timings::new(self.timings.lock().expect("timings lock").clone(), fallback)
    }

    pub fn latest_timing(&self) -> Option<Timing> {
        self.timings.lock().expect("timings lock").last().map(|entry| entry.1)
    }

    /// Call after committing a change of timing, so the next round records every series.
    pub fn remember_timings(&self, timings: impl IntoIterator<Item = (i64, Timing)>) {
        self.timings.lock().expect("timings lock").extend(timings);
        self.store_next_round();
    }

    pub fn clear_history(&self) {
        self.clear();
        self.timings.lock().expect("timings lock").clear();
    }

    pub async fn load_last(&self, pool: &AnyPool) -> Result<(), StoreError> {
        let rows = sqlx::query(
            "SELECT r.series, r.t, r.v FROM history_raw r JOIN (SELECT series, MAX(t) AS t FROM history_raw GROUP BY series) m ON r.series = m.series AND r.t = m.t",
        ).fetch_all(pool).await?;
        let mut last = HashMap::with_capacity(rows.len());
        for row in &rows {
            last.insert(row.try_get::<String, _>(0)?, (row.try_get(1)?, row.try_get(2)?));
        }
        *self.last.lock().expect("last values lock") = last;
        Ok(())
    }

    pub fn store_next_round(&self) {
        self.store_all.store(true, Ordering::SeqCst);
    }

    pub fn clear(&self) {
        self.last.lock().expect("last values lock").clear();
        *self.last_round.lock().expect("last round lock") = None;
        self.store_all.store(false, Ordering::SeqCst);
    }

    pub async fn insert(&self, pool: &AnyPool, dialect: Dialect, t: i64, samples: &[(String, Option<f64>)]) -> Result<(), StoreError> {
        if samples.is_empty() { return Ok(()); }
        let mut tx = pool.begin().await?;
        for (series, value) in samples {
            query!(dialect, "INSERT INTO history_raw (series, t, v) VALUES (?, ?, ?)")
                .bind(series.clone()).bind(t).bind(*value).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        let mut last = self.last.lock().expect("last values lock");
        for (series, value) in samples {
            if last.get(series).is_none_or(|(at, _)| *at <= t) {
                last.insert(series.clone(), (t, *value));
            }
        }
        Ok(())
    }

    /// Stores the full first round for a new timing until its insert succeeds.
    pub async fn insert_changed(&self, pool: &AnyPool, dialect: Dialect, t: i64, readings: &[(String, Option<f64>)], timing: &Timing) -> Result<usize, StoreError> {
        let spacing = self.last_round.lock().expect("last round lock").replace(t).map_or(timing.interval, |before| t - before);
        let all = self.store_all.load(Ordering::SeqCst);
        let kept: Vec<_> = if all {
            readings.to_vec()
        } else {
            let last = self.last.lock().expect("last values lock");
            readings.iter().filter(|(series, value)| timing.stores(last.get(series).copied(), t, *value, spacing)).cloned().collect()
        };
        self.insert(pool, dialect, t, &kept).await?;
        if all { self.store_all.store(false, Ordering::SeqCst); }
        Ok(kept.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reducing_by_runs_retains_the_observed_gap() {
        let points: Vec<_> = [Some(1.0), Some(3.0), None, Some(7.0), Some(9.0)].into_iter().enumerate()
            .map(|(time, value)| Point { t: time as i64, v: value, min: None, max: None }).collect();
        let reduced = thin(points.clone(), 3, PointReduction::ConsecutiveValues);
        assert_eq!(reduced, vec![
            Point { t: 0, v: Some(2.0), min: Some(1.0), max: Some(3.0) },
            Point { t: 2, v: None, min: None, max: None },
            Point { t: 3, v: Some(8.0), min: Some(7.0), max: Some(9.0) },
        ]);
        let grouped = thin(points, 3, PointReduction::Groups);
        assert_eq!(grouped[1], Point { t: 2, v: Some(7.0), min: Some(7.0), max: Some(7.0) });
    }
}
