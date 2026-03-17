//! Action service — swipe (create action), check blocked, quota, mutual like → auto-create match.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Action, ActionType, Origin};
use crate::error::AppError;
use crate::quota::{self, daily_likes_limit};
use crate::repositories::{action_repo, support_repo};
use crate::services::{MatchService, SubscriptionService};

#[derive(Clone)]
pub struct ActionService {
    pool: PgPool,
    match_service: MatchService,
    subscription_service: SubscriptionService,
}

impl ActionService {
    pub fn new(
        pool: PgPool,
        match_service: MatchService,
        subscription_service: SubscriptionService,
    ) -> Self {
        Self {
            pool,
            match_service,
            subscription_service,
        }
    }

    pub async fn get_action(&self, id: Uuid) -> Result<Option<Action>, AppError> {
        action_repo::get_action_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn create_action(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        action_type: ActionType,
        origin: Origin,
        metadata: Option<serde_json::Value>,
    ) -> Result<Action, AppError> {
        if support_repo::is_blocked(&self.pool, actor_id, target_id)
            .await
            .map_err(AppError::from)?
        {
            return Err(AppError::Blocked);
        }
        if matches!(action_type, ActionType::Like | ActionType::SuperLike) {
            let subscription = self
                .subscription_service
                .get_active_for_user(actor_id)
                .await?;
            let limit = daily_likes_limit(subscription.as_ref().map(|s| s.tier));
            if limit != quota::UNLIMITED {
                let count = support_repo::count_like_superlike_today(&self.pool, actor_id)
                    .await
                    .map_err(AppError::from)?;
                if count >= limit {
                    return Err(AppError::QuotaExceeded(format!(
                        "Quota journalier de likes atteint ({}/{} utilisés aujourd'hui).",
                        count, limit
                    )));
                }
            }
        }
        let action = action_repo::create(
            &self.pool,
            actor_id,
            target_id,
            action_type,
            origin,
            metadata,
        )
        .await
        .map_err(AppError::from)?;
        if matches!(action_type, ActionType::Like | ActionType::SuperLike) {
            self.ensure_mutual_match_if_any(actor_id, target_id).await?;
        }
        Ok(action)
    }

    /// If target has already liked/superliked actor, create a match between them (no duplicate).
    async fn ensure_mutual_match_if_any(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
    ) -> Result<(), AppError> {
        let reciprocal =
            action_repo::exists_like_or_superlike_from_to(&self.pool, target_id, actor_id)
                .await
                .map_err(AppError::from)?;
        if !reciprocal {
            return Ok(());
        }
        let existing = self
            .match_service
            .find_active_match_between(actor_id, target_id)
            .await?;
        if existing.is_some() {
            return Ok(());
        }
        let _ = self
            .match_service
            .create_match(actor_id, target_id, 1.0)
            .await?;
        Ok(())
    }

    /// Returns (likes_used_today, daily_limit). limit is -1 for unlimited.
    pub async fn get_daily_quota_status(&self, user_id: Uuid) -> Result<(i64, i64), AppError> {
        let subscription = self
            .subscription_service
            .get_active_for_user(user_id)
            .await?;
        let limit = daily_likes_limit(subscription.as_ref().map(|s| s.tier));
        let used = support_repo::count_like_superlike_today(&self.pool, user_id)
            .await
            .map_err(AppError::from)?;
        Ok((used, limit))
    }

    pub async fn is_blocked(&self, user_id: Uuid, target_id: Uuid) -> Result<bool, AppError> {
        support_repo::is_blocked(&self.pool, user_id, target_id)
            .await
            .map_err(Into::into)
    }

    pub async fn delete_action(&self, id: Uuid, requester_id: Uuid) -> Result<Action, AppError> {
        let action = action_repo::get_action_by_id(&self.pool, id)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::NotFound("action".to_string()))?;
        if action.actor_id != requester_id {
            return Err(AppError::Unauthorized);
        }
        action_repo::delete_action(&self.pool, id, requester_id)
            .await
            .map_err(Into::into)
    }
}
