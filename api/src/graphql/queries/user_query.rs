//! User query helpers (used by QueryRoot and dataloaders).

use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::User;

pub async fn user_by_id(ctx: &Context<'_>, id: Uuid) -> Result<Option<User>> {
    let services = ctx.data::<GraphQLContext>()?.services.clone();
    let u = services
        .user
        .get_user(id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(u.map(User::from))
}
