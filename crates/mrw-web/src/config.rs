//! Configuration parsing shared by web applications.

use std::time::Duration;

pub const MAX_SECONDS: f64 = 1000.0 * 365.0 * 86400.0;

#[derive(Debug, PartialEq)]
pub struct SettingsError(pub String);

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<crate::operating::OperatingError> for SettingsError {
    fn from(error: crate::operating::OperatingError) -> Self {
        Self(error.to_string())
    }
}

pub fn normalize_base_path(text: &str) -> Option<String> {
    let inner = text.trim().trim_matches('/');
    let valid = inner.split('/').all(|segment| {
        !segment.is_empty() && segment != "." && segment != ".." && segment.chars().all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c))
    });
    if inner.is_empty() {
        Some("/".into())
    } else if valid {
        Some(format!("/{inner}/"))
    } else {
        None
    }
}

pub fn base_path_setting(value: Option<String>, example: &str) -> Result<String, SettingsError> {
    let text = value.unwrap_or_else(|| "/".into());
    normalize_base_path(&text).ok_or_else(|| {
        SettingsError(format!("BASE_PATH={text} is no path prefix; write it like {example} with letters, digits, - . _ ~"))
    })
}

pub fn normalize_public_url(text: String) -> String {
    text.trim().trim_end_matches('/').to_owned()
}

pub fn validate_public_url(url: Option<&str>) -> Result<(), SettingsError> {
    if let Some(url) = url {
        let scheme_ok = url.starts_with("http://") || url.starts_with("https://");
        let rest = url.split_once("://").map(|(_, rest)| rest).unwrap_or_default();
        if !scheme_ok || rest.is_empty() || rest.contains('/') {
            return Err(SettingsError(
                "PUBLIC_URL must be the origin the browser uses, like https://swarm-01, without a path; the path is BASE_PATH".into(),
            ));
        }
    }
    Ok(())
}

pub fn parse_bool(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub fn boolean_setting(name: &str, value: Option<String>, default: bool) -> Result<bool, SettingsError> {
    match value {
        None => Ok(default),
        Some(text) => parse_bool(&text).ok_or_else(|| SettingsError(format!("{name}={text} is neither true nor false"))),
    }
}

pub fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse::<u16>().ok().filter(|port| *port != 0)
}

pub fn parse_duration(text: &str) -> Option<Duration> {
    let text = text.trim();
    let split = text.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let number: f64 = number.parse().ok()?;
    let seconds = match unit.trim() {
        "ms" => number / 1000.0,
        "" | "s" => number,
        "m" => number * 60.0,
        "h" => number * 3600.0,
        "d" => number * 86400.0,
        "y" => number * 365.0 * 86400.0,
        _ => return None,
    };
    // longer than a thousand years is a typing error, and would overflow the time arithmetic
    (seconds.is_finite() && (0.0..=MAX_SECONDS).contains(&seconds)).then(|| Duration::from_secs_f64(seconds))
}

pub fn loggable_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return "<no address>".into() };
    if scheme.is_empty() || !scheme.chars().all(|c| c.is_ascii_alphabetic()) {
        return "<no address>".into();
    }
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}{path}")
}

pub fn url_host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split('/').next()?;
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next()?
    } else {
        authority.rsplit_once(':').map_or(authority, |(host, _)| host)
    };
    (!host.is_empty()).then_some(host)
}
