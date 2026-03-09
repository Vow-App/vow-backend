//! Relay-style connection types for cursor pagination (matches, messages).

use async_graphql::*;

/// PageInfo for connection pagination.
#[derive(SimpleObject)]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

/// Edge for Match connection.
#[derive(SimpleObject)]
pub struct MatchEdge {
    pub node: crate::graphql::types::Match,
    pub cursor: String,
}

/// Connection for matches list.
#[derive(SimpleObject)]
pub struct MatchConnection {
    pub edges: Vec<MatchEdge>,
    pub page_info: PageInfo,
}

/// Edge for Message connection.
#[derive(SimpleObject)]
pub struct MessageEdge {
    pub node: crate::graphql::types::Message,
    pub cursor: String,
}

/// Connection for messages list.
#[derive(SimpleObject)]
pub struct MessageConnection {
    pub edges: Vec<MessageEdge>,
    pub page_info: PageInfo,
}
