//! Subscription service — get subscription, validate active.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Subscription;
use crate::error::AppError;
use crate::repositories::subscription_repo;

#[derive(Clone)]
pub struct SubscriptionService {
    pool: PgPool,
}

impl SubscriptionService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_subscription(&self, id: Uuid) -> Result<Option<Subscription>, AppError> {
        subscription_repo::get_subscription_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_subscriptions(&self, ids: &[Uuid]) -> Result<Vec<Subscription>, AppError> {
        subscription_repo::get_subscriptions_by_ids(&self.pool, ids)
            .await
            .map_err(Into::into)
    }

    pub async fn get_active_for_user(&self, user_id: Uuid) -> Result<Option<Subscription>, AppError> {
        subscription_repo::get_active_by_user_id(&self.pool, user_id)
            .await
            .map_err(Into::into)
    }
}
