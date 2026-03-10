//! GraphQL Match type — every column from vow.matches + user_one/user_two via UserLoader.

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::Match as DomainMatch;
use crate::graphql::dataloaders::UserLoader;
use crate::graphql::types::User;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Match {
    pub id: Uuid,
    pub user_one_id: Uuid,
    pub user_two_id: Uuid,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[ComplexObject]
impl Match {
    async fn user_one(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let user = loader
            .load_one(self.user_one_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(user.map(User::from))
    }

    async fn user_two(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let user = loader
            .load_one(self.user_two_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(user.map(User::from))
    }
}

impl From<DomainMatch> for Match {
    fn from(m: DomainMatch) -> Self {
        Match {
            id: m.id,
            user_one_id: m.user_one_id,
            user_two_id: m.user_two_id,
            match_score: m.match_score,
            is_deleted: m.is_deleted,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}
