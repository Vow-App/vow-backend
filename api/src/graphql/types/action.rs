//! GraphQL Action type — every column from vow.actions.

use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::Action as DomainAction;
use crate::graphql::types::{ActionOriginGql, ActionTypeGql};

#[derive(SimpleObject)]
pub struct Action {
    pub id: Uuid,
    pub actor_id: Uuid,
    pub target_id: Uuid,
    pub action_type: ActionTypeGql,
    pub origin: ActionOriginGql,
    pub metadata: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

impl From<DomainAction> for Action {
    fn from(a: DomainAction) -> Self {
        Action {
            id: a.id,
            actor_id: a.actor_id,
            target_id: a.target_id,
            action_type: match a.action_type {
                crate::domain::ActionType::Like => ActionTypeGql::Like,
                crate::domain::ActionType::Pass => ActionTypeGql::Pass,
                crate::domain::ActionType::SuperLike => ActionTypeGql::SuperLike,
                crate::domain::ActionType::SuperMessage => ActionTypeGql::SuperMessage,
                crate::domain::ActionType::Revert => ActionTypeGql::Revert,
                crate::domain::ActionType::Delete => ActionTypeGql::Delete,
                crate::domain::ActionType::Report => ActionTypeGql::Report,
                crate::domain::ActionType::Block => ActionTypeGql::Block,
            },
            origin: match a.origin {
                crate::domain::Origin::SwipeDeck => ActionOriginGql::SwipeDeck,
                crate::domain::Origin::Explore => ActionOriginGql::Explore,
                crate::domain::Origin::TopPicks => ActionOriginGql::TopPicks,
            },
            metadata: a.metadata.and_then(|v| serde_json::to_string(&v).ok()),
            created_at: a.created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActionType, Origin};
    use chrono::Utc;

    #[test]
    fn from_domain_action() {
        let id = Uuid::new_v4();
        let a = DomainAction {
            id,
            actor_id: Uuid::nil(),
            target_id: Uuid::nil(),
            action_type: ActionType::Like,
            origin: Origin::SwipeDeck,
            metadata: None,
            created_at: Some(Utc::now()),
        };
        let gql: Action = a.into();
        assert_eq!(gql.id, id);
        assert_eq!(gql.action_type, ActionTypeGql::Like);
        assert_eq!(gql.origin, ActionOriginGql::SwipeDeck);
    }
}
