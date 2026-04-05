//! VOW GraphQL API — frontend ↔ backend ↔ Supabase (Postgres).
//!
//! Au démarrage, charge le fichier `.env` à la racine du repo (dotenvy).
//! Variables utilisées : DATABASE_URL (requis), HTTP_ADDR, CORS_ORIGINS, JWT_JWKS_URL, etc.

use api::auth::JwtValidator;
use api::graphql::{router, schema};
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Charge le .env à la racine du repo et écrase les variables shell
    // pour éviter les faux positifs quand un ancien DATABASE_URL reste exporté.
    dotenvy::dotenv_override().ok();
    tracing_subscriber::fmt::init();
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/vow".to_string());
    let pool = common::db::pg_pool(&database_url, 10).await?;
    let services = router::make_services(pool.clone());
    let schema = schema::build_schema(services.clone());
    let jwt = JwtValidator::from_env().await;
    if jwt.is_none() {
        info!("JWT_JWKS_URL not set or unreachable; requests will be unauthenticated");
    }
    let app = router::build_app(schema, services, pool, jwt);
    let addr: SocketAddr = std::env::var("HTTP_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:3000".to_string())
        .parse()?;
    info!(%addr, "GraphQL at GET/POST /graphql, health at GET /health");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
