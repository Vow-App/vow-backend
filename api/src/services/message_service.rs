//! Message service — get_message, list messages for match.

use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Message;
use crate::error::AppError;
use crate::repositories::{match_repo, message_repo};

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

    pub async fn get_messages(&self, ids: &[Uuid]) -> Result<Vec<Message>, AppError> {
        message_repo::get_messages_by_ids(&self.pool, ids)
            .await
            .map_err(Into::into)
    }

    pub async fn get_messages_for_match(
        &self,
        match_id: Uuid,
        limit: i64,
        cursor: Option<Uuid>,
    ) -> Result<Vec<Message>, AppError> {
        if let Some(c) = cursor {
            let exists = message_repo::cursor_message_exists_for_match(&self.pool, match_id, c)
                .await
                .map_err(AppError::from)?;
            if !exists {
                return Err(AppError::Validation("invalid cursor".to_string()));
            }
        }

        message_repo::get_messages_for_match(&self.pool, match_id, limit, cursor)
            .await
            .map_err(Into::into)
    }

    pub async fn send_message(
        &self,
        match_id: Uuid,
        sender_id: Uuid,
        parent_message_id: Option<Uuid>,
        content_type: Option<crate::domain::ContentType>,
        body: Option<String>,
        metadata: Option<serde_json::Value>,
    ) -> Result<Message, AppError> {
        let m = match_repo::get_match_by_id(&self.pool, match_id)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::NotFound("match".to_string()))?;
        if m.user_one_id != sender_id && m.user_two_id != sender_id {
            return Err(AppError::Unauthorized);
        }
        message_repo::create_message(
            &self.pool,
            match_id,
            sender_id,
            parent_message_id,
            content_type,
            body.as_deref(),
            metadata.as_ref(),
        )
        .await
        .map_err(Into::into)
    }

    pub async fn edit_message(
        &self,
        message_id: Uuid,
        sender_id: Uuid,
        new_body: String,
    ) -> Result<Message, AppError> {
        let msg = message_repo::get_message_by_id(&self.pool, message_id)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::NotFound("message".to_string()))?;
        if msg.sender_id != sender_id {
            return Err(AppError::Unauthorized);
        }
        let mut history: Vec<serde_json::Value> = msg
            .edit_history
            .as_ref()
            .and_then(|h| serde_json::from_value(h.clone()).ok())
            .unwrap_or_default();
        history.push(serde_json::json!({ "body": msg.body, "at": chrono::Utc::now() }));
        let edit_history =
            serde_json::to_value(history).unwrap_or(serde_json::Value::Array(vec![]));
        message_repo::update_message(&self.pool, message_id, &new_body, &edit_history)
            .await
            .map_err(Into::into)
    }

    pub async fn get_reactions_for_message(
        &self,
        message_id: Uuid,
    ) -> Result<Vec<crate::domain::MessageReaction>, AppError> {
        message_repo::get_reactions_for_message(&self.pool, message_id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_reactions_for_messages(
        &self,
        message_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<crate::domain::MessageReaction>>, AppError> {
        // Preserve the DataLoader contract: every key gets a value (possibly empty).
        let reactions = message_repo::get_reactions_for_message_ids(&self.pool, message_ids)
            .await
            .map_err(AppError::from)?;

        let mut grouped: HashMap<Uuid, Vec<crate::domain::MessageReaction>> =
            message_ids.iter().map(|&id| (id, Vec::new())).collect();

        for r in reactions {
            grouped.entry(r.message_id).or_default().push(r);
        }

        Ok(grouped)
    }

    pub async fn get_last_messages_for_matches(
        &self,
        match_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Message>, AppError> {
        let rows = message_repo::get_last_messages_for_match_ids(&self.pool, match_ids)
            .await
            .map_err(AppError::from)?;
        Ok(rows.into_iter().map(|m| (m.match_id, m)).collect())
    }

    pub async fn add_reaction(
        &self,
        message_id: Uuid,
        user_id: Uuid,
        emoji: String,
    ) -> Result<crate::domain::MessageReaction, AppError> {
        message_repo::add_reaction(&self.pool, message_id, user_id, &emoji)
            .await
            .map_err(Into::into)
    }

    pub async fn delete_message(
        &self,
        message_id: Uuid,
        requester_id: Uuid,
    ) -> Result<Message, AppError> {
        let msg = message_repo::get_message_by_id(&self.pool, message_id)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::NotFound("message".to_string()))?;
        if msg.sender_id != requester_id {
            return Err(AppError::Unauthorized);
        }
        message_repo::delete_message(&self.pool, message_id)
            .await
            .map_err(Into::into)
    }
}
