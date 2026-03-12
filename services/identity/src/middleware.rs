use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tracing::warn;
use uuid::Uuid;

use crate::auth::AppState;

#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    sid: String,
    #[allow(dead_code)]
    exp: i64,
    #[allow(dead_code)]
    iss: String,
    #[allow(dead_code)]
    aud: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let cfg = &state.cfg;
        let decoding_key: &DecodingKey = &state.jwt.decoding;

        let auth = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token = auth
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[cfg.jwt_issuer.as_str()]);
        validation.set_audience(&[cfg.jwt_audience.as_str()]);

        let data =
            jsonwebtoken::decode::<Claims>(token, decoding_key, &validation).map_err(|e| {
                warn!(error = %e, "JWT validation failed");
                StatusCode::UNAUTHORIZED
            })?;

        let user_id = Uuid::parse_str(&data.claims.sub).map_err(|_| StatusCode::UNAUTHORIZED)?;
        let session_id = Uuid::parse_str(&data.claims.sid).map_err(|_| StatusCode::UNAUTHORIZED)?;

        Ok(AuthUser {
            user_id,
            session_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderMap;
    use jsonwebtoken::{encode, Algorithm, DecodingKey, EncodingKey, Header};
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::{config::IdentityConfig, jwks::JwtKeys, models::Jwks};
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::RsaPrivateKey;

    fn dummy_state() -> AppState {
        let mut rng = rand::rngs::OsRng;
        let priv_key = RsaPrivateKey::new(&mut rng, 2048).expect("key gen");
        let pem = priv_key
            .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
            .expect("pem")
            .to_string();

        let cfg = IdentityConfig {
            service_name: "test".to_string(),
            http_addr: "127.0.0.1:0".parse().unwrap(),
            database_url: "postgres://localhost/test".to_string(),
            redis_url: "redis://localhost/0".to_string(),
            jwt_private_key_pem: pem.clone(),
            jwt_issuer: "iss".to_string(),
            jwt_audience: "aud".to_string(),
            access_token_ttl_seconds: 60,
            refresh_token_ttl_seconds: 120,
            argon2_secret_salt: "salt".to_string(),
            refresh_token_pepper: "pepper".to_string(),
            otel_exporter_url: None,
            rust_log: None,
        };

        let db = PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let redis = redis::Client::open("redis://localhost/0").unwrap();
        let encoding = EncodingKey::from_rsa_pem(pem.as_bytes()).expect("encoding key");
        let decoding = DecodingKey::from_rsa_pem(pem.as_bytes()).expect("decoding key");

        let jwt = JwtKeys {
            encoding,
            decoding,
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

    #[derive(serde::Serialize)]
    struct TestClaims {
        sub: String,
        sid: String,
        exp: i64,
        iss: String,
        aud: String,
    }

    #[tokio::test]
    async fn auth_user_missing_header_is_unauthorized() {
        let mut parts = axum::http::Request::builder()
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap()
            .into_parts()
            .0;

        let state = dummy_state();
        let res = AuthUser::from_request_parts(&mut parts, &state).await;
        assert_eq!(res.unwrap_err(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn auth_user_invalid_prefix_is_unauthorized() {
        let mut parts = axum::http::Request::builder()
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap()
            .into_parts()
            .0;

        parts.headers.insert(
            axum::http::header::AUTHORIZATION,
            "Token abc".parse().unwrap(),
        );

        let state = dummy_state();
        let res = AuthUser::from_request_parts(&mut parts, &state).await;
        assert_eq!(res.unwrap_err(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn auth_user_invalid_token_is_unauthorized() {
        let mut parts = axum::http::Request::builder()
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap()
            .into_parts()
            .0;

        parts.headers.insert(
            axum::http::header::AUTHORIZATION,
            "Bearer not-a-jwt".parse().unwrap(),
        );

        let state = dummy_state();
        let res = AuthUser::from_request_parts(&mut parts, &state).await;
        assert_eq!(res.unwrap_err(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn auth_user_well_formed_but_invalid_signature_is_unauthorized() {
        let mut parts = axum::http::Request::builder()
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap()
            .into_parts()
            .0;

        let state = dummy_state();
        let user_id = Uuid::new_v4();
        let session_id = Uuid::new_v4();

        let claims = TestClaims {
            sub: user_id.to_string(),
            sid: session_id.to_string(),
            exp: i64::MAX, // far in the future
            iss: state.cfg.jwt_issuer.clone(),
            aud: state.cfg.jwt_audience.clone(),
        };

        let token = encode(&Header::new(Algorithm::RS256), &claims, &state.jwt.encoding).unwrap();

        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::AUTHORIZATION,
            format!("Bearer {}", token).parse().unwrap(),
        );
        parts.headers = headers;

        let res = AuthUser::from_request_parts(&mut parts, &state).await;
        assert_eq!(res.unwrap_err(), StatusCode::UNAUTHORIZED);
    }
}
