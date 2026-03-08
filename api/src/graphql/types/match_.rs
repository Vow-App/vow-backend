//! GraphQL Match type — every column from vow.matches.

use async_graphql::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::Match as DomainMatch;

#[derive(SimpleObject)]
pub struct Match {
    pub id: Uuid,
    pub user_one_id: Uuid,
    pub user_two_id: Uuid,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<DomainMatch> for Match {
    fn from(m: DomainMatch) -> Self {
        Match {
            id: m.id,
            user_one_id: m.user_one_id,
            user_two_id: m.user_two_id,
            match_score: m.match_score,
            is_deleted: m.is_deleted,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}
