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

#[derive(Debug, Deserialize)]
pub struct MessagesQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    pub cursor: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct TopPicksQuery {
    #[serde(default = "default_top_picks_limit")]
    pub limit: i64,
}

pub(crate) fn default_limit() -> i64 {
    20
}

pub(crate) fn default_top_picks_limit() -> i64 {
    10
}

/// GET /users/{id}
#[instrument(skip(state))]
pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    tracing::info!(user_id = %id, "GET /users/{id}");
    let user = state.services.user.get_user(id).await?.ok_or_else(|| {
        tracing::warn!(user_id = %id, "user not found in database");
        AppError::NotFound("user".into())
    })?;
    Ok(Json(serde_json::to_value(&user).unwrap()))
}

/// GET /users/{id}/profile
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

/// GET /matches/{id}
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

/// GET /users/{id}/matches?limit=20&cursor=<uuid>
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

/// GET /media/{id}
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

/// GET /users/{id}/media
pub async fn get_media_for_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let media = state.services.media.get_media_for_user(user_id).await?;
    Ok(Json(serde_json::to_value(&media).unwrap()))
}

/// GET /messages/{id}
#[instrument(skip(state))]
pub async fn get_message_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let message = state
        .services
        .message
        .get_message(id)
        .await?
        .ok_or_else(|| AppError::NotFound("message".into()))?;
    Ok(Json(serde_json::to_value(&message).unwrap()))
}

/// GET /matches/{id}/messages?limit=20&cursor=<uuid>
#[instrument(skip(state))]
pub async fn get_messages_for_match(
    State(state): State<AppState>,
    Path(match_id): Path<Uuid>,
    Query(q): Query<MessagesQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let limit = q.limit.clamp(1, 100);
    let messages = state
        .services
        .message
        .get_messages_for_match(match_id, limit, q.cursor)
        .await?;
    Ok(Json(serde_json::to_value(&messages).unwrap()))
}

/// GET /subscriptions/{id}
#[instrument(skip(state))]
pub async fn get_subscription_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let subscription = state
        .services
        .subscription
        .get_subscription(id)
        .await?
        .ok_or_else(|| AppError::NotFound("subscription".into()))?;
    Ok(Json(serde_json::to_value(&subscription).unwrap()))
}

/// GET /users/{id}/subscription — active subscription for user
#[instrument(skip(state))]
pub async fn get_active_subscription_for_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let subscription = state
        .services
        .subscription
        .get_active_for_user(user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("subscription".into()))?;
    Ok(Json(serde_json::to_value(&subscription).unwrap()))
}

/// GET /actions/{id}
#[instrument(skip(state))]
pub async fn get_action_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let action = state
        .services
        .action
        .get_action(id)
        .await?
        .ok_or_else(|| AppError::NotFound("action".into()))?;
    Ok(Json(serde_json::to_value(&action).unwrap()))
}

/// GET /users/{id}/top-picks?limit=10
#[instrument(skip(state))]
pub async fn get_top_picks_for_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Query(q): Query<TopPicksQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let limit = q.limit.clamp(1, 50);
    let top_picks = state
        .services
        .support
        .get_top_picks_for_user(user_id, limit)
        .await?;
    Ok(Json(serde_json::to_value(&top_picks).unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use axum::{routing::get, Router};
    use tower::util::ServiceExt;
    use uuid::Uuid;

    use crate::graphql::{router, schema};
    use crate::test_helpers;

    #[test]
    fn app_error_status_all_variants() {
        assert_eq!(
            app_error_status(&AppError::NotFound("x".into())),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            app_error_status(&AppError::Unauthorized),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app_error_status(&AppError::Validation("x".into())),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            app_error_status(&AppError::Conflict("x".into())),
            StatusCode::CONFLICT
        );
        assert_eq!(
            app_error_status(&AppError::QuotaExceeded("x".into())),
            StatusCode::TOO_MANY_REQUESTS
        );
        assert_eq!(app_error_status(&AppError::Blocked), StatusCode::FORBIDDEN);
        assert_eq!(
            app_error_status(&AppError::Internal(anyhow::anyhow!("e"))),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn app_error_into_response_rest() {
        let e = AppError::NotFound("user".into());
        let res = e.into_response();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn default_limit_value() {
        assert_eq!(default_limit(), 20);
    }

    #[test]
    fn default_top_picks_limit_value() {
        assert_eq!(default_top_picks_limit(), 10);
    }

    async fn test_state() -> Option<AppState> {
        let pool = test_helpers::test_pool().await?;
        let services = router::make_services(pool.clone());
        let schema = schema::build_schema(services.clone());
        Some(AppState {
            pool,
            schema,
            services,
            jwt: None,
        })
    }

    #[tokio::test]
    async fn get_user_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/users/{id}", get(get_user_by_id))
            .with_state(state);

        let req = axum::http::Request::builder()
            .uri(format!("/users/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_matches_for_user_empty_ok() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/users/{id}/matches", get(get_matches_for_user))
            .with_state(state);

        let req = axum::http::Request::builder()
            .uri(format!("/users/{}/matches", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn get_messages_for_match_empty_ok() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/matches/{id}/messages", get(get_messages_for_match))
            .with_state(state);

        let req = axum::http::Request::builder()
            .uri(format!("/matches/{}/messages", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn get_media_for_user_empty_ok() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/users/{id}/media", get(get_media_for_user))
            .with_state(state);

        let req = axum::http::Request::builder()
            .uri(format!("/users/{}/media", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn get_top_picks_for_user_empty_ok() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/users/{id}/top-picks", get(get_top_picks_for_user))
            .with_state(state);

        let req = axum::http::Request::builder()
            .uri(format!("/users/{}/top-picks", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn get_profile_by_user_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/users/{id}/profile", get(get_profile_by_user_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/users/{}/profile", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_match_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/matches/{id}", get(get_match_by_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/matches/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_media_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/media/{id}", get(get_media_by_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/media/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_message_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/messages/{id}", get(get_message_by_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/messages/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_subscription_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/subscriptions/{id}", get(get_subscription_by_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/subscriptions/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_active_subscription_for_user_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route(
                "/users/{id}/subscription",
                get(get_active_subscription_for_user),
            )
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/users/{}/subscription", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_action_by_id_not_found_returns_404() {
        let Some(state) = test_state().await else {
            return;
        };
        let app = Router::new()
            .route("/actions/{id}", get(get_action_by_id))
            .with_state(state);
        let req = axum::http::Request::builder()
            .uri(format!("/actions/{}", Uuid::nil()))
            .body(axum::body::Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}
