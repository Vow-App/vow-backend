//! vow.users and related one-to-one tables (authentication, app_settings, daily_quotas, etc.)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::AccountStatus;

/// vow.users (create-data.sql L359-369)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub is_verified: bool,
    pub account_status: AccountStatus,
    /// Geography stored as WKT/text; PostGIS geography in DB
    pub location: Option<String>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_serde_roundtrip() {
        let u = User {
            id: Uuid::nil(),
            email: Some("a@b.com".into()),
            phone_number: None,
            is_verified: false,
            account_status: AccountStatus::Activated,
            location: None,
            is_deleted: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let j = serde_json::to_string(&u).unwrap();
        let _: User = serde_json::from_str(&j).unwrap();
    }
}
