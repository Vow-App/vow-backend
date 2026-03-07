use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, Validation, DecodingKey};
use serde_json::json;
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug)]
pub struct AuthUser {
    pub user_id: Uuid,
}

#[derive(Debug)]
pub struct AuthService {
    pub jwt_secret: String,
}

impl AuthService {
    pub fn new(jwt_secret: String) -> Self {
        Self { jwt_secret }
    }
}

pub async fn auth_middleware(
    State(auth_service): State<AuthService>,
    mut request: Request,
    next: Next,
) -> Result<Response, Response> {
    // Skip auth for certain routes
    let path = request.uri().path();
    if path.starts_with("/api/v1/auth/signup") 
        || path.starts_with("/api/v1/auth/login") 
        || path.starts_with("/api/v1/auth/reset-password")
        || path.starts_with("/health")
        || path.starts_with("/metrics") {
        return Ok(next.run(request).await);
    }

    // Extract token from Authorization header
    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let token = match auth_header {
        Some(header) => {
            if let Some(token_part) = header.strip_prefix("Bearer ") {
                token_part
            } else {
                return Err(AppError::unauthorized("Invalid authorization header").into_response());
            }
        }
        None => {
            return Err(AppError::unauthorized("Missing authorization header").into_response());
        }
    };

    // Validate JWT token
    let token_data = match decode::<jwt_claims::Claims>(
        token,
        &DecodingKey::from_secret(auth_service.jwt_secret.as_ref()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(err) => {
            tracing::warn!("JWT decode error: {:?}", err);
            return Err(AppError::unauthorized("Invalid token").into_response());
        }
    };

    // Check token expiration
    if chrono::Utc::now() > token_data.claims.exp {
        return Err(AppError::token_expired().into_response());
    }

    // Add user info to request extensions
    let auth_user = AuthUser {
        user_id: token_data.claims.sub,
    };
    request.extensions_mut().insert(auth_user);

    Ok(next.run(request).await)
}

// JWT Claims structure
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: Uuid,        // User ID
    pub exp: i64,         // Expiration time
    pub iat: i64,         // Issued at
    pub iss: String,       // Issuer
}

pub fn create_access_token(user_id: Uuid) -> Result<String, AppError> {
    let now = chrono::Utc::now();
    let exp = now + chrono::Duration::hours(1); // 1 hour expiration

    let claims = Claims {
        sub: user_id,
        exp: exp.timestamp(),
        iat: now.timestamp(),
        iss: "vow-api".to_string(),
    };

    let secret = std::env::var("JWT_SECRET")
        .map_err(|_| AppError::internal("JWT_SECRET not configured"))?;

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|e| AppError::internal(format!("JWT encoding error: {}", e)))
}

pub fn create_refresh_token(user_id: Uuid) -> Result<String, AppError> {
    let now = chrono::Utc::now();
    let exp = now + chrono::Duration::days(30); // 30 days expiration

    let claims = Claims {
        sub: user_id,
        exp: exp.timestamp(),
        iat: now.timestamp(),
        iss: "vow-api".to_string(),
    };

    let secret = std::env::var("JWT_REFRESH_SECRET")
        .map_err(|_| AppError::internal("JWT_REFRESH_SECRET not configured"))?;

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|e| AppError::internal(format!("JWT encoding error: {}", e)))
}
