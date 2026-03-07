use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn cors_middleware(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    
    // Add CORS headers
    let headers = response.headers_mut();
    
    // Allow specific origins (you can configure this based on environment)
    let allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,https://vow.app".to_string());
    
    if let Ok(allowed_origins) = std::env::var("CORS_ALLOWED_ORIGINS") {
        for origin in allowed_origins.split(',') {
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_ORIGIN,
                origin.trim().parse().unwrap_or_else(|_| "http://localhost:3000".parse().unwrap()),
            );
        }
    } else {
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            "http://localhost:3000".parse().unwrap(),
        );
    }
    
    // Allow specific methods
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        "GET, POST, PUT, DELETE, OPTIONS, PATCH".parse().unwrap(),
    );
    
    // Allow specific headers
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        "Content-Type, Authorization, X-Requested-With".parse().unwrap(),
    );
    
    // Allow credentials
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
        "true".parse().unwrap(),
    );
    
    // Cache preflight requests
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        "86400".parse().unwrap(), // 24 hours
    );
    
    response
}

// Handle preflight OPTIONS requests
pub async fn options_handler() -> impl IntoResponse {
    axum::http::StatusCode::OK
}
