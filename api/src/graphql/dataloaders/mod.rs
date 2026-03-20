//! DataLoaders that call service batch methods (WHERE id = ANY($1)).
//! Used by QueryRoot and by types (e.g. Match.user_one via UserLoader).

mod match_loader;
mod media_loader;
mod message_loader;
mod reactions_loader;
mod profile_loader;
mod subscription_loader;
mod user_loader;

pub use match_loader::MatchLoader;
pub use media_loader::MediaLoader;
pub use message_loader::MessageLoader;
pub use reactions_loader::ReactionsLoader;
pub use profile_loader::ProfileLoader;
pub use subscription_loader::SubscriptionLoader;
pub use user_loader::UserLoader;
