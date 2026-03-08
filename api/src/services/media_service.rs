//! Media service — get_media, list by user.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Media;
use crate::error::AppError;
use crate::repositories::media_repo;

#[derive(Clone)]
pub struct MediaService {
    pool: PgPool,
}

impl MediaService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_media(&self, id: Uuid) -> Result<Option<Media>, AppError> {
        media_repo::get_media_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_media_for_user(&self, user_id: Uuid) -> Result<Vec<Media>, AppError> {
        media_repo::get_media_for_user(&self.pool, user_id)
            .await
            .map_err(Into::into)
    }
}
