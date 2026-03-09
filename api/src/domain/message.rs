//! vow.messages and vow.message_reactions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::ContentType;

/// vow.messages (create-data.sql L508-525)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Message {
    pub id: Uuid,
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
    pub content_type: Option<ContentType>,
    pub body: Option<String>,
    pub is_edited: bool,
    pub edit_history: Option<serde_json::Value>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
    pub edited_at: Option<DateTime<Utc>>,
}

/// vow.message_reactions (L527-534). No PK in DDL; logical key (message_id, user_id).
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MessageReaction {
    pub message_id: Uuid,
    pub user_id: Uuid,
    pub emoji: String,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_serde_roundtrip() {
        let m = Message {
            id: Uuid::nil(),
            match_id: Uuid::nil(),
            sender_id: Uuid::nil(),
            parent_message_id: None,
            metadata: None,
            content_type: Some(ContentType::Text),
            body: Some("Hi".into()),
            is_edited: false,
            edit_history: None,
            sent_at: Some(Utc::now()),
            delivered_at: None,
            read_at: None,
            edited_at: None,
        };
        let j = serde_json::to_string(&m).unwrap();
        let _: Message = serde_json::from_str(&j).unwrap();
    }
}
