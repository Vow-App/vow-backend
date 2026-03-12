//! DataLoader pour Message : batch load par id (WHERE id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::Message;
use crate::error::AppError;
use crate::services::MessageService;

#[derive(Clone)]
pub struct MessageLoader {
    pub message_service: MessageService,
}

impl MessageLoader {
    pub fn new(message_service: MessageService) -> Self {
        Self { message_service }
    }
}

impl Loader<Uuid> for MessageLoader {
    type Value = Message;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let messages = self
            .message_service
            .get_messages(keys)
            .await
            .map_err(Arc::new)?;
        Ok(messages.into_iter().map(|m| (m.id, m)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_empty_map_when_keys_empty() {
        // Use a MessageService that will never be called because keys is empty.
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let svc = MessageService::new(pool);
        let loader = MessageLoader::new(svc);

        let keys: Vec<Uuid> = Vec::new();
        let res = loader.load(&keys).await.unwrap();
        assert!(res.is_empty());
    }

    #[tokio::test]
    async fn load_propagates_error_from_service_as_arc_app_error() {
        // Use an invalid URL so that underlying queries fail, exercising the error path.
        let pool = sqlx::PgPool::connect_lazy("postgres://invalid/test").unwrap();
        let svc = MessageService::new(pool);
        let loader = MessageLoader::new(svc);

        let keys = vec![Uuid::new_v4()];
        let err = loader.load(&keys).await.err().expect("error");
        assert!(matches!(&*err, AppError::Internal(_)));
    }
}
