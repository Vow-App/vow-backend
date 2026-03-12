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
    async fn add_reaction(
        &self,
        ctx: &Context<'_>,
        input: AddReactionInput,
    ) -> Result<MessageReaction> {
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

    /// Update the current user's email.
    async fn update_my_email(&self, ctx: &Context<'_>, new_email: String) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let u = gctx
            .services
            .user
            .update_email(current, new_email)
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Update the current user's phone number.
    async fn update_my_phone_number(
        &self,
        ctx: &Context<'_>,
        new_phone_number: String,
    ) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let u = gctx
            .services
            .user
            .update_phone_number(current, new_phone_number)
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Update the current user's location (WGS84 lat/lon).
    async fn update_my_location(&self, ctx: &Context<'_>, lat: f64, lon: f64) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        // Store as SRID=4326 geography WKT.
        let wkt = format!("SRID=4326;POINT({} {})", lon, lat);
        let u = gctx
            .services
            .user
            .update_location(current, Some(wkt))
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Clear the current user's email (set to NULL).
    async fn clear_my_email(&self, ctx: &Context<'_>) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let u = gctx
            .services
            .user
            .clear_email(current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Clear the current user's phone number (set to NULL).
    async fn clear_my_phone_number(&self, ctx: &Context<'_>) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let u = gctx
            .services
            .user
            .clear_phone_number(current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Clear the current user's location (set to NULL).
    async fn clear_my_location(&self, ctx: &Context<'_>) -> Result<User> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let u = gctx
            .services
            .user
            .clear_location(current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(User::from(u))
    }

    /// Delete current user's profile.
    async fn delete_profile(&self, ctx: &Context<'_>) -> Result<Profile> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .profile
            .delete_profile(current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Profile::from(deleted))
    }

    /// Delete a message (only sender can delete).
    async fn delete_message(&self, ctx: &Context<'_>, message_id: Uuid) -> Result<Message> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .message
            .delete_message(message_id, current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Message::from(deleted))
    }

    /// Delete a media (only owner can delete).
    async fn delete_media(&self, ctx: &Context<'_>, media_id: Uuid) -> Result<Media> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .media
            .delete_media(media_id, current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Media::from(deleted))
    }

    /// Soft delete a match (one of the participants).
    async fn delete_match(&self, ctx: &Context<'_>, match_id: Uuid) -> Result<Match> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .match_
            .soft_delete_match(match_id, current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Match::from(deleted))
    }

    /// Delete a subscription (only owner can delete).
    async fn delete_subscription(&self, ctx: &Context<'_>, id: Uuid) -> Result<Subscription> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .subscription
            .delete_subscription(id, current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Subscription::from(deleted))
    }

    /// Delete an action (only actor can delete).
    async fn delete_action(&self, ctx: &Context<'_>, id: Uuid) -> Result<Action> {
        let gctx = ctx.data::<GraphQLContext>().map_err(|e| e.message)?;
        let current = gctx.current_user_id.ok_or("unauthorized")?;
        let deleted = gctx
            .services
            .action
            .delete_action(id, current)
            .await
            .map_err(|e| e.to_string())?;
        Ok(Action::from(deleted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_graphql::{EmptySubscription, Request, Schema};
    use sqlx::PgPool;

    use crate::graphql::context::GraphQLContext;
    use crate::graphql::router::make_services;

    fn test_schema() -> Schema<crate::graphql::queries::QueryRoot, MutationRoot, EmptySubscription>
    {
        Schema::build(
            crate::graphql::queries::QueryRoot,
            MutationRoot::default(),
            EmptySubscription,
        )
        .finish()
    }

    fn test_context(current_user_id: Option<Uuid>) -> GraphQLContext {
        let pool = PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let services = make_services(pool);
        GraphQLContext {
            request_id: "req".to_string(),
            trace_id: "trace".to_string(),
            current_user_id,
            services,
        }
    }

    #[tokio::test]
    async fn upsert_profile_unauthorized_when_no_user() {
        let schema = test_schema();
        let ctx = test_context(None);

        let mutation = r#"
            mutation {
              upsertProfile(profile: {
                fullName: "Alice",
                bio: "Hi",
                birthDate: "1990-01-01",
                gender: "female",
                city: "Paris",
                country: "FR",
                height: 165,
                jobTitle: "Dev",
                company: null,
                school: null,
                educationLevel: "bachelor"
              }) {
                fullName
              }
            }
        "#;

        let resp = schema
            .execute(Request::new(mutation).data(ctx))
            .await;
        assert!(!resp.errors.is_empty());
        assert!(resp.errors[0].message.contains("unauthorized"));
    }

    #[tokio::test]
    async fn send_message_unauthorized_when_sender_mismatch() {
        let schema = test_schema();
        let current_user = Uuid::new_v4();
        let ctx = test_context(Some(current_user));

        let mutation = format!(
            r#"
            mutation {{
              sendMessage(input: {{
                matchId: "{}",
                senderId: "{}",
                parentMessageId: null,
                contentType: "text",
                body: "hello"
              }}) {{
                id
              }}
            }}
        "#,
            Uuid::new_v4(),
            Uuid::new_v4() // different from current_user
        );

        let resp = schema
            .execute(Request::new(mutation).data(ctx))
            .await;
        assert!(!resp.errors.is_empty());
        assert!(resp.errors[0].message.contains("unauthorized"));
    }

    #[tokio::test]
    async fn add_media_invalid_media_type_errors_before_service() {
        let schema = test_schema();
        let current_user = Uuid::new_v4();
        let ctx = test_context(Some(current_user));

        let mutation = format!(
            r#"
            mutation {{
              addMedia(input: {{
                userId: "{}",
                url: "https://example.com/x",
                mediaType: "invalid_type",
                blurRate: 0.5,
                position: 1
              }}) {{
                id
              }}
            }}
        "#,
            current_user
        );

        let resp = schema
            .execute(Request::new(mutation).data(ctx))
            .await;
        assert!(!resp.errors.is_empty());
        assert!(resp.errors[0].message.contains("invalid media_type"));
    }

    #[tokio::test]
    async fn create_action_invalid_action_type_and_origin() {
        let schema = test_schema();
        let current_user = Uuid::new_v4();
        let ctx = test_context(Some(current_user));

        // Invalid action_type
        let mutation_invalid_action = format!(
            r#"
            mutation {{
              createAction(
                actorId: "{}",
                targetId: "{}",
                actionType: "unknown",
                origin: "swipe_deck"
              ) {{
                id
              }}
            }}
        "#,
            current_user,
            Uuid::new_v4()
        );
        let resp = schema
            .execute(Request::new(mutation_invalid_action).data(ctx.clone()))
            .await;
        assert!(!resp.errors.is_empty());
        assert!(resp.errors[0].message.contains("invalid action_type"));

        // Invalid origin
        let mutation_invalid_origin = format!(
            r#"
            mutation {{
              createAction(
                actorId: "{}",
                targetId: "{}",
                actionType: "like",
                origin: "unknown"
              ) {{
                id
              }}
            }}
        "#,
            current_user,
            Uuid::new_v4()
        );
        let resp = schema
            .execute(Request::new(mutation_invalid_origin).data(test_context(Some(current_user))))
            .await;
        assert!(!resp.errors.is_empty());
        assert!(resp.errors[0].message.contains("invalid origin"));
    }
}
