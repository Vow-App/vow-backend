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
