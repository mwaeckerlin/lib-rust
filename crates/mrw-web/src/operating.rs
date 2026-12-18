//! Operating settings shared by applications with editable runtime configuration.

use crate::config::{SettingsError, parse_duration};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fmt::{Debug, Display};
use std::future::Future;
use std::time::Duration;

pub const SESSION_TIMEOUT_BOUNDS: Bounds = Bounds {
    min_ms: 60_000, max_ms: 1000 * 365 * 24 * 60 * 60 * 1000, min: "1m", max: "1000y",
};
const SESSION_VARIABLE_MIN_MS: u64 = 1000;

/// The range of a duration, in milliseconds, with the texts the messages name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Bounds {
    pub min_ms: u64,
    pub max_ms: u64,
    pub min: &'static str,
    pub max: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A duration within its bounds.
    Duration(Bounds),
    /// How long data is kept: empty keeps it without limit, a value stays within its bounds.
    Retention(Bounds),
    /// A time limit: empty sets none, a value stays within its bounds.
    Limit(Bounds),
    /// A whole number within the range.
    Count { min: u64, max: u64 },
    /// A number with decimals within the range, written with a point or a comma.
    Decimal { min: &'static str, max: &'static str },
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    /// The default; empty for a retention or a limit means without limit.
    pub default: &'static str,
}

const SECOND: u64 = 1000;
const MINUTE: u64 = 60 * SECOND;
const DAY: u64 = 24 * 60 * MINUTE;
const RETENTION: Kind = Kind::Retention(Bounds { min_ms: DAY, max_ms: 1000 * 365 * DAY, min: "1d", max: "1000y" });

pub const POLL_INTERVAL: Bounds = Bounds { min_ms: SECOND, max_ms: DAY, min: "1s", max: "1d" };
pub const DEVICE_TIMEOUT: Bounds = Bounds { min_ms: SECOND, max_ms: 5 * MINUTE, min: "1s", max: "5m" };
pub const RECORDER_INTERVAL: Field = Field { name: "RECORDER_INTERVAL", kind: Kind::Duration(POLL_INTERVAL), default: "60s" };
pub const RECORDER_KEEPALIVE: Field = Field {
    name: "RECORDER_KEEPALIVE",
    kind: Kind::Duration(Bounds { min_ms: MINUTE, max_ms: DAY, min: "1m", max: "1d" }),
    default: "15m",
};
pub const RECORDER_RAW_RETENTION: Field = Field { name: "RECORDER_RAW_RETENTION", kind: RETENTION, default: "" };
pub const RECORDER_AGGREGATE_RETENTION: Field = Field { name: "RECORDER_AGGREGATE_RETENTION", kind: RETENTION, default: "" };
pub const CHANGES_RETENTION: Field = Field { name: "CHANGES_RETENTION", kind: RETENTION, default: "" };
pub const HISTORY_MAX_POINTS: Field = Field { name: "HISTORY_MAX_POINTS", kind: Kind::Count { min: 10, max: 100_000 }, default: "1000" };
pub const SESSION_IDLE_TIMEOUT: Field = Field { name: "SESSION_IDLE_TIMEOUT", kind: Kind::Limit(SESSION_TIMEOUT_BOUNDS), default: "" };
pub const SESSION_MAX_AGE: Field = Field { name: "SESSION_MAX_AGE", kind: Kind::Limit(SESSION_TIMEOUT_BOUNDS), default: "" };

/// A parsed value of one field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Parsed {
    Duration(Duration),
    Retention(Option<Duration>),
    Limit(Option<Duration>),
    Count(usize),
    Decimal(f64),
}

/// Why a value of an operating setting is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not written like 250ms, 10s, 30m, 12h, 30d or 10y.
    NotDuration,
    /// No whole number.
    NotNumber,
    BelowMinimum,
    AboveMaximum,
    /// The absolute session timeout is shorter than the idle timeout.
    MaxAgeBelowIdle,
    /// The idle timeout is longer than the absolute session timeout.
    IdleAboveMaxAge,
}

/// A refused value: the setting, the reason, and the bounds the message names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatingError {
    pub setting: &'static str,
    pub refusal: Refusal,
    pub value: String,
    pub min: String,
    pub max: String,
}

impl std::fmt::Display for OperatingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let OperatingError { setting, value, min, max, .. } = self;
        match self.refusal {
            Refusal::NotDuration => write!(f, "{setting}={value} is no duration; write it like 250ms, 10s, 30m, 12h, 30d or 10y"),
            Refusal::NotNumber => write!(f, "{setting}={value} is no number between {min} and {max}"),
            Refusal::BelowMinimum => write!(f, "{setting}={value} is below its minimum {min}"),
            Refusal::AboveMaximum => write!(f, "{setting}={value} is above its maximum {max}"),
            Refusal::MaxAgeBelowIdle => write!(f, "{setting}={value} is shorter than SESSION_IDLE_TIMEOUT={min}"),
            Refusal::IdleAboveMaxAge => write!(f, "{setting}={value} is longer than SESSION_MAX_AGE={max}"),
        }
    }
}

impl OperatingError {
    /// The settings the refusal concerns: one, or both session timeouts for their order.
    pub fn concerned(&self) -> Vec<&'static str> {
        match self.refusal {
            Refusal::MaxAgeBelowIdle | Refusal::IdleAboveMaxAge => vec!["SESSION_MAX_AGE", "SESSION_IDLE_TIMEOUT"],
            _ => vec![self.setting],
        }
    }

    /// The refusal told from the side of the setting the user just changed: a raised idle
    /// timeout names the idle timeout, not the absolute timeout it now exceeds.
    pub fn for_changed(self, changed: &str) -> OperatingError {
        match self.refusal {
            Refusal::MaxAgeBelowIdle if changed == "SESSION_IDLE_TIMEOUT" => OperatingError {
                setting: "SESSION_IDLE_TIMEOUT",
                refusal: Refusal::IdleAboveMaxAge,
                value: self.min,
                min: SESSION_TIMEOUT_BOUNDS.min.to_owned(),
                max: self.value,
            },
            _ => self,
        }
    }
}

fn refuse(field: &Field, refusal: Refusal, value: &str, min: &str, max: &str) -> OperatingError {
    OperatingError { setting: field.name, refusal, value: value.to_owned(), min: min.to_owned(), max: max.to_owned() }
}

fn bounded(field: &Field, bounds: &Bounds, text: &str) -> Result<Duration, OperatingError> {
    let value = parse_duration(text).ok_or_else(|| refuse(field, Refusal::NotDuration, text, bounds.min, bounds.max))?;
    if value < Duration::from_millis(bounds.min_ms) {
        return Err(refuse(field, Refusal::BelowMinimum, text, bounds.min, bounds.max));
    }
    if value > Duration::from_millis(bounds.max_ms) {
        return Err(refuse(field, Refusal::AboveMaximum, text, bounds.min, bounds.max));
    }
    Ok(value)
}

/// Checks one value of a field as the dialog takes it.
pub fn parse(field: &Field, text: &str) -> Result<Parsed, OperatingError> {
    parse_from(field, text, Source::Dialog)
}

/// Checks one value of a field by the source it comes from. A time limit of a session set by an
/// environment variable may be as short as a second, so a test can produce an expired session in
/// seconds; the dialog keeps its minimum of a minute, so nobody locks himself out by a click.
pub fn parse_from(field: &Field, text: &str, source: Source) -> Result<Parsed, OperatingError> {
    let text = text.trim();
    match &field.kind {
        Kind::Duration(bounds) => Ok(Parsed::Duration(bounded(field, bounds, text)?)),
        Kind::Retention(_) if text.is_empty() => Ok(Parsed::Retention(None)),
        Kind::Retention(bounds) => Ok(Parsed::Retention(Some(bounded(field, bounds, text)?))),
        Kind::Limit(_) if text.is_empty() => Ok(Parsed::Limit(None)),
        Kind::Limit(bounds) => {
            let bounds = if source == Source::Variable { Bounds { min_ms: SESSION_VARIABLE_MIN_MS, min: "1s", ..*bounds } } else { *bounds };
            Ok(Parsed::Limit(Some(bounded(field, &bounds, text)?)))
        }
        Kind::Count { min, max } => {
            let (min_text, max_text) = (min.to_string(), max.to_string());
            let n: u64 = text.parse().map_err(|_| refuse(field, Refusal::NotNumber, text, &min_text, &max_text))?;
            if n < *min {
                return Err(refuse(field, Refusal::BelowMinimum, text, &min_text, &max_text));
            }
            if n > *max {
                return Err(refuse(field, Refusal::AboveMaximum, text, &min_text, &max_text));
            }
            Ok(Parsed::Count(n as usize))
        }
        Kind::Decimal { min, max } => {
            let n: f64 = text.replace(',', ".").parse().ok().filter(|n: &f64| n.is_finite()).ok_or_else(|| refuse(field, Refusal::NotNumber, text, min, max))?;
            let bound = |b: &str| b.parse::<f64>().expect("the bounds of a decimal field are numbers");
            if n < bound(min) {
                return Err(refuse(field, Refusal::BelowMinimum, text, min, max));
            }
            if n > bound(max) {
                return Err(refuse(field, Refusal::AboveMaximum, text, min, max));
            }
            Ok(Parsed::Decimal(n))
        }
    }
}

/// Where the value in effect comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Dialog,
    Variable,
    Default,
}

pub fn find_field<'a>(fields: &'a [Field], name: &str) -> Option<&'a Field> {
    fields.iter().find(|field| field.name == name)
}

pub fn variables_from_lookup(fields: &[Field], get: &impl Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    fields.iter().filter_map(|field| get(field.name).map(|value| (field.name.to_owned(), value))).collect()
}

#[cfg(feature = "recording")]
pub fn recording_timing(interval: Duration, keepalive: Duration) -> mrw_time::sampling::Timing {
    let seconds = |duration| mrw_time::duration_seconds(duration).max(1);
    mrw_time::sampling::Timing { interval: seconds(interval), keepalive: seconds(keepalive) }
}

/// The text in effect for a field and its source: the dialog, then the variable, then the default.
pub fn effective<'a>(field: &'a Field, variables: &'a BTreeMap<String, String>, dialog: &'a BTreeMap<String, String>) -> (&'a str, Source) {
    if let Some(value) = dialog.get(field.name) {
        (value.as_str(), Source::Dialog)
    } else if let Some(value) = variables.get(field.name) {
        (value.as_str(), Source::Variable)
    } else {
        (field.default, Source::Default)
    }
}

pub fn field_values(fields: &[Field], variables: &BTreeMap<String, String>, dialog: &BTreeMap<String, String>) -> Value {
    Value::Array(fields.iter().map(|field| {
        let (value, source) = effective(field, variables, dialog);
        json!({
            "name": field.name,
            "kind": field.kind,
            "default": field.default,
            "variable": variables.get(field.name),
            "dialog": dialog.get(field.name),
            "value": value,
            "source": source,
        })
    }).collect())
}

pub fn dialog_view(
    fields: &[Field],
    variables: &BTreeMap<String, String>,
    dialog: &BTreeMap<String, String>,
    reason: Option<&str>,
    may_configure: bool,
) -> Value {
    json!({ "enabled": reason.is_none(), "reason": reason, "may_configure": may_configure, "fields": field_values(fields, variables, dialog) })
}

/// Applies valid saved settings after the environment has been checked at startup.
pub async fn initialize_dialog<E: Display, Applied: Debug>(
    enabled: bool,
    read: Option<impl Future<Output = Result<BTreeMap<String, String>, E>>>,
    validated: impl FnOnce(BTreeMap<String, String>) -> (BTreeMap<String, String>, Vec<(String, String, String)>),
    apply: impl FnOnce(BTreeMap<String, String>) -> Result<Applied, SettingsError>,
) -> Result<(), String> {
    if !enabled {
        tracing::info!("SETTINGS_DIALOG is off: only the variables apply");
        return Ok(());
    }
    if let Some(read) = read {
        let (dialog, dropped) = validated(read.await.map_err(|error| error.to_string())?);
        for (setting, value, reason) in dropped {
            tracing::warn!(%setting, %value, %reason, "a stored value of the settings dialog is ignored");
        }
        let operating = apply(dialog).map_err(|error| error.0)?;
        tracing::info!(?operating, "operating settings with the values of the settings dialog");
    }
    Ok(())
}

/// Keeps valid stored values and reports the fields rejected by individual or combined validation.
pub fn usable_dialog(
    fields: &[Field],
    mut dialog: BTreeMap<String, String>,
    resolve: impl Fn(&BTreeMap<String, String>) -> Result<(), OperatingError>,
) -> (BTreeMap<String, String>, Vec<(String, String, String)>) {
    let mut dropped = Vec::new();
    dialog.retain(|name, value| match find_field(fields, name).map(|field| parse(field, value)) {
        Some(Ok(_)) => true,
        Some(Err(error)) => {
            dropped.push((name.clone(), value.clone(), error.to_string()));
            false
        }
        None => {
            dropped.push((name.clone(), value.clone(), format!("{name} is no setting of the dialog")));
            false
        }
    });
    while let Err(error) = resolve(&dialog) {
        let names: Vec<_> = error.concerned().into_iter().filter(|name| dialog.contains_key(*name)).collect();
        if names.is_empty() { break; }
        for name in names {
            let value = dialog.remove(name).unwrap_or_default();
            dropped.push((name.to_owned(), value, error.to_string()));
        }
    }
    (dialog, dropped)
}

/// Applies the precedence of persisted values, environment variables and defaults to each field.
pub fn parse_fields(
    fields: &[Field],
    variables: &BTreeMap<String, String>,
    dialog: &BTreeMap<String, String>,
    parse_value: impl Fn(&Field, &str, Source) -> Result<Parsed, OperatingError>,
) -> Result<BTreeMap<&'static str, Parsed>, OperatingError> {
    fields.iter().map(|field| {
        let (text, source) = effective(field, variables, dialog);
        Ok((field.name, parse_value(field, text, source)?))
    }).collect()
}

pub fn duration_of(fields: &BTreeMap<&str, Parsed>, name: &str) -> Duration {
    match fields[name] {
        Parsed::Duration(duration) => duration,
        _ => unreachable!("{name} is a duration"),
    }
}

pub fn retention_of(fields: &BTreeMap<&str, Parsed>, name: &str) -> Option<Duration> {
    match fields[name] {
        Parsed::Retention(retention) => retention,
        _ => unreachable!("{name} is a retention"),
    }
}

pub fn limit_of(fields: &BTreeMap<&str, Parsed>, name: &str) -> Option<Duration> {
    match fields[name] {
        Parsed::Limit(limit) => limit,
        _ => unreachable!("{name} is a limit"),
    }
}

pub fn count_of(fields: &BTreeMap<&str, Parsed>, name: &str) -> usize {
    match fields[name] {
        Parsed::Count(count) => count,
        _ => unreachable!("{name} is a count"),
    }
}

/// When both session limits are set, the absolute duration must cover the idle duration.
pub fn check_session_limits(
    idle: Option<Duration>,
    absolute: Option<Duration>,
    fields: &[Field],
    variables: &BTreeMap<String, String>,
    dialog: &BTreeMap<String, String>,
) -> Result<(), OperatingError> {
    if let (Some(idle), Some(absolute)) = (idle, absolute) {
        if absolute < idle {
            let find = |name| find_field(fields, name).expect("session limits have field definitions");
            let max_age = find("SESSION_MAX_AGE");
            let idle = effective(find("SESSION_IDLE_TIMEOUT"), variables, dialog).0;
            let value = effective(max_age, variables, dialog).0;
            return Err(refuse(max_age, Refusal::MaxAgeBelowIdle, value, idle, SESSION_TIMEOUT_BOUNDS.max));
        }
    }
    Ok(())
}
