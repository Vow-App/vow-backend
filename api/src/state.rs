//! Shared app state for HTTP routes (GraphQL + REST).

use sqlx::PgPool;

use crate::auth::JwtValidator;
use crate::graphql::context::Services;
use crate::graphql::schema::ApiSchema;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub schema: ApiSchema,
    pub services: Services,
    pub jwt: Option<JwtValidator>,
}
