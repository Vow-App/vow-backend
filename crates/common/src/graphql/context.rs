use async_graphql::{Context, Result};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use crate::services::{
    UserService, MatchingService, ProfileService,
    InteractionService, MessagingService, MediaService,
    SubscriptionService
};
use crate::jwt::JwtService;

#[derive(Clone)]
pub struct AppContext {
    pub user_id: Uuid,
    pub user_service: Arc<UserService>,
    pub matching_service: Arc<MatchingService>,
    pub profile_service: Arc<ProfileService>,
    pub interaction_service: Arc<InteractionService>,
    pub messaging_service: Arc<MessagingService>,
    pub media_service: Arc<MediaService>,
    pub subscription_service: Arc<SubscriptionService>,
    pub jwt_service: Arc<JwtService>,
}

impl AppContext {
    pub fn new(
        user_id: Uuid,
        user_service: Arc<UserService>,
        matching_service: Arc<MatchingService>,
        profile_service: Arc<ProfileService>,
        interaction_service: Arc<InteractionService>,
        messaging_service: Arc<MessagingService>,
        media_service: Arc<MediaService>,
        subscription_service: Arc<SubscriptionService>,
        jwt_service: Arc<JwtService>,
    ) -> Self {
        Self {
            user_id,
            user_service,
            matching_service,
            profile_service,
            interaction_service,
            messaging_service,
            media_service,
            subscription_service,
            jwt_service,
        }
    }

    pub fn authenticated(user_id: Uuid, pool: PgPool) -> Result<Self, crate::errors::AppError> {
        let jwt_service = Arc::new(JwtService::new()?);
        
        let user_service = Arc::new(UserService::new(pool.clone()));
        let matching_service = Arc::new(MatchingService::new(pool.clone()));
        let profile_service = Arc::new(ProfileService::new(pool.clone()));
        let interaction_service = Arc::new(InteractionService::new(pool.clone()));
        let messaging_service = Arc::new(MessagingService::new(pool.clone()));
        let media_service = Arc::new(MediaService::new(pool.clone()));
        let subscription_service = Arc::new(SubscriptionService::new(pool));

        Ok(Self {
            user_id,
            user_service,
            matching_service,
            profile_service,
            interaction_service,
            messaging_service,
            media_service,
            subscription_service,
            jwt_service,
        })
    }
}

// GraphQL Context implementation
pub struct GraphQLContext {
    pub pool: PgPool,
    pub user_id: Option<Uuid>,
    pub services: Option<AppServices>,
}

pub struct AppServices {
    pub user_service: Arc<UserService>,
    pub matching_service: Arc<MatchingService>,
    pub profile_service: Arc<ProfileService>,
    pub interaction_service: Arc<InteractionService>,
    pub messaging_service: Arc<MessagingService>,
    pub media_service: Arc<MediaService>,
    pub subscription_service: Arc<SubscriptionService>,
    pub jwt_service: Arc<JwtService>,
}

impl GraphQLContext {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            user_id: None,
            services: None,
        }
    }

    pub fn with_user(self, user_id: Uuid) -> Self {
        Self {
            user_id: Some(user_id),
            ..self
        }
    }

    pub fn with_services(self, services: AppServices) -> Self {
        Self {
            services: Some(services),
            ..self
        }
    }

    pub fn get_services(&self) -> Result<&AppServices, crate::errors::AppError> {
        self.services.as_ref()
            .ok_or_else(|| crate::errors::AppError::internal("Services not initialized"))
    }

    pub fn user_id(&self) -> Result<Uuid, crate::errors::AppError> {
        self.user_id
            .ok_or_else(|| crate::errors::AppError::unauthorized("User not authenticated"))
    }
}

// Context extractor for Axum
pub async fn extract_context(
    pool: PgPool,
    headers: axum::http::HeaderMap,
) -> Result<GraphQLContext, crate::errors::AppError> {
    let mut ctx = GraphQLContext::new(pool);

    // Extract JWT token from Authorization header
    if let Some(auth_header) = headers.get("authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ") {
                let jwt_service = JwtService::new()?;
                
                match jwt_service.verify_access_token(token) {
                    Ok(claims) => {
                        let user_id = Uuid::parse_str(&claims.sub)
                            .map_err(|e| crate::errors::AppError::internal(format!("Invalid user ID: {}", e)))?;
                        
                        ctx = ctx.with_user(user_id);
                    }
                    Err(_) => {
                        return Err(crate::errors::AppError::unauthorized("Invalid token"));
                    }
                }
            }
        }
    }

    // Initialize services
    let services = AppServices {
        user_service: Arc::new(UserService::new(pool.clone())),
        matching_service: Arc::new(MatchingService::new(pool.clone())),
        profile_service: Arc::new(ProfileService::new(pool.clone())),
        interaction_service: Arc::new(InteractionService::new(pool.clone())),
        messaging_service: Arc::new(MessagingService::new(pool.clone())),
        media_service: Arc::new(MediaService::new(pool.clone())),
        subscription_service: Arc::new(SubscriptionService::new(pool)),
        jwt_service: Arc::new(JwtService::new()?),
    };

    Ok(ctx.with_services(services))
}

// Context for async-graphql
impl Context for GraphQLContext {}

// DataLoader context
#[derive(Clone)]
pub struct DataLoaderContext {
    pub pool: PgPool,
    pub user_id: Option<Uuid>,
}

impl DataLoaderContext {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            user_id: None,
        }
    }

    pub fn with_user(self, user_id: Uuid) -> Self {
        Self {
            user_id: Some(user_id),
            ..self
        }
    }
}
