use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation_error")]
    Validation(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("not_found")]
    NotFound,

    #[error("conflict")]
    Conflict(String),

    #[error("internal")]
    Internal(#[from] anyhow::Error),
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    pub request_id: Option<String>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match &self {
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, "validation_error", msg.clone()),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "unauthorized".to_string(),
            ),
            AppError::NotFound => (StatusCode::NOT_FOUND, "not_found", "not_found".to_string()),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg.clone()),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "internal".to_string(),
            ),
        };

        let body = ErrorResponse {
            code: code.to_string(),
            message,
            request_id: None,
        };

        (status, Json(body)).into_response()
    }
}
