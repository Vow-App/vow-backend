//! GraphQL custom page objects using items/hasNextPage/endCursor contract.

use async_graphql::*;

use crate::graphql::types::{Match, Message, TopPick};

#[derive(SimpleObject)]
pub struct MatchPage {
    pub items: Vec<Match>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

#[derive(SimpleObject)]
pub struct MessagePage {
    pub items: Vec<Message>,
    pub has_next_page: bool,
    pub end_cursor: String,
}

#[derive(SimpleObject)]
pub struct TopPickPage {
    pub items: Vec<TopPick>,
    pub has_next_page: bool,
    pub end_cursor: String,
}
