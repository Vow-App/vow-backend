use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use rand::RngCore;
use serde::Serialize;
use sha2::Sha256;
use uuid::Uuid;

use crate::config::IdentityConfig;

pub fn hash_password(cfg: &IdentityConfig, password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut rand::thread_rng());
    let argon2 = Argon2::default();

    let salted = format!("{}{}", cfg.argon2_secret_salt, password);
    let hash = argon2
        .hash_password(salted.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?
        .to_string();
    Ok(hash)
}

pub fn verify_password(
    cfg: &IdentityConfig,
    password: &str,
    password_hash: &str,
) -> anyhow::Result<bool> {
    let parsed = PasswordHash::new(password_hash).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let argon2 = Argon2::default();

    let salted = format!("{}{}", cfg.argon2_secret_salt, password);
    Ok(argon2.verify_password(salted.as_bytes(), &parsed).is_ok())
}

pub fn generate_refresh_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn refresh_token_hash(cfg: &IdentityConfig, refresh_token: &str) -> anyhow::Result<String> {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_from_slice(cfg.refresh_token_pepper.as_bytes())?;
    mac.update(refresh_token.as_bytes());
    let out = mac.finalize().into_bytes();
    Ok(hex::encode(out))
}

#[derive(Debug, Serialize)]
pub struct AccessClaims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
    pub aud: String,
    pub jti: String,
    pub sid: String,
}

pub fn sign_access_token(
    cfg: &IdentityConfig,
    encoding_key: &EncodingKey,
    user_id: Uuid,
    session_id: Uuid,
) -> anyhow::Result<(String, i64)> {
    let now = Utc::now();
    let exp = now + Duration::seconds(cfg.access_token_ttl_seconds);

    let claims = AccessClaims {
        sub: user_id.to_string(),
        exp: exp.timestamp() as usize,
        iat: now.timestamp() as usize,
        iss: cfg.jwt_issuer.clone(),
        aud: cfg.jwt_audience.clone(),
        jti: Uuid::new_v4().to_string(),
        sid: session_id.to_string(),
    };

    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(current_kid(cfg, encoding_key)?);

    let token = jsonwebtoken::encode(&header, &claims, encoding_key)?;
    Ok((token, cfg.access_token_ttl_seconds))
}

fn current_kid(cfg: &IdentityConfig, _encoding_key: &EncodingKey) -> anyhow::Result<String> {
    Ok(format!("{}-v1", cfg.jwt_issuer))
}
