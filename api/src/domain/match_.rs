//! vow.matches

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// vow.matches (create-data.sql L482-492)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Match {
    pub id: Uuid,
    pub user_one_id: Uuid,
    pub user_two_id: Uuid,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_serde_roundtrip() {
        let m = Match {
            id: Uuid::nil(),
            user_one_id: Uuid::nil(),
            user_two_id: Uuid::nil(),
            match_score: 0.85,
            is_deleted: false,
            created_at: Utc::now(),
            updated_at: None,
        };
        let j = serde_json::to_string(&m).unwrap();
        let _: Match = serde_json::from_str(&j).unwrap();
    }
}
