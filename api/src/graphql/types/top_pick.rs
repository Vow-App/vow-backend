//! GraphQL TopPick type — vow.top_picks (suggested users for a user).

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::TopPick as DomainTopPick;
use crate::graphql::dataloaders::UserLoader;
use crate::graphql::types::User;

#[derive(Clone)]
pub struct TopPick {
    pub user_id: Uuid,
    pub suggested_user_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
}

#[async_graphql::Object]
impl TopPick {
    async fn user_id(&self) -> Uuid {
        self.user_id
    }

    async fn suggested_user_id(&self) -> Uuid {
        self.suggested_user_id
    }

    async fn created_at(&self) -> Option<DateTime<Utc>> {
        self.created_at
    }

    /// Resolve suggested user via UserLoader.
    async fn suggested_user(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let user = loader
            .load_one(self.suggested_user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(user.map(User::from))
    }
}

impl From<DomainTopPick> for TopPick {
    fn from(t: DomainTopPick) -> Self {
        TopPick {
            user_id: t.user_id,
            suggested_user_id: t.suggested_user_id,
            created_at: t.created_at,
        }
    }
}
