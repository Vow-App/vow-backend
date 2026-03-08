//! Axum router: GraphQL, health, CORS. Frontend calls /graphql; backend uses Services → DB (Supabase).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::get;
use axum::Router;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use tower_http::cors::{Any, CorsLayer};

use crate::auth::{self, JwtValidator};
use crate::graphql::schema::ApiSchema;
use crate::graphql::context::{GraphQLContext, Services};
use crate::services::{UserService, ProfileService, MatchService, MessageService, MediaService, ActionService, SubscriptionService, SupportService};
use sqlx::PgPool;

/// Shared app state (one state type for all routes).
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub schema: ApiSchema,
    pub services: Services,
    pub jwt: Option<JwtValidator>,
}

/// Build the app with CORS, health, and GraphQL. Use this from main.
pub fn build_app(schema: ApiSchema, services: Services, pool: PgPool, jwt: Option<JwtValidator>) -> Router {
    let state = AppState {
        pool: pool.clone(),
        schema: schema.clone(),
        services: services.clone(),
        jwt,
    };
    let cors = cors_layer();
    Router::new()
        .route("/", get(api_info))
        .route("/health", get(health_check))
        .route("/graphql", get(playground).post(graphql_handler))
        .with_state(state)
        .layer(cors)
}

fn cors_layer() -> CorsLayer {
    let origins = std::env::var("CORS_ORIGINS").ok();
    if let Some(ref list) = origins {
        let allowed: Vec<axum::http::HeaderValue> = list
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if allowed.is_empty() {
            CorsLayer::permissive()
        } else {
            CorsLayer::new()
                .allow_origin(allowed)
                .allow_methods(Any)
                .allow_headers(Any)
        }
    } else {
        CorsLayer::permissive()
    }
}

async fn api_info() -> impl axum::response::IntoResponse {
    axum::Json(serde_json::json!({
        "name": "VOW GraphQL API",
        "graphql": "/graphql",
        "health": "/health",
    }))
}

async fn health_check(
    State(state): State<AppState>,
) -> impl axum::response::IntoResponse {
    let ok = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .is_ok();
    let status = if ok { 200 } else { 503 };
    (axum::http::StatusCode::from_u16(status).unwrap(), axum::Json(serde_json::json!({
        "status": if ok { "ok" } else { "unhealthy" },
        "database": if ok { "connected" } else { "error" },
    })))
}

async fn playground() -> impl axum::response::IntoResponse {
    axum::response::Html(
        r#"<!DOCTYPE html><html><head><title>GraphQL Playground</title></head><body>
        <p>POST your GraphQL request to <code>/graphql</code></p>
        <p>Example: <pre>{"query":"{ __typename }"}</pre></p>
        </body></html>"#.to_string(),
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
    let ctx = GraphQLContext {
        request_id: request_id.clone(),
        trace_id,
        current_user_id,
        services: state.services.clone(),
    };
    state.schema.execute(req.into_inner().data(ctx)).await.into()
}

/// Build services from pool (for main.rs wiring).
pub fn make_services(pool: PgPool) -> Services {
    Services {
        user: UserService::new(pool.clone()),
        profile: ProfileService::new(pool.clone()),
        match_: MatchService::new(pool.clone()),
        message: MessageService::new(pool.clone()),
        media: MediaService::new(pool.clone()),
        action: ActionService::new(pool.clone()),
        subscription: SubscriptionService::new(pool.clone()),
        support: SupportService::new(pool.clone()),
    }
}
