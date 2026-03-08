//! vow.actions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::{ActionType, Origin};

/// vow.actions (create-data.sql L382-393)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Action {
    pub id: Uuid,
    pub actor_id: Uuid,
    pub target_id: Uuid,
    pub action_type: ActionType,
    pub origin: Origin,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_serde_roundtrip() {
        let a = Action {
            id: Uuid::nil(),
            actor_id: Uuid::nil(),
            target_id: Uuid::nil(),
            action_type: ActionType::Like,
            origin: Origin::SwipeDeck,
            metadata: None,
            created_at: Some(Utc::now()),
        };
        let j = serde_json::to_string(&a).unwrap();
        let _: Action = serde_json::from_str(&j).unwrap();
    }
}
