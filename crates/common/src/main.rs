use axum::Router;
use sqlx::PgPool;
use std::net::SocketAddr;

use vow_common::routing::create_router;
use vow_common::middleware::AuthService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .init();

    // Load configuration
    let config = vow_common::config::ServiceConfig::from_env()?;
    
    // Initialize database
    let pool = PgPool::connect(&config.database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./db/migrations").run(&pool).await?;
    
    // Initialize auth service
    let auth_service = AuthService::new(
        std::env::var("JWT_SECRET")
            .expect("JWT_SECRET must be set")
    );

    // Create router
    let app = create_router(pool)
        .layer(axum::middleware::from_fn(move |req, next| {
            let auth_service = auth_service.clone();
            async move { vow_common::middleware::auth_middleware(axum::extract::State(auth_service), req, next).await }
        }));

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0]), config.http_port);
    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
