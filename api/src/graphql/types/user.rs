//! GraphQL User type — every column from vow.users.

use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::AccountStatus;
use crate::domain::User as DomainUser;

#[derive(SimpleObject, Clone)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::AccountStatus;
    use chrono::Utc;

    #[test]
    fn from_domain_user_activated() {
        let u = DomainUser {
            id: Uuid::nil(),
            email: Some("a@b.com".into()),
            phone_number: None,
            is_verified: true,
            account_status: AccountStatus::Activated,
            location: None,
            is_deleted: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let gql: User = u.into();
        assert_eq!(gql.email.as_deref(), Some("a@b.com"));
        assert!(matches!(gql.account_status, AccountStatusGql::Activated));
    }

    #[test]
    fn from_domain_user_banned() {
        let now = Utc::now();
        let u = DomainUser {
            id: Uuid::nil(),
            email: None,
            phone_number: None,
            is_verified: false,
            account_status: AccountStatus::Banned,
            location: None,
            is_deleted: false,
            created_at: now,
            updated_at: now,
        };
        let gql: User = u.into();
        assert!(matches!(gql.account_status, AccountStatusGql::Banned));
    }

    #[test]
    fn from_domain_user_deleted() {
        let now = Utc::now();
        let u = DomainUser {
            id: Uuid::nil(),
            email: None,
            phone_number: None,
            is_verified: false,
            account_status: AccountStatus::Deleted,
            location: None,
            is_deleted: false,
            created_at: now,
            updated_at: now,
        };
        let gql: User = u.into();
        assert!(matches!(gql.account_status, AccountStatusGql::Deleted));
    }
}
