use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::services::UserService;
use crate::dto::requests::{
    SignupRequest, LoginRequest, UpdateUserRequest, VerifyUserRequest,
    ChangePasswordRequest, ResetPasswordRequest, BlockContactRequest,
    UpdateLocationRequest, DeleteAccountRequest
};
use crate::dto::responses::{UserResponse, AuthResponse, VerifyResponse, SuccessResponse};
use crate::errors::AppError;
use crate::middleware::AuthUser;

pub async fn signup(
    State(service): State<UserService>,
    Json(request): Json<SignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    let auth_response = service.signup(request).await?;
    Ok((StatusCode::CREATED, Json(SuccessResponse::new(auth_response))))
}

pub async fn login(
    State(service): State<UserService>,
    Json(request): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    let auth_response = service.login(request).await?;
    Ok(Json(SuccessResponse::new(auth_response)))
}

pub async fn get_current_user(
    State(service): State<UserService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = service.get_user(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(user)))
}

pub async fn get_user(
    State(service): State<UserService>,
    Path(user_id): Path<Uuid>,
    _auth: AuthUser, // Auth middleware to protect route
) -> Result<impl IntoResponse, AppError> {
    let user = service.get_user(user_id).await?;
    Ok(Json(SuccessResponse::new(user)))
}

pub async fn update_user(
    State(service): State<UserService>,
    auth: AuthUser,
    Json(request): Json<UpdateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    let user = service.update_user(auth.user_id, request).await?;
    Ok(Json(SuccessResponse::new(user)))
}

pub async fn change_password(
    State(service): State<UserService>,
    auth: AuthUser,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    service.change_password(auth.user_id, request).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Password changed successfully"
    }))))
}

pub async fn reset_password(
    State(service): State<UserService>,
    Json(request): Json<ResetPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    service.reset_password(request).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Password reset successfully"
    }))))
}

pub async fn verify_user(
    State(service): State<UserService>,
    Path(user_id): Path<Uuid>,
    Json(request): Json<VerifyUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    let response = service.verify_user(user_id, request).await?;
    Ok(Json(SuccessResponse::new(response)))
}

pub async fn update_location(
    State(service): State<UserService>,
    auth: AuthUser,
    Json(request): Json<UpdateLocationRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    service.update_location(auth.user_id, request).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Location updated successfully"
    }))))
}

pub async fn block_contact(
    State(service): State<UserService>,
    auth: AuthUser,
    Json(request): Json<BlockContactRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    service.block_contact(auth.user_id, request).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Contact blocked successfully"
    }))))
}

pub async fn get_blocked_contacts(
    State(service): State<UserService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let contacts = service.get_blocked_contacts(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(contacts)))
}

pub async fn delete_account(
    State(service): State<UserService>,
    auth: AuthUser,
    Json(request): Json<DeleteAccountRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request
    if let Err(errors) = request.validate() {
        return Err(AppError::Validation(errors));
    }

    service.delete_account(auth.user_id, request).await?;
    Ok(Json(SuccessResponse::new(serde_json::json!({
        "message": "Account deleted successfully"
    }))))
}

pub async fn get_nearby_users(
    State(service): State<UserService>,
    auth: AuthUser,
    axum::extract::Query(params): axum::extract::Query<NearbyUsersQuery>,
) -> Result<impl IntoResponse, AppError> {
    let users = service.get_nearby_users(
        auth.user_id,
        params.latitude,
        params.longitude,
        params.max_distance_km.unwrap_or(50),
        params.limit.unwrap_or(20),
        params.offset.unwrap_or(0),
    ).await?;
    
    Ok(Json(SuccessResponse::new(users)))
}

pub async fn get_user_wallet(
    State(service): State<UserService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let wallet = service.get_user_wallet(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(wallet)))
}

pub async fn get_daily_quota(
    State(service): State<UserService>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let quota = service.get_daily_quota(auth.user_id).await?;
    Ok(Json(SuccessResponse::new(quota)))
}

#[derive(serde::Deserialize)]
pub struct NearbyUsersQuery {
    pub latitude: f64,
    pub longitude: f64,
    pub max_distance_km: Option<i32>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}
