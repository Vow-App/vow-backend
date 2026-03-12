//! GraphQL Subscription type — every column from vow.subscriptions.

use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{BillingCycle, SubscriptionStatus, SubscriptionTier};
    use chrono::Utc;

    #[test]
    fn from_domain_subscription() {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let s = DomainSubscription {
            id,
            user_id: Uuid::nil(),
            tier: SubscriptionTier::Gold,
            status: SubscriptionStatus::Activated,
            billing_cycle: BillingCycle::Monthly,
            expires_at: now,
            created_at: now,
        };
        let gql: Subscription = s.into();
        assert_eq!(gql.id, id);
        assert_eq!(gql.tier, "gold");
        assert_eq!(gql.status, "activated");
        assert_eq!(gql.billing_cycle, "monthly");
    }
}
