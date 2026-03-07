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
