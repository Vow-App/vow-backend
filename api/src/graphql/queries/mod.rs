//! GraphQL query root — resolvers call services only.

pub mod user_query;
pub mod profile_query;
pub mod match_query;
pub mod message_query;

use async_graphql::*;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::*;
use uuid::Uuid;

#[derive(Default)]
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Get user by id.
    async fn user(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<User>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let user = services.user.get_user(id).await.map_err(|e| e.to_string())?;
        Ok(user.map(User::from))
    }

    /// Get profile by user id.
    async fn profile(&self, ctx: &Context<'_>, user_id: Uuid) -> Result<Option<Profile>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let profile = services.profile.get_profile(user_id).await.map_err(|e| e.to_string())?;
        Ok(profile.map(Profile::from))
    }

    /// Get match by id.
    async fn match_(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Match>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let m = services.match_.get_match(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Match::from))
    }

    /// Get message by id.
    async fn message(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Message>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let m = services.message.get_message(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Message::from))
    }

    /// Get media by id.
    async fn media(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Media>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let m = services.media.get_media(id).await.map_err(|e| e.to_string())?;
        Ok(m.map(Media::from))
    }

    /// Get subscription by id.
    async fn subscription(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<Subscription>> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let s = services.subscription.get_subscription(id).await.map_err(|e| e.to_string())?;
        Ok(s.map(Subscription::from))
    }
}
