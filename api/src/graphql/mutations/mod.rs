//! GraphQL mutation root — resolvers call services only.

use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::*;
use crate::domain::{ActionType, Origin};

#[derive(Default)]
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Create a swipe/like action (no SQL in resolver).
    async fn create_action(
        &self,
        ctx: &Context<'_>,
        actor_id: Uuid,
        target_id: Uuid,
        action_type: String,
        origin: String,
    ) -> Result<Action> {
        let services = ctx.data::<GraphQLContext>()?.services.clone();
        let current = ctx.data::<GraphQLContext>()?.current_user_id;
        if current != Some(actor_id) {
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
        let action = services
            .action
            .create_action(actor_id, target_id, at, og, None)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Action::from(action))
    }
}
