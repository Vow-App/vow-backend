//! GraphQL Message type — every column from vow.messages.

use async_graphql::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::Message as DomainMessage;

#[derive(SimpleObject)]
pub struct Message {
    pub id: Uuid,
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub metadata: Option<String>,
    pub content_type: Option<String>,
    pub body: Option<String>,
    pub is_edited: bool,
    pub edit_history: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
    pub edited_at: Option<DateTime<Utc>>,
}

impl From<DomainMessage> for Message {
    fn from(m: DomainMessage) -> Self {
        Message {
            id: m.id,
            match_id: m.match_id,
            sender_id: m.sender_id,
            parent_message_id: m.parent_message_id,
            metadata: m.metadata.and_then(|v| serde_json::to_string(&v).ok()),
            content_type: m.content_type.map(|c| format!("{:?}", c).to_lowercase()),
            body: m.body,
            is_edited: m.is_edited,
            edit_history: m.edit_history.and_then(|v| serde_json::to_string(&v).ok()),
            sent_at: m.sent_at,
            delivered_at: m.delivered_at,
            read_at: m.read_at,
            edited_at: m.edited_at,
        }
    }
}
