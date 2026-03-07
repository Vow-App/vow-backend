use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::enums::AccountStatus;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub is_verified: bool,
    pub account_status: AccountStatus,
    pub location: Option<geography::Point>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Authentication {
    pub user_id: Uuid,
    pub login: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserWallet {
    pub user_id: Uuid,
    pub super_likes_count: i32,
    pub super_messages_count: i32,
    pub boosts_count: i32,
    pub reverts_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DailyQuota {
    pub user_id: Uuid,
    pub swipe_count: i32,
    pub last_reset: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BlockedContact {
    pub id: Uuid,
    pub user_id: Uuid,
    pub phone_hash: String,
    pub created_at: DateTime<Utc>,
}
