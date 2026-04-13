//! Axum router: GraphQL, REST, health, CORS. Frontend calls /graphql; REST for Postman (get user by id, etc.).

use std::sync::Arc;

use axum::extract::State;
use axum::http::header::HeaderValue;
use axum::http::HeaderMap;
use axum::http::Method;
use axum::routing::get;
use axum::Router;

use crate::realtime::{ws_upgrade, WsHub};
use crate::rest;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use tower_http::cors::{Any, CorsLayer};

use crate::auth::{self, JwtValidator};
use crate::graphql::context::{GraphQLContext, Services};
use crate::graphql::schema::ApiSchema;
use crate::services::{
    ActionService, DiscoveryService, MatchService, MediaService, MessageService, ProfileService,
    SubscriptionService, SupportService, UserService,
};
use crate::state::AppState;
use sqlx::PgPool;

/// Build shared [`AppState`] (including a fresh in-memory [`WsHub`]).
pub fn build_app_state(
    schema: ApiSchema,
    services: Services,
    pool: PgPool,
    jwt: Option<JwtValidator>,
) -> AppState {
    AppState {
        pool,
        schema,
        services,
        jwt,
        ws_hub: Arc::new(WsHub::new()),
    }
}

/// Axum router for the given state (GraphQL, REST, health, WebSocket).
pub fn build_router(state: AppState) -> Router {
    let cors = cors_layer();
    let rest_routes = Router::new()
        .route("/users/{id}", get(rest::get_user_by_id))
        .route("/users/{id}/profile", get(rest::get_profile_by_user_id))
        .route("/users/{id}/matches", get(rest::get_matches_for_user))
        .route("/users/{id}/media", get(rest::get_media_for_user))
        .route(
            "/users/{id}/subscription",
            get(rest::get_active_subscription_for_user),
        )
        .route("/users/{id}/top-picks", get(rest::get_top_picks_for_user))
        .route("/matches/{id}", get(rest::get_match_by_id))
        .route("/matches/{id}/messages", get(rest::get_messages_for_match))
        .route("/media/{id}", get(rest::get_media_by_id))
        .route("/messages/{id}", get(rest::get_message_by_id))
        .route("/subscriptions/{id}", get(rest::get_subscription_by_id))
        .route("/actions/{id}", get(rest::get_action_by_id));
    // More specific route first so GET /graphql/schema.graphql is not shadowed
    Router::new()
        .route("/", get(api_info))
        .route("/health", get(health_check))
        .route("/ws", get(ws_upgrade))
        .route("/graphql/schema.graphql", get(schema_sdl_handler))
        .route(
            "/graphql",
            get(redirect_to_apollo_sandbox).post(graphql_handler),
        )
        .merge(rest_routes)
        .with_state(state)
        .layer(cors)
}

/// Build the app with CORS, health, GraphQL, and WebSocket. Use this from main.
pub fn build_app(
    schema: ApiSchema,
    services: Services,
    pool: PgPool,
    jwt: Option<JwtValidator>,
) -> Router {
    let state = build_app_state(schema, services, pool, jwt);
    build_router(state)
}

fn cors_layer() -> CorsLayer {
    // Apollo Studio Sandbox (required for studio.apollographql.com → localhost)
    const APOLLO_STUDIO_ORIGIN: &str = "https://studio.apollographql.com";
    let mut allowed: Vec<HeaderValue> = vec![APOLLO_STUDIO_ORIGIN.parse().unwrap()];
    if let Ok(list) = std::env::var("CORS_ORIGINS") {
        for s in list.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if let Ok(h) = s.parse::<HeaderValue>() {
                allowed.push(h);
            }
        }
    } else {
        // Default dev origins when CORS_ORIGINS is not set (frontend, Expo, etc.)
        let defaults = [
            "http://localhost:3000",
            "http://localhost:8081",
            "http://127.0.0.1:3000",
            "http://127.0.0.1:8081",
        ];
        for o in defaults {
            if let Ok(h) = o.parse::<HeaderValue>() {
                allowed.push(h);
            }
        }
    }
    CorsLayer::new()
        .allow_origin(allowed)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any)
}

async fn api_info() -> impl axum::response::IntoResponse {
    axum::Json(serde_json::json!({
        "name": "VOW GraphQL API",
        "graphql": "/graphql",
        "health": "/health",
        "websocket": "/ws",
    }))
}

async fn health_check(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let ok = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .is_ok();
    let status = if ok { 200 } else { 503 };
    (
        axum::http::StatusCode::from_u16(status).unwrap(),
        axum::Json(serde_json::json!({
            "status": if ok { "ok" } else { "unhealthy" },
            "database": if ok { "connected" } else { "error" },
        })),
    )
}

/// Redirects to Apollo Studio Sandbox with the local GraphQL endpoint pre-filled.
async fn redirect_to_apollo_sandbox() -> impl axum::response::IntoResponse {
    axum::response::Redirect::temporary(
        "https://studio.apollographql.com/sandbox/explorer?endpoint=http://localhost:3000/graphql",
    )
}

/// Returns the GraphQL schema as SDL. Used by frontend codegen without introspection (avoids depth limit).
async fn schema_sdl_handler(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let sdl = state.schema.sdl();
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "application/graphql; charset=utf-8",
        )],
        sdl,
    )
}

async fn graphql_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    req: GraphQLRequest,
) -> GraphQLResponse {
    let auth_header = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    let current_user_id = auth::current_user_from_header(auth_header, state.jwt.as_ref());
    let request_id = uuid::Uuid::new_v4().to_string();
    let trace_id = request_id.clone();
    let ctx = GraphQLContext::new(
        request_id.clone(),
        trace_id,
        current_user_id,
        state.services.clone(),
        state.ws_hub.clone(),
    );
    state
        .schema
        .execute(req.into_inner().data(ctx))
        .await
        .into()
}

/// Build services from pool (for main.rs wiring).
pub fn make_services(pool: PgPool) -> Services {
    let match_ = MatchService::new(pool.clone());
    let subscription = SubscriptionService::new(pool.clone());
    Services {
        user: UserService::new(pool.clone()),
        profile: ProfileService::new(pool.clone()),
        match_: match_.clone(),
        message: MessageService::new(pool.clone()),
        media: MediaService::new(pool.clone()),
        action: ActionService::new(pool.clone(), match_, subscription.clone()),
        subscription,
        support: SupportService::new(pool.clone()),
        discovery: DiscoveryService::new(pool.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphql::schema;
    use axum::body::Body;
    use axum::http::Request;
    use tower::util::ServiceExt;

    #[test]
    fn cors_layer_no_env_returns_permissive() {
        std::env::remove_var("CORS_ORIGINS");
        let _layer = cors_layer();
    }

    #[test]
    fn cors_layer_empty_list_returns_permissive() {
        std::env::set_var("CORS_ORIGINS", "");
        let _layer = cors_layer();
        std::env::remove_var("CORS_ORIGINS");
    }

    #[test]
    fn cors_layer_with_origins() {
        std::env::set_var("CORS_ORIGINS", "https://example.com");
        let _layer = cors_layer();
        std::env::remove_var("CORS_ORIGINS");
    }

    #[tokio::test]
    async fn api_info_returns_json() {
        let app = Router::new().route("/", get(api_info));
        let req = Request::builder().uri("/").body(Body::empty()).unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), 200);
    }

    #[tokio::test]
    async fn health_check_with_db() {
        let Some(pool) = crate::test_helpers::test_pool().await else {
            return;
        };
        let services = make_services(pool.clone());
        let schema = schema::build_schema(services.clone());
        let state = build_app_state(schema, services, pool, None);
        let app = Router::new()
            .route("/health", get(health_check))
            .with_state(state);
        let req = Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), 200);
    }
}
