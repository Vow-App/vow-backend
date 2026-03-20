//! DataLoader for batching message reactions by `message_id`.

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::MessageReaction;
use crate::error::AppError;
use crate::services::MessageService;

#[derive(Clone)]
pub struct ReactionsLoader {
    message_service: MessageService,
}

impl ReactionsLoader {
    pub fn new(message_service: MessageService) -> Self {
        Self {
            message_service,
        }
    }
}

impl Loader<Uuid> for ReactionsLoader {
    type Value = Vec<MessageReaction>;
    type Error = Arc<AppError>;

    async fn load(
        &self,
        keys: &[Uuid],
    ) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }

        let grouped = self
            .message_service
            .get_reactions_for_messages(keys)
            .await
            .map_err(Arc::new)?;

        Ok(grouped)
    }
}

