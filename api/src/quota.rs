//! Daily likes quota limits by subscription tier.

use crate::domain::SubscriptionTier;

/// Sentinel for "unlimited" daily likes (no quota check).
pub const UNLIMITED: i64 = -1;

/// Daily likes limit for free users (no active subscription).
pub const FREE_DAILY_LIKES_LIMIT: i64 = 10;

/// Daily likes limit for Plus tier.
pub const PLUS_DAILY_LIKES_LIMIT: i64 = 50;

/// Daily likes limit for Gold tier.
pub const GOLD_DAILY_LIKES_LIMIT: i64 = 100;

/// Returns the daily likes limit for the given tier.
/// `None` = no active subscription = free tier.
/// Returns [UNLIMITED] for Platinum (no quota enforcement).
pub fn daily_likes_limit(tier: Option<SubscriptionTier>) -> i64 {
    match tier {
        None => FREE_DAILY_LIKES_LIMIT,
        Some(SubscriptionTier::Plus) => PLUS_DAILY_LIKES_LIMIT,
        Some(SubscriptionTier::Gold) => GOLD_DAILY_LIKES_LIMIT,
        Some(SubscriptionTier::Platinum) => UNLIMITED,
    }
}
