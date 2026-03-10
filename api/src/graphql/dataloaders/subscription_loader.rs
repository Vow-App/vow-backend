//! DataLoader pour Subscription : batch load par id (WHERE id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::Subscription;
use crate::error::AppError;
use crate::services::SubscriptionService;

#[derive(Clone)]
pub struct SubscriptionLoader {
    pub subscription_service: SubscriptionService,
}

impl SubscriptionLoader {
    pub fn new(subscription_service: SubscriptionService) -> Self {
        Self {
            subscription_service,
        }
    }
}

impl Loader<Uuid> for SubscriptionLoader {
    type Value = Subscription;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let subs = self
            .subscription_service
            .get_subscriptions(keys)
            .await
            .map_err(Arc::new)?;
        Ok(subs.into_iter().map(|s| (s.id, s)).collect())
    }
}
