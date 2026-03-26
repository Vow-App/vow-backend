//! GraphQL custom page objects using items/hasNextPage/endCursor contract.

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::dataloaders::{ProfileLoader, UserLoader};
use crate::graphql::types::{
    AccountStatusGql, ContentTypeGql, Match, Media, MessageReaction, Profile, Subscription, User,
};

#[derive(SimpleObject, Clone)]
pub struct LastMessage {
    pub id: Uuid,
    pub sender_id: Uuid,
    pub body: Option<String>,
    pub content_type: Option<ContentTypeGql>,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject, Clone)]
pub struct UserForMessage {
    pub id: Uuid,
    pub is_verified: bool,
    pub account_status: AccountStatusGql,
    pub location: Option<String>,
    pub is_deleted: bool,
    pub full_name: String,
}

#[derive(SimpleObject, Clone)]
pub struct MatchForMessage {
    pub id: Uuid,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub user_for_message: Option<UserForMessage>,
}

#[derive(SimpleObject, Clone)]
pub struct MatchCard {
    pub id: Uuid,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub user_one: Option<User>,
    pub user_two: Option<User>,
    pub last_message: Option<LastMessage>,
}

impl MatchCard {
    pub fn from_match(m: Match, last_message: Option<LastMessage>) -> Self {
        Self {
            id: m.id,
            match_score: m.match_score,
            is_deleted: m.is_deleted,
            created_at: m.created_at,
            updated_at: m.updated_at,
            user_one: None,
            user_two: None,
            last_message,
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct MessageCard {
    pub id: Uuid,
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub metadata: Option<String>,
    pub content_type: Option<ContentTypeGql>,
    pub body: Option<String>,
    pub is_edited: bool,
    pub edit_history: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub read_at: Option<DateTime<Utc>>,
    pub edited_at: Option<DateTime<Utc>>,
    pub reactions: Vec<MessageReaction>,
    pub r#match: Option<MatchForMessage>,
}

#[derive(SimpleObject, Clone)]
pub struct MatchPagination {
    pub items: Vec<MatchCard>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

#[derive(SimpleObject, Clone)]
pub struct MessagePagination {
    pub items: Vec<MessageCard>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
pub struct DiscoveryCard {
    pub user_id: Uuid,
    pub is_top_pick: bool,
}

#[ComplexObject]
impl DiscoveryCard {
    async fn user(&self, ctx: &Context<'_>) -> Result<User> {
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        loader
            .load_one(self.user_id)
            .await
            .map_err(|e| e.to_string())?
            .map(User::from)
            .ok_or_else(|| Error::new("user not found"))
    }

    async fn profile(&self, ctx: &Context<'_>) -> Result<Profile> {
        let loader = ctx
            .data::<DataLoader<ProfileLoader>>()
            .map_err(|e| e.message)?;
        loader
            .load_one(self.user_id)
            .await
            .map_err(|e| e.to_string())?
            .map(Profile::from)
            .ok_or_else(|| Error::new("profile not found"))
    }

    async fn medias(&self, ctx: &Context<'_>) -> Result<Vec<Media>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let list = gctx
            .services
            .media
            .get_media_for_user(self.user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(list.into_iter().map(Media::from).collect())
    }

    async fn active_subscription(&self, ctx: &Context<'_>) -> Result<Option<Subscription>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let sub = gctx
            .services
            .subscription
            .get_active_for_user(self.user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(sub.map(Subscription::from))
    }
}

#[derive(SimpleObject, Clone)]
pub struct DiscoveryPagination {
    pub items: Vec<DiscoveryCard>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

#[derive(SimpleObject, Clone)]
pub struct ProfileCard {
    pub user: User,
    pub profile: Profile,
    pub medias: Vec<Media>,
    pub active_subscription: Option<Subscription>,
}

#[derive(SimpleObject, Clone)]
pub struct TopPickCard {
    pub user: User,
    pub profile: Profile,
    pub medias: Vec<Media>,
    pub active_subscription: Option<Subscription>,
}

#[derive(SimpleObject, Clone)]
pub struct DiscoveryQuotas {
    pub likes_used_today: i32,
    pub likes_limit: i32,
}

#[derive(SimpleObject, Clone)]
pub struct TopPicksQuotas {
    pub likes_used_today: i32,
    pub likes_limit: i32,
}

#[derive(SimpleObject, Clone)]
pub struct Quotas {
    pub discovery_quotas: DiscoveryQuotas,
    pub top_picks_quotas: TopPicksQuotas,
}
