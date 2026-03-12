//! Central error type for the API (GraphQL and services).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("validation: {0}")]
    Validation(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("not_found: {0}")]
    NotFound(String),

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("quota_exceeded: {0}")]
    QuotaExceeded(String),

    #[error("blocked")]
    Blocked,

    #[error("internal: {0}")]
    Internal(#[from] anyhow::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Internal(anyhow::Error::from(e))
    }
}

impl AppError {
    pub fn stable_code(&self) -> &'static str {
        match self {
            AppError::Validation(_) => "validation_error",
            AppError::Unauthorized => "unauthorized",
            AppError::NotFound(_) => "not_found",
            AppError::Conflict(_) => "conflict",
            AppError::QuotaExceeded(_) => "quota_exceeded",
            AppError::Blocked => "blocked",
            AppError::Internal(_) => "internal",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_code_variants() {
        assert_eq!(
            AppError::Validation("x".into()).stable_code(),
            "validation_error"
        );
        assert_eq!(AppError::Unauthorized.stable_code(), "unauthorized");
        assert_eq!(AppError::NotFound("x".into()).stable_code(), "not_found");
        assert_eq!(AppError::Conflict("x".into()).stable_code(), "conflict");
        assert_eq!(
            AppError::QuotaExceeded("x".into()).stable_code(),
            "quota_exceeded"
        );
        assert_eq!(AppError::Blocked.stable_code(), "blocked");
        assert_eq!(
            AppError::Internal(anyhow::anyhow!("e")).stable_code(),
            "internal"
        );
    }

    #[test]
    fn from_sqlx_error() {
        let e = sqlx::Error::PoolTimedOut;
        let app: AppError = e.into();
        assert_eq!(app.stable_code(), "internal");
    }

    #[test]
    fn display_messages() {
        assert!(AppError::Validation("bad".into())
            .to_string()
            .contains("validation"));
        assert!(AppError::NotFound("id".into())
            .to_string()
            .contains("not_found"));
    }
}
