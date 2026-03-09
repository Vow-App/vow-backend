//! GraphQL Subscription type — every column from vow.subscriptions.

use async_graphql::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::Subscription as DomainSubscription;

#[derive(SimpleObject)]
pub struct Subscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tier: String,
    pub status: String,
    pub billing_cycle: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<DomainSubscription> for Subscription {
    fn from(s: DomainSubscription) -> Self {
        Subscription {
            id: s.id,
            user_id: s.user_id,
            tier: format!("{:?}", s.tier).to_lowercase(),
            status: format!("{:?}", s.status).to_lowercase(),
            billing_cycle: format!("{:?}", s.billing_cycle).to_lowercase(),
            expires_at: s.expires_at,
            created_at: s.created_at,
        }
    }
}
