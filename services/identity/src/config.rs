use std::net::SocketAddr;

use validator::Validate;

#[derive(Debug, Clone, Validate)]
pub struct IdentityConfig {
    #[validate(length(min = 1))]
    pub service_name: String,

    pub http_addr: SocketAddr,

    #[validate(length(min = 1))]
    pub database_url: String,

    #[validate(length(min = 1))]
    pub redis_url: String,

    #[validate(length(min = 1))]
    pub jwt_private_key_pem: String,

    #[validate(length(min = 1))]
    pub jwt_issuer: String,

    #[validate(length(min = 1))]
    pub jwt_audience: String,

    pub access_token_ttl_seconds: i64,
    pub refresh_token_ttl_seconds: i64,

    #[validate(length(min = 1))]
    pub argon2_secret_salt: String,

    #[validate(length(min = 1))]
    pub refresh_token_pepper: String,

    pub otel_exporter_url: Option<String>,
    pub rust_log: Option<String>,
}

impl IdentityConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "identity".to_string());
        let http_addr: SocketAddr = std::env::var("HTTP_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
            .parse()?;

        let database_url = std::env::var("DATABASE_URL")?;
        let redis_url = std::env::var("REDIS_URL")?;

        let jwt_private_key_pem = std::env::var("JWT_PRIVATE_KEY")?;
        let jwt_issuer = std::env::var("JWT_ISSUER").unwrap_or_else(|_| "vow-identity".to_string());
        let jwt_audience = std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "vow".to_string());

        let access_token_ttl_seconds: i64 = std::env::var("ACCESS_TOKEN_TTL_SECONDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15 * 60);
        let refresh_token_ttl_seconds: i64 = std::env::var("REFRESH_TOKEN_TTL_SECONDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30 * 24 * 60 * 60);

        let argon2_secret_salt = std::env::var("ARGON2_SECRET_SALT")?;
        let refresh_token_pepper = std::env::var("REFRESH_TOKEN_PEPPER")?;

        let otel_exporter_url = std::env::var("OTEL_EXPORTER_URL")
            .ok()
            .filter(|s| !s.is_empty());
        let rust_log = std::env::var("RUST_LOG").ok().filter(|s| !s.is_empty());

        let cfg = Self {
            service_name,
            http_addr,
            database_url,
            redis_url,
            jwt_private_key_pem,
            jwt_issuer,
            jwt_audience,
            access_token_ttl_seconds,
            refresh_token_ttl_seconds,
            argon2_secret_salt,
            refresh_token_pepper,
            otel_exporter_url,
            rust_log,
        };

        cfg.validate()?;
        Ok(cfg)
    }
}
