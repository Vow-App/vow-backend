use axum::{
    extract::{Path, State, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::services::MatchingService;
use crate::dto::requests::{SwipeRequest, GetTopPicksRequest};
use crate::dto::responses::{SuccessResponse, PaginatedResponse};
use crate::errors::AppError;
use crate::middleware::AuthUser;

pub async fn swipe(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Json(request): Json<SwipeRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    let match_result = service.swipe(auth.user_id, request).await?;
    
    if let Some(match_record) = match_result {
        Ok((StatusCode::CREATED, Json(SuccessResponse::new(match_record))))
    } else {
        Ok(Json(SuccessResponse::new(serde_json::json!({
            "message": "Swipe recorded",
            "match": null
        }))))
    }
}

pub async fn super_like(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Path(target_id): Path<Uuid>,
    Query(params): Query<SuperLikeParams>,
) -> Result<impl IntoResponse, AppError> {
    let match_result = service.super_like(
        auth.user_id, 
        target_id, 
        params.origin.unwrap_or(crate::domain::enums::Origin::SwipeDeck)
    ).await?;
    
    if let Some(match_record) = match_result {
        Ok((StatusCode::CREATED, Json(SuccessResponse::new(match_record))))
    } else {
        Ok(Json(SuccessResponse::new(serde_json::json!({
            "message": "Super like sent",
            "match": null
        }))))
    }
}

pub async fn get_matches(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Query(params): Query<MatchQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    let matches = service.get_matches(
        auth.user_id,
        params.limit.unwrap_or(20),
        params.offset.unwrap_or(0),
    ).await?;
    
    Ok(Json(SuccessResponse::new(matches)))
}

pub async fn get_match(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Path(match_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let match_record = service.get_match(auth.user_id, match_id).await?;
    
    if let Some(m) = match_record {
        Ok(Json(SuccessResponse::new(m)))
    } else {
        Err(AppError::NotFound("Match not found".to_string()))
    }
}

pub async fn unmatch(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Path(match_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    service.unmatch(auth.user_id, match_id).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Unmatched successfully"
    }))))
}

pub async fn get_discovery_candidates(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Query(params): Query<DiscoveryQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    let candidates = service.get_discovery_candidates(
        auth.user_id,
        params.limit.unwrap_or(20),
        params.offset.unwrap_or(0),
    ).await?;
    
    Ok(Json(SuccessResponse::new(candidates)))
}

pub async fn get_top_picks(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Query(params): Query<GetTopPicksRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = params.validate() {
        return Err(AppError::Validation(errors));
    }

    let top_picks = service.get_top_picks(
        auth.user_id,
        params.limit.unwrap_or(10),
        params.offset.unwrap_or(0),
    ).await?;
    
    Ok(Json(SuccessResponse::new(top_picks)))
}

pub async fn refresh_top_picks(
    State(service): State<MatchingService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    service.refresh_top_picks(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Top picks refreshed"
    }))))
}

pub async fn get_match_statistics(
    State(service): State<MatchingService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let stats = service.get_match_statistics(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(stats)))
}

pub async fn get_mutual_likes(
    State(service): State<MatchingService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let mutual_likes = service.get_mutual_likes(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(mutual_likes)))
}

pub async fn revert_action(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Path(action_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    service.revert_action(auth.user_id, action_id).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Action reverted successfully"
    }))))
}

pub async fn boost_profile(
    State(service): State<MatchingService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    service.boost_profile(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Profile boosted successfully"
    }))))
}

pub async fn calculate_match_score(
    State(service): State<MatchingService>,
    auth: AuthUser,
    Path(target_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let score = service.calculate_match_score(auth.user_id, target_id).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "match_score": score
    }))))
}

#[derive(serde::Deserialize)]
pub struct SuperLikeParams {
    pub origin: Option<crate::domain::enums::Origin>,
}

#[derive(serde::Deserialize)]
pub struct MatchQueryParams {
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}

#[derive(serde::Deserialize)]
pub struct DiscoveryQueryParams {
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}
