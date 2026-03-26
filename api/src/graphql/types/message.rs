//! GraphQL Message and MessageReaction types — vow.messages, vow.message_reactions.

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::{Message as DomainMessage, MessageReaction as DomainMessageReaction};
use crate::graphql::dataloaders::ReactionsLoader;
use crate::graphql::types::ContentTypeGql;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Message {
    pub id: Uuid,
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub metadata: Option<String>,
    pub content_type: Option<ContentTypeGql>,
    pub body: Option<String>,
    pub is_edited: bool,
    pub edit_history: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
    pub edited_at: Option<DateTime<Utc>>,
}

#[ComplexObject]
impl Message {
    /// Reactions on this message.
    async fn reactions(&self, ctx: &Context<'_>) -> Result<Vec<MessageReaction>> {
        let loader = ctx
            .data::<DataLoader<ReactionsLoader>>()
            .map_err(|e| e.message)?;

        let list = loader
            .load_one(self.id)
            .await
            .map_err(|e| e.to_string())?
            .unwrap_or_default();

        Ok(list.into_iter().map(MessageReaction::from).collect())
    }
}

#[derive(SimpleObject, Clone)]
pub struct MessageReaction {
    pub message_id: Uuid,
    pub user_id: Uuid,
    pub emoji: String,
    pub created_at: DateTime<Utc>,
}

impl From<DomainMessage> for Message {
    fn from(m: DomainMessage) -> Self {
        Message {
            id: m.id,
            match_id: m.match_id,
            sender_id: m.sender_id,
            parent_message_id: m.parent_message_id,
            metadata: m.metadata.and_then(|v| serde_json::to_string(&v).ok()),
            content_type: m.content_type.map(Into::into),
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

impl From<DomainMessageReaction> for MessageReaction {
    fn from(r: DomainMessageReaction) -> Self {
        MessageReaction {
            message_id: r.message_id,
            user_id: r.user_id,
            emoji: r.emoji,
            created_at: r.created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ContentType;
    use chrono::Utc;

    #[test]
    fn from_domain_message() {
        let id = Uuid::new_v4();
        let m = DomainMessage {
            id,
            match_id: Uuid::nil(),
            sender_id: Uuid::nil(),
            parent_message_id: None,
            metadata: None,
            content_type: Some(ContentType::Text),
            body: Some("Hi".to_string()),
            is_edited: false,
            edit_history: None,
            sent_at: Some(Utc::now()),
            delivered_at: None,
            read_at: None,
            edited_at: None,
        };
        let gql: Message = m.into();
        assert_eq!(gql.id, id);
        assert_eq!(gql.content_type, Some(ContentTypeGql::Text));
    }

    #[test]
    fn from_domain_message_reaction() {
        let r = DomainMessageReaction {
            message_id: Uuid::nil(),
            user_id: Uuid::nil(),
            emoji: "👍".to_string(),
            created_at: Utc::now(),
        };
        let gql: MessageReaction = r.into();
        assert_eq!(gql.emoji, "👍");
    }
}
