use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

pub enum ExistingHeaders {
    Preserve,
    Replace,
}

pub struct SecurityHeaders {
    pub content_security_policy: HeaderValue,
    pub referrer_policy: HeaderValue,
    pub no_store: bool,
    pub permissions_policy: Option<HeaderValue>,
}

impl SecurityHeaders {
    pub fn apply(self, headers: &mut HeaderMap, existing: ExistingHeaders) {
        let values = [
            (header::CONTENT_SECURITY_POLICY, self.content_security_policy),
            (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY")),
            (header::REFERRER_POLICY, self.referrer_policy),
        ];
        let cache = self.no_store.then(|| (header::CACHE_CONTROL, HeaderValue::from_static("no-store")));
        let permissions = self.permissions_policy.map(|value| (header::HeaderName::from_static("permissions-policy"), value));
        for (name, value) in values.into_iter().chain(cache).chain(permissions) {
            match existing {
                ExistingHeaders::Preserve => { headers.entry(name).or_insert(value); }
                ExistingHeaders::Replace => { headers.insert(name, value); }
            }
        }
    }
}

/// Builds the policy for an interface that uses the shared live WebSocket.
pub fn live_content_security_policy(sources: &str) -> HeaderValue {
    let startup = crate::startup::script_source();
    let policy = format!("default-src 'self'; script-src 'self' 'wasm-unsafe-eval' {startup}; style-src 'self'; img-src 'self' data:; \
        connect-src 'self'{sources}; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; object-src 'none'");
    HeaderValue::from_str(&policy).expect("validated CSP sources")
}

/// Serves static bytes with the media type inferred from the file name.
pub fn asset(name: &str, data: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    ([(header::CONTENT_TYPE, mime.as_ref())], data).into_response()
}

/// Requires revalidation of the asset and identifies its bytes with a strong ETag.
pub fn revalidating_asset(name: &str, data: Vec<u8>) -> Response {
    let etag = format!("\"{}\"", crate::secrets::hex(&Sha256::digest(&data)));
    let mut response = asset(name, data);
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response.headers_mut().insert(header::ETAG, HeaderValue::from_str(&etag).expect("etag is ASCII"));
    response
}

/// Opens a new same-site navigation so the browser sends the Strict session cookie.
pub fn continue_to(target: &str, title: &str, cookies: impl IntoIterator<Item = HeaderValue>) -> Response {
    let target = crate::startup::escape_attribute(target);
    let title = crate::startup::escape_attribute(title);
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"refresh\" content=\"0;url={target}\"><title>{title}</title><a href=\"{target}\">{title}</a>"
    );
    let mut response = ([(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"))], body).into_response();
    for cookie in cookies {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

pub async fn health() -> &'static str {
    "ok"
}
