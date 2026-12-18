//! Errors and request options shared by browser clients.

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ErrorBody {
    pub code: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub params: Value,
}

impl ErrorBody {
    pub fn from_response(status: u16, text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_else(|_| Self {
            code: "service_unreachable".into(),
            message: format!("HTTP {status}: {}", text.chars().take(200).collect::<String>()),
            params: Value::Null,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    Offline,
    Unreachable(String),
    Api { status: u16, body: ErrorBody },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfflineTarget {
    Backend,
    Device,
}

impl Failure {
    pub fn session_ended(&self) -> bool {
        matches!(self, Self::Api { status: 401, body }
            if matches!(body.code.as_str(), "no_session" | "session_expired"))
    }

    pub fn is_connection_loss(&self) -> bool {
        self.offline_target().is_some()
    }

    pub fn offline_target(&self) -> Option<OfflineTarget> {
        match self {
            Self::Offline | Self::Unreachable(_) => Some(OfflineTarget::Backend),
            Self::Api { body, .. } if matches!(body.code.as_str(), "device_unreachable" | "device_timeout") => Some(OfflineTarget::Device),
            Self::Api { status: 502..=504, body } if body.code == "service_unreachable" => Some(OfflineTarget::Backend),
            _ => None,
        }
    }

    pub fn code(&self) -> String {
        match self {
            Self::Offline => "offline".into(),
            Self::Unreachable(_) => "service_unreachable".into(),
            Self::Api { body, .. } => body.code.clone(),
        }
    }

    pub fn detail(&self) -> String {
        match self {
            Self::Offline => String::new(),
            Self::Unreachable(detail) => detail.clone(),
            Self::Api { status, body } => format!("HTTP {status} {}: {}", body.code, body.message),
        }
    }

    pub fn params(&self) -> &Value {
        match self {
            Self::Api { body, .. } => &body.params,
            _ => &Value::Null,
        }
    }

    /// Whether a failed read can be sent again after the browser drops a connection.
    pub fn lost_in_network(&self) -> bool {
        match self {
            Self::Unreachable(detail) => {
                let detail = detail.to_ascii_lowercase();
                !detail.contains("timeout") && !detail.contains("abort")
            }
            _ => false,
        }
    }
}

impl From<ErrorBody> for Failure {
    fn from(body: ErrorBody) -> Self {
        Self::Api { status: 0, body }
    }
}

pub const RETRY_AFTER_MS: u32 = 1_000;

pub fn with_timeout(request: RequestBuilder, timeout_ms: u32) -> RequestBuilder {
    let signal = web_sys::AbortSignal::timeout_with_u32(timeout_ms);
    request.abort_signal(Some(&signal))
}

pub fn json_post(path: &str, csrf: &str, body: &Value, timeout_ms: u32) -> Result<Request, gloo_net::Error> {
    with_timeout(Request::post(&crate::session::url(path)), timeout_ms)
        .header("x-csrf-token", csrf).json(body)
}

pub async fn response_text(
    request: Result<Request, gloo_net::Error>,
    error: fn(gloo_net::Error) -> Failure,
) -> Result<(Response, String), Failure> {
    let response = request.map_err(error)?.send().await.map_err(error)?;
    let text = response.text().await.map_err(error)?;
    Ok((response, text))
}

/// Formats the shared error message fields and any fields supplied by the service.
pub fn failure_text(
    failure: &Failure,
    known: impl FnOnce(&str) -> bool,
    text_parameter: impl Fn(&str, &str) -> String,
    additional: impl FnOnce(&dyn Fn(&str) -> String) -> Vec<(&'static str, String)>,
    validation_reason: impl FnOnce(&dyn Fn(&str) -> String) -> String,
) -> String {
    use crate::text::{t, tf};
    let code = failure.code();
    let key = format!("error.{code}");
    if !known(&key) {
        return tf("error.unknown", &[("code", code)]);
    }
    let param = |name: &str| {
        failure.params().get(name).map(|value| match (value.as_str(), value.as_f64()) {
            (Some(text), _) => text_parameter(name, text),
            (None, Some(number)) => crate::format::number(number, if number.fract() == 0.0 { 0 } else { 1 }),
            (None, None) => value.to_string(),
        }).unwrap_or_default()
    };
    let mut args: Vec<_> = ["status", "seconds", "detail", "min", "max", "value"].into_iter()
        .map(|name| (name, param(name))).collect();
    let setting = param("setting");
    args.push(("setting", if setting.is_empty() { setting } else { t(&format!("operating.{setting}")) }));
    args.extend(additional(&param));
    if code == "validation" {
        args.push(("reason", validation_reason(&param)));
    }
    tf(&key, &args)
}
