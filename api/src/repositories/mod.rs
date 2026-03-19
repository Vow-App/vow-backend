//! SQLx repositories — compile-time checked queries where possible; schema vow.

pub mod action_repo;
pub mod discovery_repo;
pub mod match_repo;
pub mod media_repo;
pub mod message_repo;
pub mod profile_repo;
pub mod subscription_repo;
pub mod support_repo;
pub mod user_repo;

pub use action_repo::*;
pub use discovery_repo::*;
pub use match_repo::*;
pub use media_repo::*;
pub use message_repo::*;
pub use profile_repo::*;
pub use subscription_repo::*;
pub use support_repo::*;
pub use user_repo::*;
