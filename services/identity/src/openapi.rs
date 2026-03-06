use utoipa::OpenApi;

use crate::models::{Jwks, LoginRequest, RefreshRequest, SignupRequest, TokenPair};

#[derive(OpenApi)]
#[openapi(
    paths(),
    components(schemas(SignupRequest, LoginRequest, RefreshRequest, TokenPair, Jwks)),
    tags(
        (name = "auth", description = "Authentication")
    )
)]
#[allow(dead_code)]
pub struct ApiDoc;
