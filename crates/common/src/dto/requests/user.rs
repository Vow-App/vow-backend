use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::enums::Gender;

#[derive(Debug, Deserialize, Validate)]
pub struct SignupRequest {
    #[validate(email)]
    pub email: String,
    
    #[validate(length(min = 8))]
    pub password: String,
    
    #[validate(length(min = 2, max = 50))]
    pub full_name: String,
    
    pub birth_date: NaiveDate,
    
    pub gender: Gender,
    
    #[validate(length(max = 100))]
    pub bio: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 1))]
    pub login: String,
    
    #[validate(length(min = 1))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(email)]
    pub email: Option<String>,
    
    #[validate(length(min = 2, max = 50))]
    pub full_name: Option<String>,
    
    #[validate(length(max = 100))]
    pub bio: Option<String>,
    
    pub birth_date: Option<NaiveDate>,
    
    pub gender: Option<Gender>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct VerifyUserRequest {
    #[validate(length(min = 1))]
    pub token: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    #[validate(length(min = 1))]
    pub current_password: String,
    
    #[validate(length(min = 8))]
    pub new_password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ResetPasswordRequest {
    #[validate(email)]
    pub email: String,
    
    #[validate(length(min = 1))]
    pub reset_token: String,
    
    #[validate(length(min = 8))]
    pub new_password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BlockContactRequest {
    #[validate(length(min = 1))]
    pub phone_number: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateLocationRequest {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct DeleteAccountRequest {
    #[validate(length(min = 1))]
    pub confirmation: String,
}
