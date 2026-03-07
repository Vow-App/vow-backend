use async_graphql::{Context, Result};
use std::sync::Arc;
use uuid::Uuid;

use crate::domain::models::{User, Profile, Match, Message, Media};
use crate::graphql::dataloaders::*;
use crate::graphql::types::common::*;
use crate::errors::AppError;

// Resolver utilities
pub struct ResolverUtils;

impl ResolverUtils {
    pub async fn resolve_user_opt(
        user_id: Option<Uuid>,
        user_loader: &DataLoader<UserLoader>,
    ) -> Result<Option<GraphQLUser>, AppError> {
        if let Some(id) = user_id {
            let user = user_loader.load_one(id).await?;
            Ok(Some(GraphQLUser::from(user)))
        } else {
            Ok(None)
        }
    }

    pub async fn resolve_user(
        user_id: Uuid,
        user_loader: &DataLoader<UserLoader>,
    ) -> Result<GraphQLUser, AppError> {
        let user = user_loader.load_one(user_id).await?;
        Ok(GraphQLUser::from(user))
    }

    pub async fn resolve_profile_opt(
        user_id: Option<Uuid>,
        profile_loader: &DataLoader<ProfileLoader>,
    ) -> Result<Option<GraphQLProfile>, AppError> {
        if let Some(id) = user_id {
            let profile = profile_loader.load_one(id).await?;
            Ok(Some(GraphQLProfile::from(profile)))
        } else {
            Ok(None)
        }
    }

    pub async fn resolve_profile(
        user_id: Uuid,
        profile_loader: &DataLoader<ProfileLoader>,
    ) -> Result<GraphQLProfile, AppError> {
        let profile = profile_loader.load_one(user_id).await?;
        Ok(GraphQLProfile::from(profile))
    }

    pub async fn resolve_users(
        user_ids: Vec<Uuid>,
        user_loader: &DataLoader<UserLoader>,
    ) -> Result<Vec<GraphQLUser>, AppError> {
        let users = user_loader.load_many(user_ids).await?;
        Ok(users.into_values().map(GraphQLUser::from).collect())
    }

    pub async fn resolve_profiles(
        user_ids: Vec<Uuid>,
        profile_loader: &DataLoader<ProfileLoader>,
    ) -> Result<Vec<GraphQLProfile>, AppError> {
        let profiles = profile_loader.load_many(user_ids).await?;
        Ok(profiles.into_values().map(GraphQLProfile::from).collect())
    }
}

// Field resolvers for complex types
#[async_graphql::ComplexObject]
impl GraphQLMatch {
    async fn user_one(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.user_one_id.0), user_loader).await
    }

    async fn user_two(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.user_two_id.0), user_loader).await
    }

    async fn participants(&self, ctx: &Context<'_>) -> Result<Vec<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        let user_ids = vec![self.user_one_id.0, self.user_two_id.0];
        ResolverUtils::resolve_users(user_ids, user_loader).await
    }
}

#[async_graphql::ComplexObject]
impl GraphQLMessage {
    async fn sender(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.sender_id.0), user_loader).await
    }

    async fn match_info(&self, ctx: &Context<'_>) -> Result<Option<GraphQLMatch>, AppError> {
        let match_loader = ctx.data::<DataLoader<MatchLoader>>()
            .ok_or_else(|| AppError::internal("MatchLoader not found"))?;
        
        let match_record = match_loader.load_one(self.match_id.0).await?;
        Ok(Some(GraphQLMatch::from(match_record)))
    }

    async fn parent_message(&self, ctx: &Context<'_>) -> Result<Option<GraphQLMessage>, AppError> {
        if let Some(parent_id) = self.parent_message_id {
            let message_loader = ctx.data::<DataLoader<MessageLoader>>()
                .ok_or_else(|| AppError::internal("MessageLoader not found"))?;
            
            let parent_message = message_loader.load_one(parent_id).await?;
            Ok(Some(GraphQLMessage::from(parent_message)))
        } else {
            Ok(None)
        }
    }
}

#[async_graphql::ComplexObject]
impl GraphQLProfile {
    async fn user(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.user_id.0), user_loader).await
    }

    async fn media(&self, ctx: &Context<'_>) -> Result<Vec<GraphQLMedia>, AppError> {
        let media_loader = ctx.data::<DataLoader<MediaLoader>>()
            .ok_or_else(|| AppError::internal("MediaLoader not found"))?;
        
        let media_items = media_loader.load_one(self.user_id.0).await?;
        Ok(media_items.into_iter().map(GraphQLMedia::from).collect())
    }
}

#[async_graphql::ComplexObject]
impl GraphQLAction {
    async fn actor(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.actor_id.0), user_loader).await
    }

    async fn target(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.target_id.0), user_loader).await
    }
}

#[async_graphql::ComplexObject]
impl GraphQLTopPick {
    async fn user(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.user_id.0), user_loader).await
    }

    async fn suggested_user(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, AppError> {
        let user_loader = ctx.data::<DataLoader<UserLoader>>()
            .ok_or_else(|| AppError::internal("UserLoader not found"))?;
        
        ResolverUtils::resolve_user_opt(Some(self.suggested_user_id.0), user_loader).await
    }
}
