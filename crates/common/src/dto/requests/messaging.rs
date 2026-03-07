use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::enums::ContentType;

#[derive(Debug, Deserialize, Validate)]
pub struct SendMessageRequest {
    pub match_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub content_type: ContentType,
    
    #[validate(length(min = 1, max = 4000))]
    pub body: Option<String>,
    
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct EditMessageRequest {
    #[validate(length(min = 1, max = 4000))]
    pub body: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ReactToMessageRequest {
    #[validate(length(min = 1, max = 10))]
    pub emoji: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct GetMessagesRequest {
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i32>,
    
    pub before: Option<Uuid>,
    pub after: Option<Uuid>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct MarkMessageReadRequest {
    pub message_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct DeleteMessageRequest {
    pub message_id: Uuid,
}
