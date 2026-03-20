//! GraphQL query root — resolvers use DataLoaders (batch) or services.

pub mod match_query;
pub mod message_query;
pub mod profile_query;
pub mod user_query;

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::dataloaders::{
    MatchLoader, MediaLoader, MessageLoader, ProfileLoader, SubscriptionLoader, UserLoader,
};
use crate::graphql::types::*;

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 50;

#[derive(Default)]
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Daily likes quota for the current user (used today, limit). Null if not authenticated.
    async fn my_daily_quota(&self, ctx: &Context<'_>) -> Result<Option<DailyQuotaInfo>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let user_id = match gctx.current_user_id {
            Some(id) => id,
            None => return Ok(None),
        };
        let (used, limit) = gctx
            .services
            .action
            .get_daily_quota_status(user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Some(DailyQuotaInfo {
            likes_used_today: used as i32,
            likes_limit: limit as i32,
        }))
    }

    /// Current authenticated user (from JWT). Null if not authenticated.
    async fn me(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let user_id = match gctx.current_user_id {
            Some(id) => id,
            None => return Ok(None),
        };
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let user = loader.load_one(user_id).await.map_err(|e| e.to_string())?;
        Ok(user.map(User::from))
    }

    /// Get user by id (via helper; keeps logic centralized).
    async fn user(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<User>> {
        crate::graphql::queries::user_query::user_by_id(ctx, id).await
    }

    /// Get profile by user id (via ProfileLoader).
    async fn profile(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Option<Profile>> {
        let loader = ctx
            .data::<DataLoader<ProfileLoader>>()
            .map_err(|e| e.message)?;
        let profile = loader.load_one(user_id).await.map_err(|e| e.to_string())?;
        Ok(profile.map(Profile::from))
    }

    /// Get match by id (via MatchLoader).
    async fn match_(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Match>> {
        let loader = ctx
            .data::<DataLoader<MatchLoader>>()
            .map_err(|e| e.message)?;
        let m = loader.load_one(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Match::from))
    }

    /// Get message by id (via MessageLoader).
    async fn message(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Message>> {
        let loader = ctx
            .data::<DataLoader<MessageLoader>>()
            .map_err(|e| e.message)?;
        let m = loader.load_one(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Message::from))
    }

    /// List matches for a user with custom page object.
    async fn matches_for_user(
        &self,
        ctx: &Context<'_>,
        user_id: Uuid,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<MatchPage> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let cursor = match after {
            None => None,
            Some(s) => Some(
                Uuid::parse_str(&s)
                    .map_err(|_| async_graphql::Error::new("invalid cursor"))?,
            ),
        };
        let items = gctx
            .services
            .match_
            .get_matches_for_user(user_id, lim + 1, cursor)
            .await
            .map_err(|e| e.to_string())?;
        let has_next = items.len() as i64 > lim;
        let page_items: Vec<Match> = items
            .into_iter()
            .take(lim as usize)
            .map(Match::from)
            .collect();
        let end_cursor = page_items
            .last()
            .map(|m| m.id.to_string())
            .unwrap_or_default();
        Ok(MatchPage {
            items: page_items,
            has_next_page: has_next,
            end_cursor,
        })
    }

    /// List messages for a match with custom page object.
    async fn messages_for_match(
        &self,
        ctx: &Context<'_>,
        match_id: Uuid,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<MessagePage> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let cursor = match after {
            None => None,
            Some(s) => Some(
                Uuid::parse_str(&s)
                    .map_err(|_| async_graphql::Error::new("invalid cursor"))?,
            ),
        };
        let items = gctx
            .services
            .message
            .get_messages_for_match(match_id, lim + 1, cursor)
            .await
            .map_err(|e| e.to_string())?;
        let has_next = items.len() as i64 > lim;
        let page_items: Vec<Message> = items
            .into_iter()
            .take(lim as usize)
            .map(Message::from)
            .collect();
        let end_cursor = page_items
            .last()
            .map(|m| m.id.to_string())
            .unwrap_or_default();
        Ok(MessagePage {
            items: page_items,
            has_next_page: has_next,
            end_cursor,
        })
    }

    /// Get media by id (via MediaLoader).
    async fn media(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Media>> {
        let loader = ctx
            .data::<DataLoader<MediaLoader>>()
            .map_err(|e| e.message)?;
        let m = loader.load_one(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Media::from))
    }

    /// Get subscription by id (via SubscriptionLoader).
    async fn subscription(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Subscription>> {
        let loader = ctx
            .data::<DataLoader<SubscriptionLoader>>()
            .map_err(|e| e.message)?;
        let s = loader.load_one(id).await.map_err(|e| e.to_string())?;
        Ok(s.map(Subscription::from))
    }

    /// Get action by id.
    async fn action(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Action>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let a = gctx
            .services
            .action
            .get_action(id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(a.map(Action::from))
    }

    /// List media for a user (profile media).
    async fn media_for_user(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Vec<Media>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let list = gctx
            .services
            .media
            .get_media_for_user(user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(list.into_iter().map(Media::from).collect())
    }

    /// Active subscription for a user (if any).
    async fn active_subscription_for_user(
        &self,
        ctx: &Context<'_>,
        user_id: Uuid,
    ) -> Result<Option<Subscription>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let sub = gctx
            .services
            .subscription
            .get_active_for_user(user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(sub.map(Subscription::from))
    }

    /// Top picks page for a user using items/hasNextPage/endCursor.
    async fn top_picks_for_user(
        &self,
        ctx: &Context<'_>,
        user_id: Uuid,
        limit: Option<i32>,
    ) -> Result<TopPickPage> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let list = gctx
            .services
            .support
            .get_top_picks_for_user(user_id, lim + 1)
            .await
            .map_err(|e| e.to_string())?;
        let has_next = list.len() as i64 > lim;
        let items: Vec<TopPick> = list.into_iter().take(lim as usize).map(TopPick::from).collect();
        let end_cursor = items
            .last()
            .map(|tp| tp.suggested_user_id.to_string())
            .unwrap_or_default();
        Ok(TopPickPage {
            items,
            has_next_page: has_next,
            end_cursor,
        })
    }

    /// Swipe deck discovery candidates for the current authenticated user.
    ///
    /// Pagination contract (front):
    /// - `items`: list of profiles
    /// - `hasNextPage`: whether there is a next page
    /// - `endCursor`: cursor to send back in `after` (candidate `userId`)
    async fn discovery_candidates(
        &self,
        ctx: &Context<'_>,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<DiscoveryPage> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let user_id = gctx
            .current_user_id
            .ok_or_else(|| "unauthorized".to_string())?;

        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);

        let cursor = match after {
            None => None,
            Some(s) => Some(
                Uuid::parse_str(&s)
                    .map_err(|_| async_graphql::Error::new("invalid cursor"))?,
            ),
        };

        let page = gctx
            .services
            .discovery
            .get_candidates(user_id, lim, cursor)
            .await
            .map_err(|e| e.to_string())?;

        Ok(DiscoveryPage {
            items: page.items.into_iter().map(Profile::from).collect(),
            has_next_page: page.has_next_page,
            end_cursor: page.end_cursor,
        })
    }
}
