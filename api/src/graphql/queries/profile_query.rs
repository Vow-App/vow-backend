//! Profile query helpers.

use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::Profile;

pub async fn profile_by_user_id(ctx: &Context<'_>, user_id: Uuid) -> Result<Option<Profile>> {
    let services = ctx.data::<GraphQLContext>()?.services.clone();
    let p = services
        .profile
        .get_profile(user_id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(p.map(Profile::from))
}
