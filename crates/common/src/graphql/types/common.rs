use async_graphql::{Enum, InputObject, Object, SimpleObject, Union, ID, Upload};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

use crate::domain::enums::*;

// GraphQL ID type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphQLID(Uuid);

impl From<Uuid> for GraphQLID {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<GraphQLID> for Uuid {
    fn from(id: GraphQLID) -> Self {
        id.0
    }
}

#[async_graphql::Scalar]
impl GraphQLID {
    async fn parse_token(value: async_graphql::Value) -> Result<Self, async_graphql::InputValueError> {
        match value {
            async_graphql::Value::String(s) => {
                let uuid = Uuid::parse_str(&s)
                    .map_err(|_| async_graphql::InputValueError::custom("Invalid UUID format"))?;
                Ok(GraphQLID(uuid))
            }
            _ => Err(async_graphql::InputValueError::custom("Expected string")),
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        async_graphql::Value::String(self.0.to_string())
    }
}

// Pagination types
#[derive(Debug, Clone, SimpleObject)]
pub struct PageInfo {
    pub has_next_page: bool,
    pub has_previous_page: bool,
    pub start_cursor: Option<String>,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Connection<T> {
    pub edges: Vec<Edge<T>>,
    pub page_info: PageInfo,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Edge<T> {
    pub node: T,
    pub cursor: String,
}

// Common input types
#[derive(Debug, Clone, InputObject)]
pub struct PaginationInput {
    pub first: Option<i32>,
    pub after: Option<String>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, InputObject)]
pub struct LocationInput {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, InputObject)]
pub struct DateRangeInput {
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, InputObject)]
pub struct FilterInput {
    pub search: Option<String>,
    pub ids: Option<Vec<GraphQLID>>,
}

// Error types
#[derive(Debug, Clone, SimpleObject)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

// Response wrapper types
#[derive(Debug, Clone, SimpleObject)]
pub struct MutationResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub errors: Option<Vec<FieldError>>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct QueryResponse<T> {
    pub data: Option<T>,
    pub errors: Option<Vec<FieldError>>,
}

// Upload types
#[derive(Debug, Clone)]
pub struct FileUpload {
    pub filename: String,
    pub content_type: String,
    pub content: Vec<u8>,
}

#[async_graphql::Scalar]
impl FileUpload {
    async fn parse(value: async_graphql::Value) -> Result<Self, async_graphql::InputValueError> {
        match value {
            async_graphql::Value::Upload(upload) => {
                let content = upload.content.await?;
                Ok(FileUpload {
                    filename: upload.filename,
                    content_type: upload.content_type(),
                    content,
                })
            }
            _ => Err(async_graphql::InputValueError::custom("Expected upload")),
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        async_graphql::Value::Null
    }
}

// Geo types
#[derive(Debug, Clone, SimpleObject)]
pub struct GeoPoint {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct GeoLocation {
    pub point: GeoPoint,
    pub city: Option<String>,
    pub country: Option<String>,
}

// Statistics types
#[derive(Debug, Clone, SimpleObject)]
pub struct UserStats {
    pub total_matches: i64,
    pub matches_last_week: i64,
    pub matches_last_month: i64,
    pub average_match_score: Option<f64>,
    pub last_match_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct WalletStats {
    pub super_likes_count: i32,
    pub super_messages_count: i32,
    pub boosts_count: i32,
    pub reverts_count: i32,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct QuotaStats {
    pub swipe_count: i32,
    pub daily_limit: i32,
    pub remaining_swipes: i32,
    pub last_reset: DateTime<Utc>,
}

// Notification types
#[derive(Debug, Clone, SimpleObject)]
pub struct Notification {
    pub id: GraphQLID,
    pub type: String,
    pub title: String,
    pub body: String,
    pub data: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub read_at: Option<DateTime<Utc>>,
}

// Achievement types
#[derive(Debug, Clone, SimpleObject)]
pub struct Achievement {
    pub id: GraphQLID,
    pub kind: Vec<String>,
    pub progress: i32,
    pub goal: i32,
    pub unlocked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Badge {
    pub id: GraphQLID,
    pub name: Vec<String>,
    pub unlocked_at: DateTime<Utc>,
}

// Health check types
#[derive(Debug, Clone, SimpleObject)]
pub struct HealthCheck {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub version: String,
    pub database: String,
    pub redis: String,
}
