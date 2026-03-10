//! vow.media

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::MediaType;

/// vow.media (create-data.sql L494-506). blur_rate is NUMERIC in Postgres, decoded as Decimal.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Media {
    pub id: Uuid,
    pub user_id: Uuid,
    pub url: String,
    #[sqlx(rename = "type")]
    pub type_: MediaType,
    pub is_validated: bool,
    /// NUMERIC in Postgres; use to_f64() or try_into for f64 when needed.
    pub blur_rate: Decimal,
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
            blur_rate: Decimal::ZERO,
            position: 0,
            created_at: Utc::now(),
            updated_at: None,
        };
        let j = serde_json::to_string(&m).unwrap();
        let _: Media = serde_json::from_str(&j).unwrap();
    }
}
