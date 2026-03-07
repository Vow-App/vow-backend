#[cfg(test)]
pub mod user_tests;
pub mod matching_tests;
pub mod auth_tests;
pub mod integration_tests;
pub mod performance_tests;
pub mod security_tests;
pub mod load_tests;

#[cfg(test)]
pub use user_tests::*;
#[cfg(test)]
pub use matching_tests::*;
#[cfg(test)]
pub use auth_tests::*;
#[cfg(test)]
pub use integration_tests::*;
#[cfg(test)]
pub use performance_tests::*;
#[cfg(test)]
pub use security_tests::*;
#[cfg(test)]
pub use load_tests::*;
