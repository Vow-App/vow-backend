//! GraphQL Media type — every column from vow.media.

use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::Media as DomainMedia;
use crate::graphql::types::MediaTypeGql;

#[derive(SimpleObject, Clone)]
pub struct Media {
    pub id: Uuid,
    pub user_id: Uuid,
    pub url: String,
    #[graphql(name = "type")]
    pub type_: MediaTypeGql,
    pub is_validated: bool,
    pub blur_rate: f64,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<DomainMedia> for Media {
    fn from(m: DomainMedia) -> Self {
        let blur_rate_f64: f64 = m.blur_rate.try_into().unwrap_or(0.0);
        Media {
            id: m.id,
            user_id: m.user_id,
            url: m.url,
            type_: m.type_.into(),
            is_validated: m.is_validated,
            blur_rate: blur_rate_f64,
            position: m.position,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::MediaType;
    use chrono::Utc;
    use rust_decimal::Decimal;

    #[test]
    fn from_domain_media() {
        let id = Uuid::new_v4();
        let m = DomainMedia {
            id,
            user_id: Uuid::nil(),
            url: "https://example.com/pic.jpg".to_string(),
            type_: MediaType::Picture,
            is_validated: true,
            blur_rate: Decimal::ZERO,
            position: 1,
            created_at: Utc::now(),
            updated_at: None,
        };
        let gql: Media = m.into();
        assert_eq!(gql.id, id);
        assert_eq!(gql.type_, MediaTypeGql::Picture);
        assert!(gql.is_validated);
    }
}
