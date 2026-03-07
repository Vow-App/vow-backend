use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};

use crate::errors::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,      // Subject (user ID)
    pub exp: i64,         // Expiration time
    pub iat: i64,         // Issued at
    pub iss: String,       // Issuer
    pub aud: String,       // Audience
    pub jti: String,       // JWT ID
}

pub struct JwtService {
    access_secret: String,
    refresh_secret: String,
    access_duration: chrono::Duration,
    refresh_duration: chrono::Duration,
}

impl JwtService {
    pub fn new() -> Result<Self, AppError> {
        let access_secret = std::env::var("JWT_SECRET")
            .map_err(|_| AppError::internal("JWT_SECRET environment variable not set"))?;
        
        let refresh_secret = std::env::var("JWT_REFRESH_SECRET")
            .map_err(|_| AppError::internal("JWT_REFRESH_SECRET environment variable not set"))?;

        Ok(Self {
            access_secret,
            refresh_secret,
            access_duration: chrono::Duration::hours(1),  // 1 hour for access tokens
            refresh_duration: chrono::Duration::days(30), // 30 days for refresh tokens
        })
    }

    pub fn create_access_token(&self, user_id: Uuid) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = now + self.access_duration;

        let claims = Claims {
            sub: user_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            iss: "vow-api".to_string(),
            aud: "vow-client".to_string(),
            jti: Uuid::new_v4().to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.access_secret.as_ref()),
        )
        .map_err(|e| AppError::internal(format!("Failed to create access token: {}", e)))
    }

    pub fn create_refresh_token(&self, user_id: Uuid) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = now + self.refresh_duration;

        let claims = Claims {
            sub: user_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            iss: "vow-api".to_string(),
            aud: "vow-client".to_string(),
            jti: Uuid::new_v4().to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.refresh_secret.as_ref()),
        )
        .map_err(|e| AppError::internal(format!("Failed to create refresh token: {}", e)))
    }

    pub fn verify_access_token(&self, token: &str) -> Result<Claims, AppError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.access_secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|e| AppError::unauthorized(format!("Invalid access token: {}", e)))?;

        // Check if token is expired
        if Utc::now().timestamp() > token_data.claims.exp {
            return Err(AppError::token_expired());
        }

        Ok(token_data.claims)
    }

    pub fn verify_refresh_token(&self, token: &str) -> Result<Claims, AppError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.refresh_secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|e| AppError::unauthorized(format!("Invalid refresh token: {}", e)))?;

        // Check if token is expired
        if Utc::now().timestamp() > token_data.claims.exp {
            return Err(AppError::token_expired());
        }

        Ok(token_data.claims)
    }

    pub fn extract_user_id(&self, token: &str) -> Result<Uuid, AppError> {
        let claims = self.verify_access_token(token)?;
        Uuid::parse_str(&claims.sub)
            .map_err(|e| AppError::internal(format!("Invalid user ID in token: {}", e)))
    }

    pub fn extract_user_id_from_refresh(&self, token: &str) -> Result<Uuid, AppError> {
        let claims = self.verify_refresh_token(token)?;
        Uuid::parse_str(&claims.sub)
            .map_err(|e| AppError::internal(format!("Invalid user ID in refresh token: {}", e)))
    }
}

// Legacy functions for backward compatibility
pub fn encoding_key_from_pem(pem: &str) -> anyhow::Result<EncodingKey> {
    Ok(EncodingKey::from_rsa_pem(pem.as_bytes())?)
}

pub fn decoding_key_from_jwk_n_e(n: &str, e: &str) -> anyhow::Result<DecodingKey> {
    let n = URL_SAFE_NO_PAD.decode(n.as_bytes())?;
    let e = URL_SAFE_NO_PAD.decode(e.as_bytes())?;
    Ok(DecodingKey::from_rsa_components(
        &base64::engine::general_purpose::STANDARD.encode(n),
        &base64::engine::general_purpose::STANDARD.encode(e),
    )?)
}

// Convenience functions
pub fn create_access_token(user_id: Uuid) -> Result<String, AppError> {
    let jwt_service = JwtService::new()?;
    jwt_service.create_access_token(user_id)
}

pub fn create_refresh_token(user_id: Uuid) -> Result<String, AppError> {
    let jwt_service = JwtService::new()?;
    jwt_service.create_refresh_token(user_id)
}
