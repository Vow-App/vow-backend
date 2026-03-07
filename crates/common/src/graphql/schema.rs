use async_graphql::{MergedObject, Schema, SchemaBuilder};
use uuid::Uuid;

use crate::graphql::queries::*;
use crate::graphql::mutations::*;
use crate::graphql::subscriptions::*;
use crate::graphql::context::GraphQLContext;
use crate::errors::AppError;

// Root Query type
#[derive(MergedObject, Default)]
pub struct Query(
    UserQuery,
    ProfileQuery,
    MatchingQuery,
    MessagingQuery,
    InteractionQuery,
    MediaQuery,
    SubscriptionQuery,
);

// Root Mutation type
#[derive(MergedObject, Default)]
pub struct Mutation(
    UserMutation,
    ProfileMutation,
    MatchingMutation,
    MessagingMutation,
    InteractionMutation,
    MediaMutation,
    SubscriptionMutation,
);

// Root Subscription type
#[derive(MergedObject, Default)]
pub struct Subscription(
    MessageSubscription,
    MatchSubscription,
    TypingSubscription,
    NotificationSubscription,
);

// Error handling
pub type AppSchema = Schema<Query, Mutation, Subscription>;

pub fn create_schema() -> Result<AppSchema, AppError> {
    let schema = Schema::build(
        Query::default(),
        Mutation::default(),
        Subscription::default(),
    )
    .data(GraphQLContext::new(
        sqlx::PgPool::connect(&std::env::var("DATABASE_URL")
            .map_err(|_| AppError::internal("DATABASE_URL not set"))?
        ).await
        .map_err(|e| AppError::internal(format!("Database connection failed: {}", e)))?
    ))
    .limit_complexity(1000) // Limit query complexity
    .limit_depth(10) // Limit query depth
    .enable_federation() // Enable federation if needed
    .finish();

    Ok(schema)
}

// Schema with context
pub fn create_schema_with_context(context: GraphQLContext) -> Result<AppSchema, AppError> {
    let schema = Schema::build(
        Query::default(),
        Mutation::default(),
        Subscription::default(),
    )
    .data(context)
    .limit_complexity(1000)
    .limit_depth(10)
    .enable_federation()
    .finish();

    Ok(schema)
}

// Schema builder for testing
pub fn build_schema() -> SchemaBuilder<Query, Mutation, Subscription> {
    Schema::build(
        Query::default(),
        Mutation::default(),
        Subscription::default(),
    )
    .limit_complexity(1000)
    .limit_depth(10)
    .enable_federation()
}
