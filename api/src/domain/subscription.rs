//! vow.subscriptions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::{BillingCycle, SubscriptionStatus, SubscriptionTier};

/// vow.subscriptions (create-data.sql L587-596)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Subscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tier: SubscriptionTier,
    pub status: SubscriptionStatus,
    pub billing_cycle: BillingCycle,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscription_serde_roundtrip() {
        let s = Subscription {
            id: Uuid::nil(),
            user_id: Uuid::nil(),
            tier: SubscriptionTier::Plus,
            status: SubscriptionStatus::Activated,
            billing_cycle: BillingCycle::Monthly,
            expires_at: Utc::now(),
            created_at: Utc::now(),
        };
        let j = serde_json::to_string(&s).unwrap();
        let _: Subscription = serde_json::from_str(&j).unwrap();
    }
}
