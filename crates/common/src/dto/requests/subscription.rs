use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::enums::{BillingCycle, SubscriptionTier};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateSubscriptionRequest {
    pub tier: SubscriptionTier,
    pub billing_cycle: BillingCycle,
    
    #[validate(length(min = 1))]
    pub payment_method_id: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateSubscriptionRequest {
    pub tier: Option<SubscriptionTier>,
    pub billing_cycle: Option<BillingCycle>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CancelSubscriptionRequest {
    #[validate(length(min = 1, max = 500))]
    pub reason: Option<String>,
    pub immediate: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ResumeSubscriptionRequest {
    pub subscription_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct GetSubscriptionHistoryRequest {
    #[validate(range(min = 1, max = 50))]
    pub limit: Option<i32>,
    
    #[validate(range(min = 0))]
    pub offset: Option<i32>,
}
