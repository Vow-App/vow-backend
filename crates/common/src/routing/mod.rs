use axum::{
    routing::{get, post, put, delete},
    Router,
    middleware,
};
use sqlx::PgPool;

use crate::controllers::{
    user_controller, matching_controller, profile_controller,
    interaction_controller, messaging_controller, media_controller,
    subscription_controller
};
use crate::services::{
    UserService, MatchingService, ProfileService,
    InteractionService, MessagingService, MediaService,
    SubscriptionService
};
use crate::middleware::{auth_middleware, cors_middleware};
use crate::errors::AppError;

pub fn create_router(pool: PgPool) -> Router {
    let user_service = UserService::new(pool.clone());
    let matching_service = MatchingService::new(pool.clone());
    let profile_service = ProfileService::new(pool.clone());
    let interaction_service = InteractionService::new(pool.clone());
    let messaging_service = MessagingService::new(pool.clone());
    let media_service = MediaService::new(pool.clone());
    let subscription_service = SubscriptionService::new(pool.clone());

    Router::new()
        // User routes
        .nest("/api/v1/auth", auth_routes())
        .nest("/api/v1/users", user_routes())
        .nest("/api/v1/matching", matching_routes())
        .nest("/api/v1/profiles", profile_routes())
        .nest("/api/v1/interactions", interaction_routes())
        .nest("/api/v1/messages", messaging_routes())
        .nest("/api/v1/media", media_routes())
        .nest("/api/v1/subscriptions", subscription_routes())
        .layer(middleware::from_fn(cors_middleware))
        .layer(middleware::from_fn(auth_middleware))
        .with_state(user_service)
        .with_state(matching_service)
        .with_state(profile_service)
        .with_state(interaction_service)
        .with_state(messaging_service)
        .with_state(media_service)
        .with_state(subscription_service)
        .layer(middleware::from_fn(|req, next| async {
            // Global error handling middleware
            let response = next.run(req).await;
            response
        }))
}

fn auth_routes() -> Router<UserService> {
    Router::new()
        .route("/signup", post(user_controller::signup))
        .route("/login", post(user_controller::login))
        .route("/reset-password", post(user_controller::reset_password))
        .route("/verify/:user_id", post(user_controller::verify_user))
}

fn user_routes() -> Router<UserService> {
    Router::new()
        .route("/me", get(user_controller::get_current_user))
        .route("/:user_id", get(user_controller::get_user))
        .route("/me", put(user_controller::update_user))
        .route("/me/change-password", post(user_controller::change_password))
        .route("/me/location", put(user_controller::update_location))
        .route("/me/nearby", get(user_controller::get_nearby_users))
        .route("/me/wallet", get(user_controller::get_user_wallet))
        .route("/me/quota", get(user_controller::get_daily_quota))
        .route("/me/blocked", get(user_controller::get_blocked_contacts))
        .route("/me/blocked", post(user_controller::block_contact))
        .route("/me/delete", delete(user_controller::delete_account))
}

fn matching_routes() -> Router<MatchingService> {
    Router::new()
        .route("/swipe", post(matching_controller::swipe))
        .route("/super-like/:target_id", post(matching_controller::super_like))
        .route("/", get(matching_controller::get_matches))
        .route("/:match_id", get(matching_controller::get_match))
        .route("/:match_id", delete(matching_controller::unmatch))
        .route("/discovery", get(matching_controller::get_discovery_candidates))
        .route("/top-picks", get(matching_controller::get_top_picks))
        .route("/top-picks/refresh", post(matching_controller::refresh_top_picks))
        .route("/statistics", get(matching_controller::get_match_statistics))
        .route("/mutual-likes", get(matching_controller::get_mutual_likes))
        .route("/revert/:action_id", post(matching_controller::revert_action))
        .route("/boost", post(matching_controller::boost_profile))
        .route("/score/:target_id", get(matching_controller::calculate_match_score))
}

fn profile_routes() -> Router<ProfileService> {
    Router::new()
        .route("/me", get(profile_controller::get_my_profile))
        .route("/:user_id", get(profile_controller::get_profile))
        .route("/me", post(profile_controller::create_profile))
        .route("/me", put(profile_controller::update_profile))
        .route("/me/habits", put(profile_controller::update_habits))
        .route("/me/lifestyle", put(profile_controller::update_lifestyle_preferences))
        .route("/me/settings", put(profile_controller::update_app_settings))
        .route("/me/discovery-filters", put(profile_controller::update_discovery_filters))
        .route("/me/premium-filters", put(profile_controller::update_premium_filters))
        .route("/me/premium-plus-filters", put(profile_controller::update_premium_plus_filters))
        .route("/me/questions", get(profile_controller::get_profile_questions))
        .route("/me/questions", post(profile_controller::add_profile_question))
        .route("/search", get(profile_controller::search_profiles))
}

fn interaction_routes() -> Router<InteractionService> {
    Router::new()
        .route("/report", post(interaction_controller::report_user))
        .route("/block", post(interaction_controller::block_user))
        .route("/actions", get(interaction_controller::get_user_actions))
        .route("/received", get(interaction_controller::get_received_actions))
        .route("/actions/:action_id", delete(interaction_controller::delete_action))
        .route("/statistics", get(interaction_controller::get_action_statistics))
}

fn messaging_routes() -> Router<MessagingService> {
    Router::new()
        .route("/", post(messaging_controller::send_message))
        .route("/match/:match_id", get(messaging_controller::get_messages))
        .route("/:message_id", put(messaging_controller::edit_message))
        .route("/:message_id/read", post(messaging_controller::mark_message_read))
        .route("/:message_id/react", post(messaging_controller::react_to_message))
        .route("/:message_id", delete(messaging_controller::delete_message))
        .route("/conversations", get(messaging_controller::get_conversations))
        .route("/typing", post(messaging_controller::send_typing_indicator))
}

fn media_routes() -> Router<MediaService> {
    Router::new()
        .route("/", post(media_controller::upload_media))
        .route("/:media_id", get(media_controller::get_media))
        .route("/:media_id", put(media_controller::update_media))
        .route("/:media_id", delete(media_controller::delete_media))
        .route("/reorder", put(media_controller::reorder_media))
        .route("/me", get(media_controller::get_my_media))
}

fn subscription_routes() -> Router<SubscriptionService> {
    Router::new()
        .route("/", post(subscription_controller::create_subscription))
        .route("/me", get(subscription_controller::get_my_subscription))
        .route("/me", put(subscription_controller::update_subscription))
        .route("/me/cancel", post(subscription_controller::cancel_subscription))
        .route("/me/resume", post(subscription_controller::resume_subscription))
        .route("/history", get(subscription_controller::get_subscription_history))
        .route("/plans", get(subscription_controller::get_subscription_plans))
        .route("/payment-methods", get(subscription_controller::get_payment_methods))
        .route("/payment-methods", post(subscription_controller::add_payment_method))
        .route("/payment-methods/:method_id", delete(subscription_controller::remove_payment_method))
}
