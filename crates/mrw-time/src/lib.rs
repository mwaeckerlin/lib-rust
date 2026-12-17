//! Calendar functions shared by native and browser applications.

use std::time::Duration;
#[cfg(not(target_family = "wasm"))]
use std::time::{SystemTime, UNIX_EPOCH};

pub mod sampling;
pub mod utc;
pub mod zurich;

#[cfg(not(target_family = "wasm"))]
pub fn unix_micros() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|duration| duration.as_micros()).unwrap_or_default()
}

pub fn duration_seconds(duration: Duration) -> i64 {
    i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
}
