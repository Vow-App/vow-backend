//! vow.media

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::MediaType;

/// vow.media (create-data.sql L494-506)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Media {
    pub id: Uuid,
    pub user_id: Uuid,
    pub url: String,
    #[sqlx(rename = "type")]
    pub type_: MediaType,
    pub is_validated: bool,
    /// numeric in Postgres; stored as f64 for simplicity
    pub blur_rate: f64,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_serde_roundtrip() {
        let m = Media {
            id: Uuid::nil(),
            user_id: Uuid::nil(),
            url: "https://example.com/1.jpg".into(),
            type_: MediaType::Picture,
            is_validated: false,
            blur_rate: 0.0,
            position: 0,
            created_at: Utc::now(),
            updated_at: None,
        };
        let j = serde_json::to_string(&m).unwrap();
        let _: Media = serde_json::from_str(&j).unwrap();
    }
}
