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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_response_validation() {
        let e = AppError::Validation("invalid input".to_string());
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn error_response_unauthorized() {
        let e = AppError::Unauthorized;
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn error_response_not_found() {
        let e = AppError::NotFound;
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn error_response_conflict() {
        let e = AppError::Conflict("duplicate".to_string());
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[test]
    fn error_response_internal() {
        let e = AppError::Internal(anyhow::anyhow!("db error"));
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn error_response_parts() {
        let e = AppError::Validation("msg".to_string());
        let res = e.into_response();
        let (parts, _body) = res.into_parts();
        assert_eq!(parts.status, StatusCode::BAD_REQUEST);
    }
}
