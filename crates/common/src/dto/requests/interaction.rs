use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::enums::{ActionType, Origin};

#[derive(Debug, Deserialize, Validate)]
pub struct SwipeRequest {
    pub target_id: Uuid,
    pub action_type: ActionType,
    pub origin: Origin,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ReportUserRequest {
    pub target_id: Uuid,
    #[validate(length(min = 1, max = 500))]
    pub reason: String,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BlockUserRequest {
    pub target_id: Uuid,
    #[validate(length(min = 1, max = 500))]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RevertActionRequest {
    pub action_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct GetTopPicksRequest {
    #[validate(range(min = 1, max = 50))]
    pub limit: Option<i32>,
    
    #[validate(range(min = 0))]
    pub offset: Option<i32>,
}
