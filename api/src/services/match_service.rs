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

    pub async fn get_matches(&self, ids: &[Uuid]) -> Result<Vec<Match>, AppError> {
        match_repo::get_matches_by_ids(&self.pool, ids)
            .await
            .map_err(Into::into)
    }

    pub async fn get_matches_for_user(
        &self,
        user_id: Uuid,
        limit: i64,
        cursor: Option<Uuid>,
    ) -> Result<Vec<Match>, AppError> {
        if let Some(c) = cursor {
            let exists = match_repo::cursor_match_exists_for_user(&self.pool, user_id, c)
                .await
                .map_err(AppError::from)?;
            if !exists {
                return Err(AppError::Validation("invalid cursor".to_string()));
            }
        }

        match_repo::get_matches_for_user(&self.pool, user_id, limit, cursor)
            .await
            .map_err(Into::into)
    }

    /// Create a match between two users. Stores (user_one_id, user_two_id) in canonical order (min, max UUID) for idempotence.
    pub async fn create_match(
        &self,
        user_one_id: Uuid,
        user_two_id: Uuid,
        match_score: f64,
    ) -> Result<Match, AppError> {
        let (u1, u2) = if user_one_id <= user_two_id {
            (user_one_id, user_two_id)
        } else {
            (user_two_id, user_one_id)
        };
        match_repo::create_match(&self.pool, u1, u2, match_score)
            .await
            .map_err(Into::into)
    }

    /// Returns an active match between two users if one exists (order-agnostic).
    pub async fn find_active_match_between(
        &self,
        user_a: Uuid,
        user_b: Uuid,
    ) -> Result<Option<Match>, AppError> {
        match_repo::find_active_match_between(&self.pool, user_a, user_b)
            .await
            .map_err(Into::into)
    }

    pub async fn soft_delete_match(
        &self,
        match_id: Uuid,
        requester_id: Uuid,
    ) -> Result<Match, AppError> {
        // Ensure the requester is part of the match and that it exists
        let m = match_repo::get_match_by_id(&self.pool, match_id)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::NotFound("match".to_string()))?;
        if m.user_one_id != requester_id && m.user_two_id != requester_id {
            return Err(AppError::Unauthorized);
        }
        match_repo::soft_delete_match(&self.pool, match_id, requester_id)
            .await
            .map_err(Into::into)
    }
}
