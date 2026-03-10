//! Profile service — get_profile, get_profiles; uses repositories only.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Profile;
use crate::error::AppError;
use crate::repositories::profile_repo;

#[derive(Clone)]
pub struct ProfileService {
    pool: PgPool,
}

impl ProfileService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_profile(&self, user_id: Uuid) -> Result<Option<Profile>, AppError> {
        profile_repo::get_profile_by_user_id(&self.pool, user_id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_profiles(&self, user_ids: &[Uuid]) -> Result<Vec<Profile>, AppError> {
        profile_repo::get_profiles_by_user_ids(&self.pool, user_ids)
            .await
            .map_err(Into::into)
    }

    pub async fn upsert_profile(&self, profile: Profile) -> Result<Profile, AppError> {
        profile_repo::upsert_profile(&self.pool, &profile)
            .await
            .map_err(Into::into)
    }

    pub async fn delete_profile(&self, user_id: Uuid) -> Result<Profile, AppError> {
        profile_repo::delete_profile(&self.pool, user_id)
            .await
            .map_err(Into::into)
    }
}
