use axum::{routing::get, Router};
use common::{config::ServiceConfig, http::base_router, metrics::Metrics, observability};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = ServiceConfig::from_env()?;
    observability::init_tracing(
        &cfg.service_name,
        cfg.otel_exporter_url.as_deref(),
        cfg.rust_log.as_deref(),
    )?;

    let metrics = Metrics::new(&cfg.service_name);

    let app = base_router(metrics).nest(
        "/api/v1",
        Router::new().route("/", get(|| async { "messaging-gateway" })),
    );

    info!(service = %cfg.service_name, addr = %cfg.http_addr, "starting");
    let listener = tokio::net::TcpListener::bind(cfg.http_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
