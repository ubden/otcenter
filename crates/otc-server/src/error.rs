use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use otc_core::DriverError;
use otc_store::StoreError;
use serde_json::json;

pub type ApiResult<T> = Result<T, ApiError>;

/// An error the UI translates by its `code`; `detail` is technical and in English.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub detail: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            detail: detail.into(),
        }
    }

    pub fn invalid(code: &str) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, "")
    }

    pub fn conflict(code: &str) -> Self {
        Self::new(StatusCode::CONFLICT, code, "")
    }

    pub fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", "")
    }

    pub fn not_found(what: &str) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", what)
    }

    pub fn internal(e: impl std::fmt::Display) -> Self {
        tracing::error!("{e}");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", "")
    }
}

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::NotFound(what) => Self::not_found(what),
            StoreError::Conflict(code) => Self::conflict(code),
            StoreError::Invalid(field) => Self::invalid(&format!("invalid_{field}")),
            e => Self::internal(e),
        }
    }
}

impl From<DriverError> for ApiError {
    fn from(e: DriverError) -> Self {
        let kind = serde_json::to_value(e.kind())
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        Self::new(
            StatusCode::BAD_GATEWAY,
            format!("device_{kind}"),
            e.to_string(),
        )
    }
}

impl From<std::io::Error> for ApiError {
    fn from(e: std::io::Error) -> Self {
        Self::internal(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "code": self.code, "detail": self.detail })),
        )
            .into_response()
    }
}
