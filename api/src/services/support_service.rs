//! Support service — top picks, etc.

use sqlx::PgPool;
use std::collections::HashSet;
use uuid::Uuid;

use crate::domain::TopPick;
use crate::error::AppError;
use crate::repositories::support_repo;

#[derive(Clone)]
pub struct SupportService {
    pool: PgPool,
}

impl SupportService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_top_picks_for_user(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<TopPick>, AppError> {
        support_repo::get_top_picks_for_user(&self.pool, user_id, limit)
            .await
            .map_err(Into::into)
    }

    pub async fn get_top_pick_candidate_ids_for_user(
        &self,
        user_id: Uuid,
        candidate_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, AppError> {
        let ids =
            support_repo::get_top_pick_candidate_ids_for_user(&self.pool, user_id, candidate_ids)
                .await
                .map_err(AppError::from)?;
        Ok(ids.into_iter().collect())
    }
}
