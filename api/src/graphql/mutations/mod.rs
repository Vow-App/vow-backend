//! GraphQL mutation root — resolvers call services only.

use async_graphql::*;
use uuid::Uuid;

use crate::domain::{ActionType, Origin};
use crate::graphql::context::GraphQLContext;
use crate::graphql::inputs::*;
use crate::graphql::types::*;

#[derive(Default)]
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Create or update profile for the current user.
    async fn upsert_profile(&self, ctx: &Context<'_>, profile: ProfileInput) -> Result<Profile> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let domain_profile = profile.to_domain_profile(current).map_err(Error::from)?;
        let updated = gctx
            .services
            .profile
            .upsert_profile(domain_profile)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Profile::from(updated))
    }

    /// Send a message in a match.
    async fn send_message(&self, ctx: &Context<'_>, input: SendMessageInput) -> Result<Message> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        if gctx.current_user_id != Some(input.sender_id) {
            return Err("unauthorized".into());
        }
        let content_type = input
            .content_type
            .as_ref()
            .and_then(|s| crate::graphql::inputs::parse_content_type(s));
        let msg = gctx
            .services
            .message
            .send_message(
                input.match_id,
                input.sender_id,
                input.parent_message_id,
                content_type,
                input.body,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(Message::from(msg))
    }

    /// Edit a message (append to edit_history).
    async fn edit_message(&self, ctx: &Context<'_>, input: EditMessageInput) -> Result<Message> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        if gctx.current_user_id != Some(input.sender_id) {
            return Err("unauthorized".into());
        }
        let msg = gctx
            .services
            .message
            .edit_message(input.message_id, input.sender_id, input.new_body)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Message::from(msg))
    }

    /// Add a reaction to a message.
    async fn add_reaction(&self, ctx: &Context<'_>, input: AddReactionInput) -> Result<MessageReaction> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        if gctx.current_user_id != Some(input.user_id) {
            return Err("unauthorized".into());
        }
        let reaction = gctx
            .services
            .message
            .add_reaction(input.message_id, input.user_id, input.emoji)
            .await
            .map_err(|e| e.to_string())?;
        Ok(MessageReaction::from(reaction))
    }

    /// Add media to a user profile.
    async fn add_media(&self, ctx: &Context<'_>, input: AddMediaInput) -> Result<Media> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        if gctx.current_user_id != Some(input.user_id) {
            return Err("unauthorized".into());
        }
        let media_type = crate::graphql::inputs::parse_media_type(&input.media_type)
            .ok_or_else(|| Error::from("invalid media_type"))?;
        let media = gctx
            .services
            .media
            .add_media(
                input.user_id,
                input.url,
                media_type,
                input.blur_rate.unwrap_or(0.0),
                input.position.unwrap_or(0),
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(Media::from(media))
    }

    /// Create a match between two users.
    async fn create_match(&self, ctx: &Context<'_>, input: CreateMatchInput) -> Result<Match> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let score = input.match_score.unwrap_or(0.0);
        let m = gctx
            .services
            .match_
            .create_match(input.user_one_id, input.user_two_id, score)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Match::from(m))
    }

    /// Create a swipe/like action.
    async fn create_action(
        &self,
        ctx: &Context<'_>,
        actor_id: Uuid,
        target_id: Uuid,
        action_type: String,
        origin: String,
    ) -> Result<Action> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        if gctx.current_user_id != Some(actor_id) {
            return Err("unauthorized".into());
        }
        let at = match action_type.to_lowercase().as_str() {
            "like" => ActionType::Like,
            "pass" => ActionType::Pass,
            "super_like" => ActionType::SuperLike,
            "super_message" => ActionType::SuperMessage,
            "revert" => ActionType::Revert,
            "delete" => ActionType::Delete,
            "report" => ActionType::Report,
            "block" => ActionType::Block,
            _ => return Err("invalid action_type".into()),
        };
        let og = match origin.to_lowercase().as_str() {
            "swipe_deck" => Origin::SwipeDeck,
            "explore" => Origin::Explore,
            "top_picks" => Origin::TopPicks,
            _ => return Err("invalid origin".into()),
        };
        let action = gctx
            .services
            .action
            .create_action(actor_id, target_id, at, og, None)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Action::from(action))
    }
}
