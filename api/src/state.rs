//! Shared app state for HTTP routes (GraphQL + REST).

use std::sync::Arc;

use sqlx::PgPool;

use crate::auth::JwtValidator;
use crate::graphql::context::Services;
use crate::graphql::schema::ApiSchema;
use crate::realtime::WsHub;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub schema: ApiSchema,
    pub services: Services,
    pub jwt: Option<JwtValidator>,
    pub ws_hub: Arc<WsHub>,
}
