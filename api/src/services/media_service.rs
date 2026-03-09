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

    pub async fn get_media_batch(&self, ids: &[Uuid]) -> Result<Vec<Media>, AppError> {
        media_repo::get_media_by_ids(&self.pool, ids)
            .await
            .map_err(Into::into)
    }

    pub async fn get_media_for_user(&self, user_id: Uuid) -> Result<Vec<Media>, AppError> {
        media_repo::get_media_for_user(&self.pool, user_id)
            .await
            .map_err(Into::into)
    }

    pub async fn add_media(
        &self,
        user_id: Uuid,
        url: String,
        type_: crate::domain::MediaType,
        blur_rate: f64,
        position: i32,
    ) -> Result<Media, AppError> {
        media_repo::create_media(&self.pool, user_id, &url, type_, blur_rate, position)
            .await
            .map_err(Into::into)
    }
}
