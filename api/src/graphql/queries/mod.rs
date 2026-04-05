//! GraphQL query root — resolvers use DataLoaders (batch) or services.

pub mod match_query;
pub mod message_query;
pub mod profile_query;
pub mod user_query;

use async_graphql::dataloader::DataLoader;
use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::dataloaders::{ProfileLoader, UserLoader};
use crate::graphql::types::*;

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 50;

#[derive(Default)]
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Authenticated viewer, or null when there is no valid session.
    async fn me(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let Some(uid) = gctx.current_user_id else {
            return Ok(None);
        };
        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let u = loader.load_one(uid).await.map_err(|e| e.to_string())?;
        Ok(u.map(User::from))
    }

    async fn user(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<User>> {
        user_query::user_by_id(ctx, id).await
    }

    async fn media(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Media>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let m = gctx
            .services
            .media
            .get_media(id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(m.map(Media::from))
    }

    async fn message(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Message>> {
        message_query::message_by_id(ctx, id).await
    }

    async fn profile(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Option<Profile>> {
        profile_query::profile_by_user_id(ctx, user_id).await
    }

    #[graphql(name = "match")]
    async fn match_(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Match>> {
        match_query::match_by_id(ctx, id).await
    }

    async fn get_discovery_pagination(
        &self,
        ctx: &Context<'_>,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<DiscoveryPagination> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let viewer_id = gctx
            .current_user_id
            .ok_or_else(|| Error::new("unauthorized"))?;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let cursor = match after {
            None => None,
            Some(s) => Some(Uuid::parse_str(&s).map_err(|_| Error::new("invalid cursor"))?),
        };

        let page = gctx
            .services
            .discovery
            .get_candidates(viewer_id, lim, cursor)
            .await
            .map_err(|e| e.to_string())?;
        let candidate_ids: Vec<Uuid> = page.items.iter().map(|p| p.user_id).collect();
        let top_pick_ids = gctx
            .services
            .support
            .get_top_pick_candidate_ids_for_user(viewer_id, &candidate_ids)
            .await
            .map_err(|e| e.to_string())?;

        Ok(DiscoveryPagination {
            items: page
                .items
                .into_iter()
                .map(|p| DiscoveryCard {
                    user_id: p.user_id,
                    is_top_pick: top_pick_ids.contains(&p.user_id),
                })
                .collect(),
            has_next_page: page.has_next_page,
            end_cursor: page.end_cursor,
        })
    }

    async fn get_match_pagination(
        &self,
        ctx: &Context<'_>,
        user_id: Uuid,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<MatchPagination> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let cursor = match after {
            None => None,
            Some(s) => Some(Uuid::parse_str(&s).map_err(|_| Error::new("invalid cursor"))?),
        };
        let items = gctx
            .services
            .match_
            .get_matches_for_user(user_id, lim + 1, cursor)
            .await
            .map_err(|e| e.to_string())?;
        let has_next = items.len() as i64 > lim;
        let items = items.into_iter().take(lim as usize).collect::<Vec<_>>();
        let end_cursor = items.last().map(|m| m.id.to_string()).unwrap_or_default();
        let match_ids: Vec<Uuid> = items.iter().map(|m| m.id).collect();
        let last_by_match = gctx
            .services
            .message
            .get_last_messages_for_matches(&match_ids)
            .await
            .map_err(|e| e.to_string())?;

        let loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let mut cards = Vec::with_capacity(items.len());
        for m in items {
            let u1 = loader
                .load_one(m.user_one_id)
                .await
                .map_err(|e| e.to_string())?
                .map(User::from);
            let u2 = loader
                .load_one(m.user_two_id)
                .await
                .map_err(|e| e.to_string())?
                .map(User::from);
            let last_message = last_by_match.get(&m.id).map(|msg| LastMessage {
                id: msg.id,
                sender_id: msg.sender_id,
                body: msg.body.clone(),
                content_type: msg.content_type.map(Into::into),
                sent_at: msg.sent_at,
            });
            cards.push(MatchCard {
                id: m.id,
                match_score: m.match_score,
                is_deleted: m.is_deleted,
                created_at: m.created_at,
                updated_at: m.updated_at,
                user_one: u1,
                user_two: u2,
                last_message,
            });
        }

        Ok(MatchPagination {
            items: cards,
            has_next_page: has_next,
            end_cursor,
        })
    }

    async fn get_message_pagination(
        &self,
        ctx: &Context<'_>,
        match_id: Uuid,
        limit: Option<i32>,
        after: Option<String>,
    ) -> Result<MessagePagination> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let viewer_id = gctx.current_user_id;
        let lim = limit
            .map(|n| n.clamp(1, MAX_PAGE_SIZE as i32) as i64)
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let cursor = match after {
            None => None,
            Some(s) => Some(Uuid::parse_str(&s).map_err(|_| Error::new("invalid cursor"))?),
        };
        let items = gctx
            .services
            .message
            .get_messages_for_match(match_id, lim + 1, cursor)
            .await
            .map_err(|e| e.to_string())?;
        let has_next = items.len() as i64 > lim;
        let page_items = items.into_iter().take(lim as usize).collect::<Vec<_>>();
        let end_cursor = page_items
            .last()
            .map(|m| m.id.to_string())
            .unwrap_or_default();

        let message_ids: Vec<Uuid> = page_items.iter().map(|m| m.id).collect();
        let reactions_map = gctx
            .services
            .message
            .get_reactions_for_messages(&message_ids)
            .await
            .map_err(|e| e.to_string())?;
        let domain_match = gctx
            .services
            .match_
            .get_match(match_id)
            .await
            .map_err(|e| e.to_string())?;

        let user_loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let profile_loader = ctx
            .data::<DataLoader<ProfileLoader>>()
            .map_err(|e| e.message)?;

        let match_for_message = if let Some(m) = domain_match {
            let other_user_id = match viewer_id {
                Some(v) if v == m.user_one_id => m.user_two_id,
                Some(v) if v == m.user_two_id => m.user_one_id,
                _ => m.user_one_id,
            };
            let user = user_loader
                .load_one(other_user_id)
                .await
                .map_err(|e| e.to_string())?;
            let profile = profile_loader
                .load_one(other_user_id)
                .await
                .map_err(|e| e.to_string())?;
            let user_for_message = match (user, profile) {
                (Some(u), Some(p)) => Some(UserForMessage {
                    id: u.id,
                    is_verified: u.is_verified,
                    account_status: match u.account_status {
                        crate::domain::AccountStatus::Activated => AccountStatusGql::Activated,
                        crate::domain::AccountStatus::Banned => AccountStatusGql::Banned,
                        crate::domain::AccountStatus::Deleted => AccountStatusGql::Deleted,
                    },
                    location: u.location,
                    is_deleted: u.is_deleted,
                    full_name: p.full_name,
                }),
                _ => None,
            };
            Some(MatchForMessage {
                id: m.id,
                match_score: m.match_score,
                is_deleted: m.is_deleted,
                created_at: m.created_at,
                updated_at: m.updated_at,
                user_for_message,
            })
        } else {
            None
        };

        let items = page_items
            .into_iter()
            .map(|m| MessageCard {
                id: m.id,
                match_id: m.match_id,
                sender_id: m.sender_id,
                parent_message_id: m.parent_message_id,
                metadata: m.metadata.and_then(|v| serde_json::to_string(&v).ok()),
                content_type: m.content_type.map(Into::into),
                body: m.body,
                is_edited: m.is_edited,
                edit_history: m.edit_history.and_then(|v| serde_json::to_string(&v).ok()),
                sent_at: m.sent_at,
                delivered_at: m.delivered_at,
                read_at: m.read_at,
                edited_at: m.edited_at,
                reactions: reactions_map
                    .get(&m.id)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(MessageReaction::from)
                    .collect(),
                r#match: match_for_message.clone(),
            })
            .collect();

        Ok(MessagePagination {
            items,
            has_next_page: has_next,
            end_cursor,
        })
    }

    async fn get_profile(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Option<ProfileCard>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let user_loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let profile_loader = ctx
            .data::<DataLoader<ProfileLoader>>()
            .map_err(|e| e.message)?;

        let user = user_loader
            .load_one(user_id)
            .await
            .map_err(|e| e.to_string())?;
        let profile = profile_loader
            .load_one(user_id)
            .await
            .map_err(|e| e.to_string())?;
        let (Some(user), Some(profile)) = (user, profile) else {
            return Ok(None);
        };
        let medias = gctx
            .services
            .media
            .get_media_for_user(user_id)
            .await
            .map_err(|e| e.to_string())?;
        let active_subscription = gctx
            .services
            .subscription
            .get_active_for_user(user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Some(ProfileCard {
            user: User::from(user),
            profile: Profile::from(profile),
            medias: medias.into_iter().map(Media::from).collect(),
            active_subscription: active_subscription.map(Subscription::from),
        }))
    }

    async fn get_top_picks(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Vec<TopPickCard>> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let picks = gctx
            .services
            .support
            .get_top_picks_for_user(user_id, MAX_PAGE_SIZE)
            .await
            .map_err(|e| e.to_string())?;
        let user_loader = ctx
            .data::<DataLoader<UserLoader>>()
            .map_err(|e| e.message)?;
        let profile_loader = ctx
            .data::<DataLoader<ProfileLoader>>()
            .map_err(|e| e.message)?;
        let mut cards = Vec::new();
        for pick in picks {
            let Some(user) = user_loader
                .load_one(pick.suggested_user_id)
                .await
                .map_err(|e| e.to_string())?
            else {
                continue;
            };
            let Some(profile) = profile_loader
                .load_one(pick.suggested_user_id)
                .await
                .map_err(|e| e.to_string())?
            else {
                continue;
            };
            let medias = gctx
                .services
                .media
                .get_media_for_user(pick.suggested_user_id)
                .await
                .map_err(|e| e.to_string())?;
            let active_subscription = gctx
                .services
                .subscription
                .get_active_for_user(pick.suggested_user_id)
                .await
                .map_err(|e| e.to_string())?;
            cards.push(TopPickCard {
                user: User::from(user),
                profile: Profile::from(profile),
                medias: medias.into_iter().map(Media::from).collect(),
                active_subscription: active_subscription.map(Subscription::from),
            });
        }
        Ok(cards)
    }

    async fn get_quotas(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Quotas> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let (used, limit) = gctx
            .services
            .action
            .get_daily_quota_status(user_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Quotas {
            discovery_quotas: DiscoveryQuotas {
                likes_used_today: used as i32,
                likes_limit: limit as i32,
            },
            top_picks_quotas: TopPicksQuotas {
                likes_used_today: used as i32,
                likes_limit: limit as i32,
            },
        })
    }
}
