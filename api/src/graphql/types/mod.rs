//! GraphQL SimpleObjects mirroring create-data.sql tables.

pub mod user;
pub mod profile;
pub mod match_;
pub mod message;
pub mod media;
pub mod action;
pub mod subscription;
pub mod top_pick;

pub use user::*;
pub use profile::*;
pub use match_::*;
pub use message::*;
pub use media::*;
pub use action::*;
pub use subscription::*;
pub use top_pick::*;
