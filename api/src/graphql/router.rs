//! Axum router: GraphQL, REST, health, CORS. Frontend calls /graphql; REST for Postman (get user by id, etc.).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::get;
use axum::Router;

use crate::rest;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use tower_http::cors::{Any, CorsLayer};

use crate::auth::{self, JwtValidator};
use crate::graphql::context::{GraphQLContext, Services};
use crate::graphql::schema::ApiSchema;
use crate::services::{
    ActionService, MatchService, MediaService, MessageService, ProfileService, SubscriptionService,
    SupportService, UserService,
};
use crate::state::AppState;
use sqlx::PgPool;

/// Build the app with CORS, health, and GraphQL. Use this from main.
pub fn build_app(
    schema: ApiSchema,
    services: Services,
    pool: PgPool,
    jwt: Option<JwtValidator>,
) -> Router {
    let state = AppState {
        pool: pool.clone(),
        schema: schema.clone(),
        services: services.clone(),
        jwt,
    };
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
    Router::new()
        .route("/", get(api_info))
        .route("/health", get(health_check))
        .route("/graphql", get(playground).post(graphql_handler))
        .merge(rest_routes)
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

async fn playground() -> impl axum::response::IntoResponse {
    axum::response::Html(include_str!("apollo-sandbox.html"))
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
    state
        .schema
        .execute(req.into_inner().data(ctx))
        .await
        .into()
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
        let state = AppState {
            pool,
            schema,
            services,
            jwt: None,
        };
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
