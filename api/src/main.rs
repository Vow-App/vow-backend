//! VOW GraphQL API. Requires DATABASE_URL (Postgres with schema vow), REDIS_URL optional.

use api::graphql::{router, schema};
use axum::Router;
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://postgres:postgres@localhost:5432/vow".to_string()
    });
    let pool = common::db::pg_pool(&database_url, 10).await?;
    let services = router::make_services(pool);
    let schema = schema::build_schema();
    let app = Router::new()
        .merge(router::graphql_route(schema, services));
    let addr: SocketAddr = std::env::var("HTTP_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:3000".to_string())
        .parse()?;
    info!(%addr, "GraphQL at GET/POST /graphql");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
