use axum::http::{HeaderMap, HeaderValue, header};

/// Looks up a cookie in the first Cookie header value.
pub fn read_first(headers: &HeaderMap, name: &str) -> Option<String> {
    read(headers.get(header::COOKIE), name)
}

/// Looks up a cookie across all Cookie header values in order.
pub fn read_all(headers: &HeaderMap, name: &str) -> Option<String> {
    read(headers.get_all(header::COOKIE).iter(), name)
}

/// Returns the first matching cookie in the supplied header values.
fn read<'a>(headers: impl IntoIterator<Item = &'a HeaderValue>, name: &str) -> Option<String> {
    headers.into_iter().filter_map(|value| value.to_str().ok()).flat_map(|value| value.split(';')).find_map(|pair| {
        let (key, value) = pair.trim().split_once('=')?;
        (key == name).then(|| value.to_owned())
    })
}

/// Formats an HTTP-only cookie using the application's path and session policy.
pub fn http_only(name: &str, value: &str, path: &str, secure: bool, same_site: &str, max_age_seconds: Option<i128>) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    let age = max_age_seconds.map(|seconds| format!("; Max-Age={seconds}")).unwrap_or_default();
    HeaderValue::from_str(&format!("{name}={value}; Path={path}; HttpOnly{secure}; SameSite={same_site}{age}")).expect("cookie is ASCII")
}
