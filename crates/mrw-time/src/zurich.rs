//! Civil time in Europe/Zurich, using the changeover rules in force since 1996.

pub use crate::utc::civil_from_days;

pub const DAY: i64 = 86400;

/// Days since 1970-01-01 of a date of the Gregorian calendar.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// 1 for Monday to 7 for Sunday; 1970-01-01 was a Thursday.
pub fn weekday(days: i64) -> u32 {
    ((days + 3).rem_euclid(7) + 1) as u32
}

/// The last Sunday of a month with 31 days, in days since 1970-01-01.
fn last_sunday(year: i64, month: u32) -> i64 {
    let last = days_from_civil(year, month, 31);
    last - i64::from(weekday(last) % 7)
}

/// Seconds east of UTC at a UTC time.
pub fn offset(utc: i64) -> i64 {
    let (year, _, _) = civil_from_days(utc.div_euclid(DAY));
    let start = last_sunday(year, 3) * DAY + 3600;
    let end = last_sunday(year, 10) * DAY + 3600;
    if utc >= start && utc < end { 7200 } else { 3600 }
}

/// The local time of a UTC time, as seconds since 1970-01-01 of the local clock.
pub fn local(utc: i64) -> i64 {
    utc + offset(utc)
}

/// The local date of a UTC time, in days since 1970-01-01.
pub fn local_day(utc: i64) -> i64 {
    local(utc).div_euclid(DAY)
}

/// The UTC time of the local midnight that starts a day; a change of the clock happens at 02:00
/// or 03:00, so midnight always exists once.
pub fn midnight(days: i64) -> i64 {
    let winter = days * DAY - 3600;
    if offset(winter) == 3600 { winter } else { days * DAY - 7200 }
}

/// How often a local clock time occurs on its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    Once,
    /// The clock skips it: from 02:00 to 03:00 on the last Sunday of March.
    Missing,
    /// The clock shows it twice: from 03:00 back to 02:00 on the last Sunday of October.
    Twice,
}

/// The UTC time at which the local clock of day `days` shows `seconds` after midnight. A time
/// the clock skips gives the end of the skip (03:00 summer time); a time it shows twice gives
/// the first of the two.
pub fn at_clock(days: i64, seconds: i64) -> (i64, Clock) {
    let wall = days * DAY + seconds;
    let (summer, winter) = (wall - 7200, wall - 3600);
    match (local(summer) == wall, local(winter) == wall) {
        (true, true) => (summer, Clock::Twice),
        (true, false) => (summer, Clock::Once),
        (false, true) => (winter, Clock::Once),
        // the skip starts at 01:00 UTC, when the clock jumps from 02:00 to 03:00
        (false, false) => (days * DAY + 3600, Clock::Missing),
    }
}

/// Yesterday at the clock time of `now`: the comparison point of “Yesterday up to this time”.
pub fn yesterday_at_clock(now: i64) -> (i64, Clock) {
    let wall = local(now);
    at_clock(wall.div_euclid(DAY) - 1, wall.rem_euclid(DAY))
}

pub fn days_in_month(year: i64, month: u32) -> i64 {
    let (next_year, next_month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    days_from_civil(next_year, next_month, 1) - days_from_civil(year, month, 1)
}

pub fn days_in_year(year: i64) -> i64 {
    days_from_civil(year + 1, 1, 1) - days_from_civil(year, 1, 1)
}

/// `YYYY-MM-DD` of the years 1970 to 9999, in days since 1970-01-01.
pub fn parse_date(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let digits = bytes.iter().enumerate().all(|(i, b)| if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() });
    if bytes.len() != 10 || !digits {
        return None;
    }
    let year: i64 = text[0..4].parse().ok()?;
    let month: u32 = text[5..7].parse().ok()?;
    let day: u32 = text[8..10].parse().ok()?;
    if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) || day == 0 || i64::from(day) > days_in_month(year, month) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

pub fn format_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}
