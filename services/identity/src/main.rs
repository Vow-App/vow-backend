mod auth;
mod config;
mod jwks;
mod middleware;
mod models;
mod openapi;
mod rate_limit;
mod security;
mod sessions;

use axum::{
    extract::State,
    routing::{delete, get, post},
    Router,
};
use common::{http::base_router, metrics::Metrics, observability};
use tracing::info;

use crate::{auth::AppState, config::IdentityConfig, jwks::load_jwt_keys};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env from repo root when running with `cargo run -p identity`
    dotenvy::dotenv().ok();
    let cfg = IdentityConfig::from_env()?;
    observability::init_tracing(
        &cfg.service_name,
        cfg.otel_exporter_url.as_deref(),
        cfg.rust_log.as_deref(),
    )?;

    let jwt = load_jwt_keys(&cfg)?;
    let db = common::db::pg_pool(&cfg.database_url, 10).await?;
    let redis = redis::Client::open(cfg.redis_url.clone())?;

    let state = AppState {
        cfg: cfg.clone(),
        db,
        redis,
        jwt,
    };

    let metrics = Metrics::new(&cfg.service_name);

    let auth_routes = Router::new()
        .route("/auth/signup", post(auth::signup))
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route(
            "/auth/logout",
            post(
                |State(st): State<AppState>, user: middleware::AuthUser| async move {
                    auth::logout(State(st), user.user_id, user.session_id).await
                },
            ),
        )
        .route("/auth/sessions", get(sessions::list_sessions))
        .route("/auth/sessions/{id}", delete(sessions::revoke_session))
        .with_state(state.clone());

    // clone JWKS separately to avoid moving `state` into the handler
    let jwks_clone = state.jwt.jwks.clone();

    let app = base_router::<AppState>(metrics)
        .merge(auth_routes)
        .route(
            "/.well-known/jwks.json",
            get(move || {
                let jwks = jwks_clone.clone();
                async move { axum::Json(jwks) }
            }),
        )
        .with_state(state);

    info!(service = %cfg.service_name, addr = %cfg.http_addr, "starting");
    let listener = tokio::net::TcpListener::bind(cfg.http_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
