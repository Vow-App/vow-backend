//! GraphQL context — request_id, trace_id, current_user_id, services.

use std::sync::Arc;

use uuid::Uuid;

use crate::realtime::WsHub;
use crate::services::{
    ActionService, DiscoveryService, MatchService, MediaService, MessageService, ProfileService,
    SubscriptionService, SupportService, UserService,
};

/// Services container for resolvers. Resolvers must never run SQL; they call these only.
#[derive(Clone)]
pub struct Services {
    pub user: UserService,
    pub profile: ProfileService,
    pub match_: MatchService,
    pub message: MessageService,
    pub media: MediaService,
    pub action: ActionService,
    pub subscription: SubscriptionService,
    pub support: SupportService,
    pub discovery: DiscoveryService,
}

/// GraphQL context passed to every resolver.
#[derive(Clone)]
pub struct GraphQLContext {
    pub request_id: String,
    pub trace_id: String,
    pub current_user_id: Option<Uuid>,
    pub services: Services,
    pub ws_hub: Arc<WsHub>,
}

impl GraphQLContext {
    pub fn new(
        request_id: String,
        trace_id: String,
        current_user_id: Option<Uuid>,
        services: Services,
        ws_hub: Arc<WsHub>,
    ) -> Self {
        Self {
            request_id,
            trace_id,
            current_user_id,
            services,
            ws_hub,
        }
    }
}
