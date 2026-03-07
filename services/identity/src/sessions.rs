use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::{auth::AppState, middleware::AuthUser, models::SessionView};

pub async fn list_sessions(_st: State<AppState>, _auth: AuthUser) -> impl IntoResponse {
    // stubbed implementation
    Json(Vec::<SessionView>::new()).into_response()
}

pub async fn revoke_session(
    _st: State<AppState>,
    _auth: AuthUser,
    Path(_id): Path<Uuid>,
) -> impl IntoResponse {
    StatusCode::NO_CONTENT.into_response()
}
