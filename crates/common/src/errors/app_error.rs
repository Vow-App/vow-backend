use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // Database errors
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    // Validation errors
    #[error("Validation error: {0:?}")]
    Validation(validator::ValidationErrors),
    
    // Authentication/Authorization errors
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    #[error("Forbidden: {0}")]
    Forbidden(String),
    
    // Not found errors
    #[error("Not found: {0}")]
    NotFound(String),
    
    // Conflict errors
    #[error("Conflict: {0}")]
    Conflict(String),
    
    // Bad request errors
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    // Internal server errors
    #[error("Internal server error: {0}")]
    Internal(String),
    
    // JWT errors
    #[error("JWT error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    
    // Argon2 errors
    #[error("Password hashing error: {0}")]
    PasswordHashing(String),
    
    // Redis errors
    #[error("Redis error: {0}")]
    Redis(String),
    
    // File upload errors
    #[error("File upload error: {0}")]
    FileUpload(String),
    
    // External service errors
    #[error("External service error: {0}")]
    ExternalService(String),
    
    // Rate limiting errors
    #[error("Rate limit exceeded")]
    RateLimit,
    
    // Subscription errors
    #[error("Subscription error: {0}")]
    Subscription(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_response) = self.error_response();
        (status, Json(error_response)).into_response()
    }
}

impl AppError {
    fn error_response(self) -> (StatusCode, serde_json::Value) {
        match self {
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({
                        "success": false,
                        "error": {
                            "code": "DATABASE_ERROR",
                            "message": "Internal database error"
                        }
                    })
                )
            }
            
            AppError::Validation(errors) => {
                let validation_errors: HashMap<String, Vec<String>> = errors
                    .field_errors()
                    .iter()
                    .map(|(field, errors)| {
                        let error_messages: Vec<String> = errors
                            .iter()
                            .map(|error| error.message.clone())
                            .collect();
                        (field.clone(), error_messages)
                    })
                    .collect();

                (
                    StatusCode::BAD_REQUEST,
                    json!({
                        "success": false,
                        "error": {
                            "code": "VALIDATION_ERROR",
                            "message": "Request validation failed",
                            "details": validation_errors
                        }
                    })
                )
            }
            
            AppError::Unauthorized(message) => {
                (
                    StatusCode::UNAUTHORIZED,
                    json!({
                        "success": false,
                        "error": {
                            "code": "UNAUTHORIZED",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::Forbidden(message) => {
                (
                    StatusCode::FORBIDDEN,
                    json!({
                        "success": false,
                        "error": {
                            "code": "FORBIDDEN",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::NotFound(message) => {
                (
                    StatusCode::NOT_FOUND,
                    json!({
                        "success": false,
                        "error": {
                            "code": "NOT_FOUND",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::Conflict(message) => {
                (
                    StatusCode::CONFLICT,
                    json!({
                        "success": false,
                        "error": {
                            "code": "CONFLICT",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::BadRequest(message) => {
                (
                    StatusCode::BAD_REQUEST,
                    json!({
                        "success": false,
                        "error": {
                            "code": "BAD_REQUEST",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::Internal(message) => {
                tracing::error!("Internal error: {}", message);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({
                        "success": false,
                        "error": {
                            "code": "INTERNAL_ERROR",
                            "message": "Internal server error"
                        }
                    })
                )
            }
            
            AppError::Jwt(err) => {
                tracing::warn!("JWT error: {:?}", err);
                (
                    StatusCode::UNAUTHORIZED,
                    json!({
                        "success": false,
                        "error": {
                            "code": "INVALID_TOKEN",
                            "message": "Invalid or expired token"
                        }
                    })
                )
            }
            
            AppError::PasswordHashing(message) => {
                tracing::error!("Password hashing error: {}", message);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({
                        "success": false,
                        "error": {
                            "code": "PASSWORD_ERROR",
                            "message": "Password processing error"
                        }
                    })
                )
            }
            
            AppError::Redis(message) => {
                tracing::error!("Redis error: {}", message);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({
                        "success": false,
                        "error": {
                            "code": "REDIS_ERROR",
                            "message": "Cache service error"
                        }
                    })
                )
            }
            
            AppError::FileUpload(message) => {
                (
                    StatusCode::BAD_REQUEST,
                    json!({
                        "success": false,
                        "error": {
                            "code": "FILE_UPLOAD_ERROR",
                            "message": message
                        }
                    })
                )
            }
            
            AppError::ExternalService(message) => {
                tracing::error!("External service error: {}", message);
                (
                    StatusCode::BAD_GATEWAY,
                    json!({
                        "success": false,
                        "error": {
                            "code": "EXTERNAL_SERVICE_ERROR",
                            "message": "External service unavailable"
                        }
                    })
                )
            }
            
            AppError::RateLimit => {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    json!({
                        "success": false,
                        "error": {
                            "code": "RATE_LIMIT_EXCEEDED",
                            "message": "Rate limit exceeded"
                        }
                    })
                )
            }
            
            AppError::Subscription(message) => {
                (
                    StatusCode::PAYMENT_REQUIRED,
                    json!({
                        "success": false,
                        "error": {
                            "code": "SUBSCRIPTION_ERROR",
                            "message": message
                        }
                    })
                )
            }
        }
    }
}

// Helper functions for creating common errors
impl AppError {
    pub fn database_error(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
    
    pub fn validation_error(errors: validator::ValidationErrors) -> Self {
        AppError::Validation(errors)
    }
    
    pub fn unauthorized(message: impl Into<String>) -> Self {
        AppError::Unauthorized(message.into())
    }
    
    pub fn forbidden(message: impl Into<String>) -> Self {
        AppError::Forbidden(message.into())
    }
    
    pub fn not_found(message: impl Into<String>) -> Self {
        AppError::NotFound(message.into())
    }
    
    pub fn conflict(message: impl Into<String>) -> Self {
        AppError::Conflict(message.into())
    }
    
    pub fn bad_request(message: impl Into<String>) -> Self {
        AppError::BadRequest(message.into())
    }
    
    pub fn internal(message: impl Into<String>) -> Self {
        AppError::Internal(message.into())
    }
    
    pub fn file_upload(message: impl Into<String>) -> Self {
        AppError::FileUpload(message.into())
    }
    
    pub fn external_service(message: impl Into<String>) -> Self {
        AppError::ExternalService(message.into())
    }
    
    pub fn subscription_error(message: impl Into<String>) -> Self {
        AppError::Subscription(message.into())
    }
    
    pub fn user_not_found() -> Self {
        AppError::NotFound("User not found".to_string())
    }
    
    pub fn profile_not_found() -> Self {
        AppError::NotFound("Profile not found".to_string())
    }
    
    pub fn match_not_found() -> Self {
        AppError::NotFound("Match not found".to_string())
    }
    
    pub fn message_not_found() -> Self {
        AppError::NotFound("Message not found".to_string())
    }
    
    pub fn invalid_credentials() -> Self {
        AppError::Unauthorized("Invalid credentials".to_string())
    }
    
    pub fn token_expired() -> Self {
        AppError::Unauthorized("Token expired".to_string())
    }
    
    pub fn insufficient_permissions() -> Self {
        AppError::Forbidden("Insufficient permissions".to_string())
    }
}
