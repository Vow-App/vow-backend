//! Message query helpers.

use async_graphql::*;
use uuid::Uuid;

use crate::graphql::context::GraphQLContext;
use crate::graphql::types::Message;

pub async fn message_by_id(ctx: &Context<'_>, id: Uuid) -> Result<Option<Message>> {
    let services = ctx.data::<GraphQLContext>()?.services.clone();
    let m = services
        .message
        .get_message(id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(m.map(Message::from))
}
