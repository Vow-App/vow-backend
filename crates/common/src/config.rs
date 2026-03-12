use std::net::SocketAddr;

use validator::Validate;

#[derive(Debug, Clone, Validate)]
pub struct ServiceConfig {
    #[validate(length(min = 1))]
    pub service_name: String,

    pub http_addr: SocketAddr,

    #[validate(length(min = 1))]
    pub database_url: String,

    #[validate(length(min = 1))]
    pub redis_url: String,

    pub otel_exporter_url: Option<String>,

    pub rust_log: Option<String>,
}

impl ServiceConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "service".to_string());
        let http_addr: SocketAddr = std::env::var("HTTP_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
            .parse()?;

        let database_url = std::env::var("DATABASE_URL").unwrap_or_default();
        let redis_url =
            std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());

        let otel_exporter_url = std::env::var("OTEL_EXPORTER_URL")
            .ok()
            .filter(|s| !s.is_empty());
        let rust_log = std::env::var("RUST_LOG").ok().filter(|s| !s.is_empty());

        let cfg = Self {
            service_name,
            http_addr,
            database_url,
            redis_url,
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

    #[test]
    fn service_config_validate_rejects_empty_database_url() {
        let cfg = ServiceConfig {
            service_name: "svc".to_string(),
            http_addr: "127.0.0.1:8080".parse().unwrap(),
            database_url: String::new(),
            redis_url: "redis://localhost:6379".to_string(),
            otel_exporter_url: None,
            rust_log: None,
        };
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn service_config_validate_ok() {
        let cfg = ServiceConfig {
            service_name: "svc".to_string(),
            http_addr: "127.0.0.1:8080".parse().unwrap(),
            database_url: "postgres://localhost/db".to_string(),
            redis_url: "redis://localhost:6379".to_string(),
            otel_exporter_url: None,
            rust_log: None,
        };
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn service_config_from_env_defaults() {
        std::env::remove_var("SERVICE_NAME");
        std::env::remove_var("HTTP_ADDR");
        std::env::set_var("DATABASE_URL", "postgres:///vow");
        std::env::remove_var("REDIS_URL");
        let res = ServiceConfig::from_env();
        std::env::remove_var("DATABASE_URL");
        assert!(res.is_ok());
        let cfg = res.unwrap();
        assert_eq!(cfg.service_name, "service");
        assert_eq!(cfg.database_url, "postgres:///vow");
    }
}
