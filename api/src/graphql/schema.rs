//! GraphQL schema with depth/complexity limits and DataLoaders.

use async_graphql::dataloader::DataLoader;
use async_graphql::{EmptySubscription, Schema};

use crate::graphql::context::Services;
use crate::graphql::dataloaders::{
    MatchLoader, MediaLoader, MessageLoader, ProfileLoader, ReactionsLoader, SubscriptionLoader,
    UserLoader,
};
use crate::graphql::mutations::MutationRoot;
use crate::graphql::queries::QueryRoot;

pub type ApiSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub fn build_schema(services: Services) -> ApiSchema {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(DataLoader::new(
            UserLoader::new(services.user.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            ProfileLoader::new(services.profile.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MatchLoader::new(services.match_.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MessageLoader::new(services.message.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            ReactionsLoader::new(services.message.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MediaLoader::new(services.media.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            SubscriptionLoader::new(services.subscription.clone()),
            tokio::spawn,
        ))
        .limit_depth(20)
        .limit_complexity(2000)
        .finish()
}
