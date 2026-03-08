//! Message service — get_message, list messages for match.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Message;
use crate::error::AppError;
use crate::repositories::message_repo;

#[derive(Clone)]
pub struct MessageService {
    pool: PgPool,
}

impl MessageService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_message(&self, id: Uuid) -> Result<Option<Message>, AppError> {
        message_repo::get_message_by_id(&self.pool, id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_messages_for_match(
        &self,
        match_id: Uuid,
        limit: i64,
        cursor: Option<Uuid>,
    ) -> Result<Vec<Message>, AppError> {
        message_repo::get_messages_for_match(&self.pool, match_id, limit, cursor)
            .await
            .map_err(Into::into)
    }
}
