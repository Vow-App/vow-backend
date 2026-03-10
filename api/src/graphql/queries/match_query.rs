//! Match query helpers.

use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::Match;

pub async fn match_by_id(ctx: &Context<'_>, id: Uuid) -> Result<Option<Match>> {
    let services = ctx.data::<GraphQLContext>()?.services.clone();
    let m = services
        .match_
        .get_match(id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(m.map(Match::from))
}
