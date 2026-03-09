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
}
