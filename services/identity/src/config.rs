use std::net::SocketAddr;

use rsa::pkcs8::EncodePrivateKey;
use rsa::RsaPrivateKey;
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
        // Use IDENTITY_HTTP_ADDR so the service doesn't share HTTP_ADDR with the main API (3000)
        let http_addr: SocketAddr = std::env::var("IDENTITY_HTTP_ADDR")
            .or_else(|_| std::env::var("HTTP_ADDR"))
            .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
            .parse()?;

        let database_url = std::env::var("DATABASE_URL")?;
        let redis_url = std::env::var("REDIS_URL")?;

        let jwt_private_key_pem = if let Ok(path) = std::env::var("JWT_PRIVATE_KEY_FILE") {
            let path = path.trim();
            if std::path::Path::new(path).exists() {
                std::fs::read_to_string(path)
                    .map_err(|e| anyhow::anyhow!("JWT_PRIVATE_KEY_FILE: {}", e))?
            } else {
                // Generate a new 2048-bit RSA key and write it for next runs
                let mut rng = rand::rngs::OsRng;
                let priv_key = RsaPrivateKey::new(&mut rng, 2048)
                    .map_err(|e| anyhow::anyhow!("RSA key gen: {}", e))?;
                let pem = priv_key
                    .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
                    .map_err(|e| anyhow::anyhow!("RSA PEM encode: {}", e))?;
                if let Some(parent) = std::path::Path::new(path).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(path, pem.as_bytes())
                    .map_err(|e| anyhow::anyhow!("JWT_PRIVATE_KEY_FILE write: {}", e))?;
                tracing::info!(path = %path, "Generated new JWT private key file");
                pem.to_string()
            }
        } else {
            let from_env = std::env::var("JWT_PRIVATE_KEY").unwrap_or_default();
            let from_env = from_env.trim();
            if !from_env.is_empty() {
                from_env.to_string()
            } else {
                // Dev/convenience: no key configured → generate ephemeral key (tokens invalid after restart)
                let mut rng = rand::rngs::OsRng;
                let priv_key = RsaPrivateKey::new(&mut rng, 2048)
                    .map_err(|e| anyhow::anyhow!("RSA key gen: {}", e))?;
                let pem = priv_key
                    .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
                    .map_err(|e| anyhow::anyhow!("RSA PEM encode: {}", e))?;
                tracing::warn!(
                    "JWT_PRIVATE_KEY and JWT_PRIVATE_KEY_FILE are empty or unset: using an ephemeral key. \
                     Tokens will be invalid after restart. Set JWT_PRIVATE_KEY (or JWT_PRIVATE_KEY_FILE) for production."
                );
                pem.to_string()
            }
        };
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::SocketAddr;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn clear_identity_env() {
        for (k, _) in std::env::vars() {
            if k.starts_with("SERVICE_NAME")
                || k.starts_with("IDENTITY_HTTP_ADDR")
                || k.starts_with("HTTP_ADDR")
                || k.starts_with("DATABASE_URL")
                || k.starts_with("REDIS_URL")
                || k.starts_with("JWT_PRIVATE_KEY")
                || k.starts_with("JWT_PRIVATE_KEY_FILE")
                || k.starts_with("JWT_ISSUER")
                || k.starts_with("JWT_AUDIENCE")
                || k.starts_with("ACCESS_TOKEN_TTL_SECONDS")
                || k.starts_with("REFRESH_TOKEN_TTL_SECONDS")
                || k.starts_with("ARGON2_SECRET_SALT")
                || k.starts_with("REFRESH_TOKEN_PEPPER")
                || k.starts_with("OTEL_EXPORTER_URL")
                || k.starts_with("RUST_LOG")
            {
                std::env::remove_var(k);
            }
        }
    }

    #[test]
    fn from_env_missing_required_vars_errors() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_identity_env();
        // Only set a subset of required variables to ensure we get an error.
        std::env::set_var("DATABASE_URL", "postgres://localhost/test");
        // REDIS_URL is missing, so from_env must fail.
        let res = IdentityConfig::from_env();
        assert!(res.is_err());
        clear_identity_env();
    }

    #[test]
    fn from_env_with_inline_private_key_ok() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_identity_env();

        std::env::set_var("SERVICE_NAME", "identity-test");
        std::env::set_var("IDENTITY_HTTP_ADDR", "127.0.0.1:4000");
        std::env::set_var("DATABASE_URL", "postgres://localhost/testdb");
        std::env::set_var("REDIS_URL", "redis://localhost/0");
        std::env::set_var("JWT_PRIVATE_KEY", "dummy-key");
        std::env::set_var("JWT_ISSUER", "issuer");
        std::env::set_var("JWT_AUDIENCE", "aud");
        std::env::set_var("ARGON2_SECRET_SALT", "salt");
        std::env::set_var("REFRESH_TOKEN_PEPPER", "pepper");

        let cfg = IdentityConfig::from_env().unwrap();
        assert_eq!(cfg.service_name, "identity-test");
        assert_eq!(
            cfg.http_addr,
            "127.0.0.1:4000".parse::<SocketAddr>().unwrap()
        );
        assert_eq!(cfg.database_url, "postgres://localhost/testdb");
        assert_eq!(cfg.redis_url, "redis://localhost/0");
        assert_eq!(cfg.jwt_issuer, "issuer");
        assert_eq!(cfg.jwt_audience, "aud");

        clear_identity_env();
    }

    #[test]
    fn from_env_with_private_key_file_existing_ok() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_identity_env();

        let temp_dir = tempfile::tempdir().unwrap();
        let key_path = temp_dir.path().join("jwt.pem");

        std::fs::write(&key_path, "dummy-pem").unwrap();

        std::env::set_var("SERVICE_NAME", "identity-test");
        std::env::set_var("IDENTITY_HTTP_ADDR", "127.0.0.1:4001");
        std::env::set_var("DATABASE_URL", "postgres://localhost/testdb");
        std::env::set_var("REDIS_URL", "redis://localhost/0");
        std::env::set_var("JWT_PRIVATE_KEY_FILE", &key_path);
        std::env::set_var("ARGON2_SECRET_SALT", "salt");
        std::env::set_var("REFRESH_TOKEN_PEPPER", "pepper");

        let cfg = IdentityConfig::from_env().unwrap();
        assert_eq!(cfg.jwt_private_key_pem, "dummy-pem");

        clear_identity_env();
    }
}
