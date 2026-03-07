use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{User, Authentication, UserWallet, DailyQuota, BlockedContact};
use crate::errors::AppError;

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<User, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM vow.users 
            WHERE id = $1 AND is_deleted = false
            "#
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM vow.users 
            WHERE email = $1 AND is_deleted = false
            "#
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_by_phone(&self, phone: &str) -> Result<Option<User>, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM vow.users 
            WHERE phone_number = $1 AND is_deleted = false
            "#
        )
        .bind(phone)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn create(&self, user: &User) -> Result<User, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            INSERT INTO vow.users (id, email, phone_number, is_verified, account_status, location, is_deleted, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.phone_number)
        .bind(user.is_verified)
        .bind(user.account_status)
        .bind(user.location)
        .bind(user.is_deleted)
        .bind(user.created_at)
        .bind(user.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn update(&self, user: &User) -> Result<User, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            UPDATE vow.users 
            SET email = $2, phone_number = $3, is_verified = $4, account_status = $5, 
                location = $6, updated_at = $7
            WHERE id = $1 AND is_deleted = false
            RETURNING *
            "#
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.phone_number)
        .bind(user.is_verified)
        .bind(user.account_status)
        .bind(user.location)
        .bind(chrono::Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn soft_delete(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE vow.users 
            SET is_deleted = true, updated_at = $1
            WHERE id = $2
            "#
        )
        .bind(chrono::Utc::now())
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn find_nearby_users(
        &self,
        user_id: Uuid,
        latitude: f64,
        longitude: f64,
        max_distance_km: i32,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<User>, AppError> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT u.* FROM vow.users u
            WHERE u.id != $1 
              AND u.is_deleted = false
              AND u.location IS NOT NULL
              AND ST_DWithin(
                  u.location::geography,
                  ST_MakePoint($2, $3)::geography,
                  $4 * 1000
              )
            ORDER BY u.location <-> ST_MakePoint($2, $3)
            LIMIT $5 OFFSET $6
            "#
        )
        .bind(user_id)
        .bind(longitude)
        .bind(latitude)
        .bind(max_distance_km)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Authentication methods
    pub async fn create_auth(&self, auth: &Authentication) -> Result<Authentication, AppError> {
        sqlx::query_as::<_, Authentication>(
            r#"
            INSERT INTO vow.authentication (user_id, login, password_hash, created_at)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#
        )
        .bind(auth.user_id)
        .bind(&auth.login)
        .bind(&auth.password_hash)
        .bind(auth.created_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_auth_by_login(&self, login: &str) -> Result<Option<Authentication>, AppError> {
        sqlx::query_as::<_, Authentication>(
            r#"
            SELECT a.*, u.is_verified, u.account_status 
            FROM vow.authentication a
            JOIN vow.users u ON a.user_id = u.id
            WHERE a.login = $1 AND u.is_deleted = false
            "#
        )
        .bind(login)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn update_password(&self, user_id: Uuid, password_hash: &str) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE vow.authentication 
            SET password_hash = $1
            WHERE user_id = $2
            "#
        )
        .bind(password_hash)
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    // User Wallet methods
    pub async fn get_wallet(&self, user_id: Uuid) -> Result<UserWallet, AppError> {
        sqlx::query_as::<_, UserWallet>(
            r#"
            SELECT * FROM vow.user_wallets 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn create_wallet(&self, user_id: Uuid) -> Result<UserWallet, AppError> {
        sqlx::query_as::<_, UserWallet>(
            r#"
            INSERT INTO vow.user_wallets (user_id, super_likes_count, super_messages_count, boosts_count, reverts_count)
            VALUES ($1, 0, 0, 0, 0)
            RETURNING *
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn update_wallet(&self, wallet: &UserWallet) -> Result<UserWallet, AppError> {
        sqlx::query_as::<_, UserWallet>(
            r#"
            UPDATE vow.user_wallets 
            SET super_likes_count = $2, super_messages_count = $3, boosts_count = $4, reverts_count = $5
            WHERE user_id = $1
            RETURNING *
            "#
        )
        .bind(wallet.user_id)
        .bind(wallet.super_likes_count)
        .bind(wallet.super_messages_count)
        .bind(wallet.boosts_count)
        .bind(wallet.reverts_count)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Daily Quota methods
    pub async fn get_daily_quota(&self, user_id: Uuid) -> Result<DailyQuota, AppError> {
        sqlx::query_as::<_, DailyQuota>(
            r#"
            SELECT * FROM vow.daily_quotas 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn create_daily_quota(&self, user_id: Uuid) -> Result<DailyQuota, AppError> {
        sqlx::query_as::<_, DailyQuota>(
            r#"
            INSERT INTO vow.daily_quotas (user_id, swipe_count, last_reset)
            VALUES ($1, 0, $2)
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(chrono::Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn update_daily_quota(&self, user_id: Uuid, swipe_count: i32) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE vow.daily_quotas 
            SET swipe_count = $1, last_reset = $2
            WHERE user_id = $3
            "#
        )
        .bind(swipe_count)
        .bind(chrono::Utc::now())
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    // Blocked Contacts methods
    pub async fn create_blocked_contact(&self, contact: &BlockedContact) -> Result<BlockedContact, AppError> {
        sqlx::query_as::<_, BlockedContact>(
            r#"
            INSERT INTO vow.blocked_contacts (id, user_id, phone_hash, created_at)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#
        )
        .bind(contact.id)
        .bind(contact.user_id)
        .bind(&contact.phone_hash)
        .bind(contact.created_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_blocked_contacts(&self, user_id: Uuid) -> Result<Vec<BlockedContact>, AppError> {
        sqlx::query_as::<_, BlockedContact>(
            r#"
            SELECT * FROM vow.blocked_contacts 
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }
}
