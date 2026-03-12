//! Action service — swipe (create action), check blocked.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Action, ActionType, Origin};
use crate::error::AppError;
use crate::repositories::{action_repo, support_repo};

#[derive(Clone)]
pub struct ActionService {
    pool: PgPool,
}

impl ActionService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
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
        action_repo::create(
            &self.pool,
            actor_id,
            target_id,
            action_type,
            origin,
            metadata,
        )
        .await
        .map_err(Into::into)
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
