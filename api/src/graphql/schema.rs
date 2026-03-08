//! GraphQL schema with depth and complexity limits.

use async_graphql::{EmptySubscription, Schema};

use crate::graphql::queries::QueryRoot;
use crate::graphql::mutations::MutationRoot;

pub type ApiSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub fn build_schema() -> ApiSchema {
    Schema::build(QueryRoot::default(), MutationRoot::default(), EmptySubscription)
        .limit_depth(10)
        .limit_complexity(2000)
        .finish()
}
