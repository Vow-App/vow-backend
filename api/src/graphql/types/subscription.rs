//! GraphQL Subscription type — every column from vow.subscriptions.

use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::Subscription as DomainSubscription;
use crate::graphql::types::{BillingCycleGql, SubscriptionStatusGql, SubscriptionTierGql};

#[derive(SimpleObject, Clone)]
pub struct Subscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tier: SubscriptionTierGql,
    pub status: SubscriptionStatusGql,
    pub billing_cycle: BillingCycleGql,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<DomainSubscription> for Subscription {
    fn from(s: DomainSubscription) -> Self {
        Subscription {
            id: s.id,
            user_id: s.user_id,
            tier: s.tier.into(),
            status: s.status.into(),
            billing_cycle: s.billing_cycle.into(),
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
        assert_eq!(gql.tier, SubscriptionTierGql::Gold);
        assert_eq!(gql.status, SubscriptionStatusGql::Activated);
        assert_eq!(gql.billing_cycle, BillingCycleGql::Monthly);
    }
}
