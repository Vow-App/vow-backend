//! GraphQL User type — every column from vow.users.

use async_graphql::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::User as DomainUser;
use crate::domain::AccountStatus;

#[derive(SimpleObject)]
pub struct User {
    pub id: Uuid,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub is_verified: bool,
    pub account_status: AccountStatusGql,
    pub location: Option<String>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "lowercase")]
pub enum AccountStatusGql {
    Activated,
    Banned,
    Deleted,
}

impl From<DomainUser> for User {
    fn from(u: DomainUser) -> Self {
        User {
            id: u.id,
            email: u.email,
            phone_number: u.phone_number,
            is_verified: u.is_verified,
            account_status: match u.account_status {
                AccountStatus::Activated => AccountStatusGql::Activated,
                AccountStatus::Banned => AccountStatusGql::Banned,
                AccountStatus::Deleted => AccountStatusGql::Deleted,
            },
            location: u.location,
            is_deleted: u.is_deleted,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}
