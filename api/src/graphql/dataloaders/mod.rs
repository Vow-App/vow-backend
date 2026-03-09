//! DataLoaders that call service batch methods (WHERE id = ANY($1)).
//! Used by QueryRoot and by types (e.g. Match.user_one via UserLoader).

mod user_loader;
mod profile_loader;
mod match_loader;
mod message_loader;
mod media_loader;
mod subscription_loader;

pub use user_loader::UserLoader;
pub use profile_loader::ProfileLoader;
pub use match_loader::MatchLoader;
pub use message_loader::MessageLoader;
pub use media_loader::MediaLoader;
pub use subscription_loader::SubscriptionLoader;
