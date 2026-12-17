use crate::database::Dialect;
use mrw_time::sampling::Timing;
use serde::Serialize;
use sqlx::{AnyConnection, AnyPool, AssertSqlSafe, Row, any::AnyPoolOptions};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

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
}

impl SampleCache {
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
