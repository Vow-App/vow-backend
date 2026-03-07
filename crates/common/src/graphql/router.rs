use axum::{
    routing::{get, post},
    response::Html,
    Router,
    http::StatusCode,
    extract::State,
};
use async_graphql_axum::{GraphQLSubscription, GraphQLRequest};
use async_graphql::{Schema, MergedObject, Default};
use std::sync::Arc;

use crate::graphql::schema::{create_schema, AppSchema};
use crate::graphql::context::{GraphQLContext, extract_context};
use crate::errors::AppError;

// GraphQL Router
pub fn create_graphql_router(pool: sqlx::PgPool) -> Router {
    // Create GraphQL schema
    let schema = create_schema_with_context(GraphQLContext::new(pool))
        .expect("Failed to create GraphQL schema");

    // Create router with GraphQL endpoints
    Router::new()
        .route("/graphql", post(graphql_handler))
        .route("/graphql", get(graphql_playground))
        .with_state(schema)
        .layer(
            axum::middleware::from_fn(move |req, next| {
                let pool = pool.clone();
                async move {
                    // Extract context from request
                    let headers = req.headers().clone();
                    let ctx = extract_context(pool, headers).await
                        .unwrap_or_else(|_| GraphQLContext::new(pool));
                    
                    // Add context to request extensions
                    let mut req = req;
                    req.extensions_mut().insert(ctx);
                    
                    next.run(req).await
                }
            })
        )
}

// GraphQL handler for POST requests
async fn graphql_handler(
    State(schema): State<Arc<AppSchema>>,
    req: GraphQLRequest,
) -> Result<async_graphql::Response, StatusCode> {
    // Execute GraphQL query
    let response = schema.execute(req).await;
    
    // Convert AppError to GraphQL errors
    let mut graphql_response = response;
    if let Some(errors) = &graphql_response.errors {
        for error in errors {
            tracing::error!("GraphQL error: {}", error);
        }
    }
    
    Ok(graphql_response)
}

// GraphQL Playground for GET requests
async fn graphql_playground() -> Html<&'static str> {
    Html(include_str!("playground.html"))
}

// Subscription handler for WebSocket connections
async fn graphql_subscription_handler(
    State(schema): State<Arc<AppSchema>>,
    req: GraphQLSubscription,
) -> Result<async_graphql::Response, StatusCode> {
    // Handle WebSocket subscription
    let response = schema.execute(req).await;
    Ok(response)
}

// Health check endpoint for GraphQL
async fn graphql_health() -> &'static str {
    "GraphQL API is healthy"
}

// Complete GraphQL router with all endpoints
pub fn create_complete_graphql_router(pool: sqlx::PgPool) -> Router {
    let schema = create_schema_with_context(GraphQLContext::new(pool))
        .expect("Failed to create GraphQL schema");

    Router::new()
        // Main GraphQL endpoint
        .route("/graphql", post(graphql_handler))
        .route("/graphql", get(graphql_playground))
        
        // WebSocket subscription endpoint
        .route("/graphql/ws", get(graphql_subscription_handler))
        
        // Health check
        .route("/health", get(graphql_health))
        
        // Schema introspection
        .route("/schema", get(schema_introspection))
        
        .with_state(schema)
        .layer(
            axum::middleware::from_fn(move |req, next| {
                let pool = pool.clone();
                async move {
                    // Extract context from request
                    let headers = req.headers().clone();
                    let ctx = extract_context(pool, headers).await
                        .unwrap_or_else(|_| GraphQLContext::new(pool));
                    
                    // Add context to request extensions
                    let mut req = req;
                    req.extensions_mut().insert(ctx);
                    
                    next.run(req).await
                }
            })
        )
        .layer(
            axum::middleware::from_fn(|req, next| async {
                // CORS middleware for GraphQL
                let headers = req.headers();
                let origin = headers.get("origin");
                
                let response = next.run(req).await;
                
                // Add CORS headers
                if let Some(origin) = origin {
                    response.headers_mut().insert(
                        axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN,
                        origin.clone(),
                    );
                }
                
                response.headers_mut().insert(
                    axum::http::header::ACCESS_CONTROL_ALLOW_METHODS,
                    "GET, POST, OPTIONS".parse().unwrap(),
                );
                
                response.headers_mut().insert(
                    axum::http::header::ACCESS_CONTROL_ALLOW_HEADERS,
                    "Content-Type, Authorization".parse().unwrap(),
                );
                
                response.headers_mut().insert(
                    axum::http::header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                    "true".parse().unwrap(),
                );
                
                Ok(response)
            })
        )
}

// Schema introspection endpoint
async fn schema_introspection(
    State(schema): State<Arc<AppSchema>>,
) -> Result<String, StatusCode> {
    match schema.sdl() {
        Ok(sdl) => Ok(sdl),
        Err(e) => {
            tracing::error!("Failed to generate SDL: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
