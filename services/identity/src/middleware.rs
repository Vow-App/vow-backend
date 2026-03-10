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
