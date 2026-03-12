//! User service — get_user, batch load; uses repositories only.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::User;
use crate::error::AppError;
use crate::repositories::user_repo;

#[derive(Clone)]
pub struct UserService {
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_user(&self, id: Uuid) -> Result<Option<User>, AppError> {
        user_repo::get_user_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_users(&self, ids: &[Uuid]) -> Result<Vec<User>, AppError> {
        user_repo::get_users_by_ids(&self.pool, ids)
            .await
            .map_err(Into::into)
    }

    /// Update current user's email.
    pub async fn update_email(&self, id: Uuid, email: String) -> Result<User, AppError> {
        use sqlx::Error as SqlxError;
        match user_repo::update_email(&self.pool, id, &email).await {
            Ok(u) => Ok(u),
            Err(SqlxError::Database(db_err)) if db_err.constraint() == Some("users_email_key") => {
                Err(AppError::Conflict("email_taken".into()))
            }
            Err(e) => Err(AppError::Internal(anyhow::Error::from(e))),
        }
    }

    /// Update current user's phone number.
    pub async fn update_phone_number(
        &self,
        id: Uuid,
        phone_number: String,
    ) -> Result<User, AppError> {
        use sqlx::Error as SqlxError;
        match user_repo::update_phone_number(&self.pool, id, &phone_number).await {
            Ok(u) => Ok(u),
            Err(SqlxError::Database(db_err))
                if db_err.constraint() == Some("users_phone_number_key") =>
            {
                Err(AppError::Conflict("phone_taken".into()))
            }
            Err(e) => Err(AppError::Internal(anyhow::Error::from(e))),
        }
    }

    /// Update current user's location from WGS84 lat/lon.
    pub async fn update_location(
        &self,
        id: Uuid,
        location_wkt: Option<String>,
    ) -> Result<User, AppError> {
        user_repo::update_location(&self.pool, id, location_wkt.as_deref())
            .await
            .map_err(Into::into)
    }

    /// Clear current user's email (set to NULL).
    pub async fn clear_email(&self, id: Uuid) -> Result<User, AppError> {
        user_repo::clear_email(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    /// Clear current user's phone number (set to NULL).
    pub async fn clear_phone_number(&self, id: Uuid) -> Result<User, AppError> {
        user_repo::clear_phone_number(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    /// Clear current user's location (set to NULL).
    pub async fn clear_location(&self, id: Uuid) -> Result<User, AppError> {
        user_repo::update_location(&self.pool, id, None)
            .await
            .map_err(Into::into)
    }
}
