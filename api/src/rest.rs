//! REST handlers for Postman-friendly endpoints (get user by id, profile, matches, media).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use tracing::instrument;
use uuid::Uuid;

use crate::error::AppError;
use crate::state::AppState;

pub fn app_error_status(e: &AppError) -> StatusCode {
    match e {
        AppError::NotFound(_) => StatusCode::NOT_FOUND,
        AppError::Unauthorized => StatusCode::UNAUTHORIZED,
        AppError::Validation(_) => StatusCode::BAD_REQUEST,
        AppError::Conflict(_) => StatusCode::CONFLICT,
        AppError::QuotaExceeded(_) => StatusCode::TOO_MANY_REQUESTS,
        AppError::Blocked => StatusCode::FORBIDDEN,
        AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = app_error_status(&self);
        let body = serde_json::json!({
            "error": self.stable_code(),
            "message": self.to_string(),
            "detail": "REST API: see message for cause."
        });
        (status, Json(body)).into_response()
    }
}

#[derive(Debug, Deserialize)]
pub struct MatchesQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    pub cursor: Option<Uuid>,
}

fn default_limit() -> i64 {
    20
}

/// GET /users/:id
#[instrument(skip(state))]
pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    tracing::info!(user_id = %id, "GET /users/:id");
    let user = state
        .services
        .user
        .get_user(id)
        .await?
        .ok_or_else(|| {
            tracing::warn!(user_id = %id, "user not found in database");
            AppError::NotFound("user".into())
        })?;
    Ok(Json(serde_json::to_value(&user).unwrap()))
}

/// GET /users/:id/profile
pub async fn get_profile_by_user_id(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let profile = state
        .services
        .profile
        .get_profile(user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("profile".into()))?;
    Ok(Json(serde_json::to_value(&profile).unwrap()))
}

/// GET /matches/:id
pub async fn get_match_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let match_ = state
        .services
        .match_
        .get_match(id)
        .await?
        .ok_or_else(|| AppError::NotFound("match".into()))?;
    Ok(Json(serde_json::to_value(&match_).unwrap()))
}

/// GET /users/:id/matches?limit=20&cursor=<uuid>
pub async fn get_matches_for_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Query(q): Query<MatchesQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let limit = q.limit.clamp(1, 100);
    let matches = state
        .services
        .match_
        .get_matches_for_user(user_id, limit, q.cursor)
        .await?;
    Ok(Json(serde_json::to_value(&matches).unwrap()))
}

/// GET /media/:id
pub async fn get_media_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let media = state
        .services
        .media
        .get_media(id)
        .await?
        .ok_or_else(|| AppError::NotFound("media".into()))?;
    Ok(Json(serde_json::to_value(&media).unwrap()))
}

/// GET /users/:id/media
pub async fn get_media_for_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let media = state.services.media.get_media_for_user(user_id).await?;
    Ok(Json(serde_json::to_value(&media).unwrap()))
}
