//! VOW GraphQL API — domain, repositories, services, GraphQL layer aligned to create-data.sql

pub mod auth;
pub mod domain;
pub mod error;
pub mod graphql;
pub mod quota;
pub mod realtime;
pub mod repositories;
pub mod rest;
pub mod services;
pub mod state;

#[cfg(test)]
mod test_helpers;

#[cfg(test)]
mod integration_tests;
