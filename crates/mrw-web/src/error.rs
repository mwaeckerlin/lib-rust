//! An HTTP error with a stable code, a message and structured parameters.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub params: Value,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>, params: Value) -> ApiError {
        ApiError { status, code, message: message.into(), params }
    }

    pub fn no_session() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "no_session", "no valid session; log in", json!({}))
    }

    pub fn session_expired() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "session_expired", "the session expired; log in again", json!({}))
    }

    pub fn csrf() -> ApiError {
        ApiError::new(StatusCode::FORBIDDEN, "csrf", "the request lacks the token of its session", json!({}))
    }

    pub fn bad_request(message: impl Into<String>) -> ApiError {
        ApiError::new(StatusCode::BAD_REQUEST, "bad_request", message, json!({}))
    }

    pub fn internal(message: impl Into<String>) -> ApiError {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", message, json!({}))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if self.status.is_server_error() {
            tracing::warn!(code = self.code, message = %self.message, "request failed");
        }
        (self.status, Json(json!({ "code": self.code, "message": self.message, "params": self.params }))).into_response()
    }
}

pub async fn api_not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not_found", "no such address", json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_http_error_keeps_its_status_and_structured_details() {
        let response = ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "invalid value",
            json!({"min": 0, "max": 100}),
        ).into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body = axum::body::to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), json!({
            "code": "validation",
            "message": "invalid value",
            "params": {"min": 0, "max": 100},
        }));
    }
}
