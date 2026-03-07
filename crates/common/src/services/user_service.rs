use anyhow::Result;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, SaltString};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{User, Authentication, UserWallet, DailyQuota};
use crate::domain::enums::AccountStatus;
use crate::dto::requests::{
    SignupRequest, LoginRequest, UpdateUserRequest, VerifyUserRequest,
    ChangePasswordRequest, ResetPasswordRequest, BlockContactRequest,
    UpdateLocationRequest, DeleteAccountRequest
};
use crate::dto::responses::{UserResponse, AuthResponse, VerifyResponse};
use crate::repositories::{UserRepository, ProfileRepository};
use crate::errors::AppError;
use crate::jwt::{create_access_token, create_refresh_token};

pub struct UserService {
    user_repo: UserRepository,
    profile_repo: ProfileRepository,
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            user_repo: UserRepository::new(pool.clone()),
            profile_repo: ProfileRepository::new(pool),
            pool,
        }
    }

    pub async fn signup(&self, request: SignupRequest) -> Result<AuthResponse, AppError> {
        // Check if user already exists
        if let Some(_) = self.user_repo.find_by_email(&request.email).await? {
            return Err(AppError::Conflict("Email already exists".to_string()));
        }

        // Hash password
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(request.password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))?;

        // Create user
        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            email: Some(request.email.clone()),
            phone_number: None,
            is_verified: false,
            account_status: AccountStatus::Activated,
            location: None,
            is_deleted: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let created_user = self.user_repo.create(&user).await?;

        // Create authentication record
        let auth = Authentication {
            user_id: created_user.id,
            login: request.email,
            password_hash: password_hash.to_string(),
            created_at: chrono::Utc::now(),
        };
        self.user_repo.create_auth(&auth).await?;

        // Create user wallet
        self.user_repo.create_wallet(created_user.id).await?;

        // Create daily quota
        self.user_repo.create_daily_quota(created_user.id).await?;

        // Generate tokens
        let access_token = create_access_token(created_user.id)?;
        let refresh_token = create_refresh_token(created_user.id)?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: UserResponse::from(created_user),
        })
    }

    pub async fn login(&self, request: LoginRequest) -> Result<AuthResponse, AppError> {
        // Find authentication record
        let auth = self.user_repo.find_auth_by_login(&request.login)
            .await?
            .ok_or(AppError::Unauthorized("Invalid credentials".to_string()))?;

        // Verify password
        let argon2 = Argon2::default();
        let parsed_hash = PasswordHash::new(&auth.password_hash)
            .map_err(|e| AppError::Internal(format!("Password parsing failed: {}", e)))?;

        if argon2.verify_password(request.password.as_bytes(), &parsed_hash).is_err() {
            return Err(AppError::Unauthorized("Invalid credentials".to_string()));
        }

        // Get user
        let user = self.user_repo.find_by_id(auth.user_id).await?;

        // Generate tokens
        let access_token = create_access_token(user.id)?;
        let refresh_token = create_refresh_token(user.id)?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: UserResponse::from(user),
        })
    }

    pub async fn get_user(&self, user_id: Uuid) -> Result<UserResponse, AppError> {
        let user = self.user_repo.find_by_id(user_id).await?;
        Ok(UserResponse::from(user))
    }

    pub async fn update_user(&self, user_id: Uuid, request: UpdateUserRequest) -> Result<UserResponse, AppError> {
        let mut user = self.user_repo.find_by_id(user_id).await?;

        // Update fields if provided
        if let Some(email) = request.email {
            // Check if email is already taken by another user
            if let Some(existing_user) = self.user_repo.find_by_email(&email).await? {
                if existing_user.id != user_id {
                    return Err(AppError::Conflict("Email already exists".to_string()));
                }
            }
            user.email = Some(email);
        }

        if let Some(full_name) = request.full_name {
            // Update profile full_name
            if let Some(mut profile) = self.profile_repo.find_by_user_id(user_id).await? {
                profile.full_name = full_name;
                self.profile_repo.update(&profile).await?;
            }
        }

        if let Some(birth_date) = request.birth_date {
            // Update profile birth_date
            if let Some(mut profile) = self.profile_repo.find_by_user_id(user_id).await? {
                profile.birth_date = birth_date;
                self.profile_repo.update(&profile).await?;
            }
        }

        if let Some(gender) = request.gender {
            // Update profile gender
            if let Some(mut profile) = self.profile_repo.find_by_user_id(user_id).await? {
                profile.gender = gender;
                self.profile_repo.update(&profile).await?;
            }
        }

        if let Some(bio) = request.bio {
            // Update profile bio
            if let Some(mut profile) = self.profile_repo.find_by_user_id(user_id).await? {
                profile.bio = Some(bio);
                self.profile_repo.update(&profile).await?;
            }
        }

        user.updated_at = chrono::Utc::now();
        let updated_user = self.user_repo.update(&user).await?;
        Ok(UserResponse::from(updated_user))
    }

    pub async fn change_password(&self, user_id: Uuid, request: ChangePasswordRequest) -> Result<(), AppError> {
        // Get current auth to verify current password
        let auth = self.user_repo.find_auth_by_login(&user_id.to_string())
            .await?
            .ok_or(AppError::NotFound("User not found".to_string()))?;

        // Verify current password
        let argon2 = Argon2::default();
        let parsed_hash = PasswordHash::new(&auth.password_hash)
            .map_err(|e| AppError::Internal(format!("Password parsing failed: {}", e)))?;

        if argon2.verify_password(request.current_password.as_bytes(), &parsed_hash).is_err() {
            return Err(AppError::Unauthorized("Current password is incorrect".to_string()));
        }

        // Hash new password
        let salt = SaltString::generate(&mut OsRng);
        let new_password_hash = argon2
            .hash_password(request.new_password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))?;

        // Update password
        self.user_repo.update_password(user_id, &new_password_hash.to_string()).await?;
        Ok(())
    }

    pub async fn reset_password(&self, request: ResetPasswordRequest) -> Result<(), AppError> {
        // Find user by email
        let user = self.user_repo.find_by_email(&request.email)
            .await?
            .ok_or(AppError::NotFound("User not found".to_string()))?;

        // In a real implementation, you would validate the reset token here
        // For now, we'll just update the password
        
        // Hash new password
        let salt = SaltString::generate(&mut OsRng);
        let new_password_hash = argon2
            .hash_password(request.new_password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))?;

        // Update password
        self.user_repo.update_password(user.id, &new_password_hash.to_string()).await?;
        Ok(())
    }

    pub async fn verify_user(&self, user_id: Uuid, _request: VerifyUserRequest) -> Result<VerifyResponse, AppError> {
        let mut user = self.user_repo.find_by_id(user_id).await?;
        
        if user.is_verified {
            return Ok(VerifyResponse {
                success: true,
                message: "User already verified".to_string(),
            });
        }

        user.is_verified = true;
        user.updated_at = chrono::Utc::now();
        
        self.user_repo.update(&user).await?;

        Ok(VerifyResponse {
            success: true,
            message: "User verified successfully".to_string(),
        })
    }

    pub async fn update_location(&self, user_id: Uuid, request: UpdateLocationRequest) -> Result<(), AppError> {
        let mut user = self.user_repo.find_by_id(user_id).await?;
        
        // Create geography point
        let location = geography::Point::new(request.longitude, request.latitude);
        
        user.location = Some(location);
        user.updated_at = chrono::Utc::now();
        
        self.user_repo.update(&user).await?;
        Ok(())
    }

    pub async fn block_contact(&self, user_id: Uuid, request: BlockContactRequest) -> Result<(), AppError> {
        // Hash phone number for privacy
        let phone_hash = format!("{:x}", md5::compute(request.phone_number.as_bytes()));
        
        let blocked_contact = crate::domain::models::BlockedContact {
            id: Uuid::new_v4(),
            user_id,
            phone_hash,
            created_at: chrono::Utc::now(),
        };

        self.user_repo.create_blocked_contact(&blocked_contact).await?;
        Ok(())
    }

    pub async fn get_blocked_contacts(&self, user_id: Uuid) -> Result<Vec<crate::domain::models::BlockedContact>, AppError> {
        self.user_repo.get_blocked_contacts(user_id).await
    }

    pub async fn delete_account(&self, user_id: Uuid, request: DeleteAccountRequest) -> Result<(), AppError> {
        // Verify confirmation (in a real app, you'd have a specific confirmation string)
        if request.confirmation != "DELETE" {
            return Err(AppError::BadRequest("Invalid confirmation".to_string()));
        }

        self.user_repo.soft_delete(user_id).await?;
        Ok(())
    }

    pub async fn get_nearby_users(
        &self,
        user_id: Uuid,
        latitude: f64,
        longitude: f64,
        max_distance_km: i32,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<User>, AppError> {
        self.user_repo.find_nearby_users(user_id, latitude, longitude, max_distance_km, limit, offset).await
    }

    pub async fn get_user_wallet(&self, user_id: Uuid) -> Result<UserWallet, AppError> {
        self.user_repo.get_wallet(user_id).await
    }

    pub async fn get_daily_quota(&self, user_id: Uuid) -> Result<DailyQuota, AppError> {
        let mut quota = self.user_repo.get_daily_quota(user_id).await?;
        
        // Reset quota if it's been more than 24 hours
        if quota.last_reset + chrono::Duration::hours(24) < chrono::Utc::now() {
            quota.swipe_count = 0;
            quota.last_reset = chrono::Utc::now();
            self.user_repo.update_daily_quota(user_id, 0).await?;
        }
        
        Ok(quota)
    }

    pub async fn increment_swipe_count(&self, user_id: Uuid) -> Result<(), AppError> {
        let quota = self.get_daily_quota(user_id).await?;
        
        // Check if user has exceeded daily limit (100 swipes per day for free users)
        if quota.swipe_count >= 100 {
            return Err(AppError::BadRequest("Daily swipe limit exceeded".to_string()));
        }
        
        self.user_repo.update_daily_quota(user_id, quota.swipe_count + 1).await?;
        Ok(())
    }
}
