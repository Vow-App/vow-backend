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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_empty_map_when_keys_empty() {
        // Use a SubscriptionService that will never be called because keys is empty.
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let svc = SubscriptionService::new(pool);
        let loader = SubscriptionLoader::new(svc);

        let keys: Vec<Uuid> = Vec::new();
        let res = loader.load(&keys).await.unwrap();
        assert!(res.is_empty());
    }

    #[tokio::test]
    async fn load_propagates_error_from_service_as_arc_app_error() {
        // Use an invalid URL so that underlying queries fail, exercising the error path.
        let pool = sqlx::PgPool::connect_lazy("postgres://invalid/test").unwrap();
        let svc = SubscriptionService::new(pool);
        let loader = SubscriptionLoader::new(svc);

        let keys = vec![Uuid::new_v4()];
        let err = loader.load(&keys).await.err().expect("error");
        assert!(matches!(&*err, AppError::Internal(_)));
    }
}
