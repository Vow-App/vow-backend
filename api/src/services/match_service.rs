//! Match service — get_match, list matches for user (cursor pagination).

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Match;
use crate::error::AppError;
use crate::repositories::match_repo;

#[derive(Clone)]
pub struct MatchService {
    pool: PgPool,
}

impl MatchService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_match(&self, id: Uuid) -> Result<Option<Match>, AppError> {
        match_repo::get_match_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_matches_for_user(
        &self,
        user_id: Uuid,
        limit: i64,
        cursor: Option<Uuid>,
    ) -> Result<Vec<Match>, AppError> {
        match_repo::get_matches_for_user(&self.pool, user_id, limit, cursor)
            .await
            .map_err(Into::into)
    }
}
