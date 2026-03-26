//! GraphQL SimpleObjects mirroring create-data.sql tables.

pub mod action;
pub mod daily_quota_info;
pub mod discovery;
pub mod enums;
pub mod match_;
pub mod media;
pub mod message;
pub mod page_objects;
pub mod profile;
pub mod subscription;
pub mod top_pick;
pub mod user;

pub use action::*;
pub use daily_quota_info::*;
pub use discovery::*;
pub use enums::*;
pub use match_::*;
pub use media::*;
pub use message::*;
pub use page_objects::*;
pub use profile::*;
pub use subscription::*;
pub use top_pick::*;
pub use user::*;
