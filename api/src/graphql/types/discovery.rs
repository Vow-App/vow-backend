//! GraphQL types for discovery/swipe deck pagination.

use async_graphql::*;

use crate::graphql::types::Profile;

#[derive(SimpleObject)]
pub struct DiscoveryPage {
    pub items: Vec<Profile>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

