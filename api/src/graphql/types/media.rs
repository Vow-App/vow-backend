//! GraphQL Media type — every column from vow.media.

use async_graphql::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::Media as DomainMedia;

#[derive(SimpleObject)]
pub struct Media {
    pub id: Uuid,
    pub user_id: Uuid,
    pub url: String,
    #[graphql(name = "type")]
    pub type_: String,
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
            type_: format!("{:?}", m.type_).to_lowercase(),
            is_validated: m.is_validated,
            blur_rate: blur_rate_f64,
            position: m.position,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}
