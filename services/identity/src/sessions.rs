use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::{auth::AppState, middleware::AuthUser, models::SessionView};

pub async fn list_sessions(_st: State<AppState>, _auth: AuthUser) -> impl IntoResponse {
    Json(Vec::<SessionView>::new()).into_response()
}

pub async fn revoke_session(
    _st: State<AppState>,
    _auth: AuthUser,
    Path(_id): Path<Uuid>,
) -> impl IntoResponse {
    StatusCode::NO_CONTENT.into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;
    use redis::Client;
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::{auth::AppState, config::IdentityConfig, jwks::JwtKeys, models::Jwks};

    fn dummy_state() -> AppState {
        let cfg = IdentityConfig {
            service_name: "test".to_string(),
            http_addr: "127.0.0.1:0".parse().unwrap(),
            database_url: "postgres://localhost/test".to_string(),
            redis_url: "redis://localhost/0".to_string(),
            jwt_private_key_pem: "dummy".to_string(),
            jwt_issuer: "test-iss".to_string(),
            jwt_audience: "test-aud".to_string(),
            access_token_ttl_seconds: 3600,
            refresh_token_ttl_seconds: 86400,
            argon2_secret_salt: "salt".to_string(),
            refresh_token_pepper: "pepper".to_string(),
            otel_exporter_url: None,
            rust_log: None,
        };

        let db = PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let redis = Client::open("redis://localhost/0").unwrap();
        let jwt = JwtKeys {
            encoding: jsonwebtoken::EncodingKey::from_secret(b"test"),
            decoding: jsonwebtoken::DecodingKey::from_secret(b"test"),
            kid: "kid".to_string(),
            jwks: Jwks { keys: Vec::new() },
        };

        AppState {
            cfg,
            db,
            redis,
            jwt,
        }
    }

    fn dummy_auth() -> AuthUser {
        AuthUser {
            user_id: Uuid::nil(),
            session_id: Uuid::nil(),
        }
    }

    #[tokio::test]
    async fn list_sessions_returns_empty_list() {
        let st = dummy_state();
        let auth = dummy_auth();

        let response = list_sessions(State(st), auth).await.into_response();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn revoke_session_returns_no_content() {
        let st = dummy_state();
        let auth = dummy_auth();

        let response = revoke_session(State(st), auth, Path(Uuid::nil()))
            .await
            .into_response();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
}
