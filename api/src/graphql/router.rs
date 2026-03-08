//! Axum router for GET /graphql (playground) and POST /graphql.

use axum::routing::get;
use axum::Router;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};

use crate::graphql::schema::ApiSchema;
use crate::graphql::context::{GraphQLContext, Services};
use crate::services::{UserService, ProfileService, MatchService, MessageService, MediaService, ActionService, SubscriptionService};
use sqlx::PgPool;

pub fn graphql_route(schema: ApiSchema, services: Services) -> Router {
    Router::new()
        .route("/graphql", get(playground).post(graphql_handler))
        .with_state((schema, services))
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
    axum::extract::State((schema, services)): axum::extract::State<(ApiSchema, Services)>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    let request_id = uuid::Uuid::new_v4().to_string();
    let trace_id = request_id.clone();
    let ctx = GraphQLContext {
        request_id: request_id.clone(),
        trace_id,
        current_user_id: None, // TODO: validate JWT and set
        services: services.clone(),
    };
    schema.execute(req.into_inner().data(ctx)).await.into()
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
    }
}
