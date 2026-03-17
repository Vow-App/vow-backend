//! GraphQL type for daily likes quota (myDailyQuota query).

use async_graphql::*;

/// Daily likes quota: used today and limit (-1 = unlimited).
#[derive(Clone, SimpleObject)]
pub struct DailyQuotaInfo {
    /// Number of like/super_like actions used today (UTC).
    pub likes_used_today: i32,
    /// Daily limit; -1 means unlimited.
    pub likes_limit: i32,
}
