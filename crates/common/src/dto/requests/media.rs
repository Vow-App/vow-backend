use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::enums::MediaType;

#[derive(Debug, Deserialize, Validate)]
pub struct UploadMediaRequest {
    pub r#type: MediaType,
    
    #[validate(range(min = 0, max = 10))]
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateMediaRequest {
    #[validate(range(min = 0, max = 10))]
    pub position: Option<i32>,
    
    pub is_validated: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct DeleteMediaRequest {
    pub media_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ReorderMediaRequest {
    #[validate(length(min = 1, max = 10))]
    pub media_ids: Vec<Uuid>,
}
