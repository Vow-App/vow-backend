use async_graphql::{Context, Enum, InputObject, Object, SimpleObject, Union, ID, Result};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::models::{Match, Action, TopPick};
use crate::domain::enums::{ActionType, Origin};
use crate::graphql::types::common::*;
use crate::services::MatchingService;

// GraphQL Match Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLMatch {
    pub id: GraphQLID,
    pub user_one_id: GraphQLID,
    pub user_two_id: GraphQLID,
    pub match_score: f64,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub user_one: Option<GraphQLUser>,
    pub user_two: Option<GraphQLUser>,
}

impl From<Match> for GraphQLMatch {
    fn from(m: Match) -> Self {
        Self {
            id: GraphQLID(m.id),
            user_one_id: GraphQLID(m.user_one_id),
            user_two_id: GraphQLID(m.user_two_id),
            match_score: m.match_score,
            is_deleted: m.is_deleted,
            created_at: m.created_at,
            updated_at: m.updated_at,
            user_one: None, // Would need to resolve via DataLoader
            user_two: None, // Would need to resolve via DataLoader
        }
    }
}

// GraphQL Action Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLAction {
    pub id: GraphQLID,
    pub actor_id: GraphQLID,
    pub target_id: GraphQLID,
    pub action_type: ActionType,
    pub origin: Origin,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub actor: Option<GraphQLUser>,
    pub target: Option<GraphQLUser>,
}

impl From<Action> for GraphQLAction {
    fn from(a: Action) -> Self {
        Self {
            id: GraphQLID(a.id),
            actor_id: GraphQLID(a.actor_id),
            target_id: GraphQLID(a.target_id),
            action_type: a.action_type,
            origin: a.origin,
            metadata: a.metadata,
            created_at: a.created_at,
            actor: None, // Would need to resolve via DataLoader
            target: None, // Would need to resolve via DataLoader
        }
    }
}

// GraphQL Top Pick Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLTopPick {
    pub user_id: GraphQLID,
    pub suggested_user_id: GraphQLID,
    pub created_at: DateTime<Utc>,
    pub suggested_user: Option<GraphQLUser>,
}

impl From<TopPick> for GraphQLTopPick {
    fn from(p: TopPick) -> Self {
        Self {
            user_id: GraphQLID(p.user_id),
            suggested_user_id: GraphQLID(p.suggested_user_id),
            created_at: p.created_at,
            suggested_user: None, // Would need to resolve via DataLoader
        }
    }
}

// Input Types
#[derive(Debug, Clone, InputObject)]
pub struct SwipeInput {
    pub target_id: GraphQLID,
    pub action_type: ActionType,
    pub origin: Origin,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, InputObject)]
pub struct SuperLikeInput {
    pub target_id: GraphQLID,
    pub origin: Option<Origin>,
}

#[derive(Debug, Clone, InputObject)]
pub struct GetMatchesInput {
    pub first: Option<i32>,
    pub after: Option<String>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, InputObject)]
pub struct DiscoveryInput {
    pub first: Option<i32>,
    pub after: Option<String>,
    pub max_distance: Option<i32>,
    pub min_age: Option<i32>,
    pub max_age: Option<i32>,
}

#[derive(Debug, Clone, InputObject)]
pub struct GetTopPicksInput {
    pub first: Option<i32>,
    pub after: Option<String>,
}

#[derive(Debug, Clone, InputObject)]
pub struct RevertActionInput {
    pub action_id: GraphQLID,
}

// Response Types
#[derive(Debug, Clone, SimpleObject)]
pub struct MatchResponse {
    pub match: Option<GraphQLMatch>,
    pub is_new_match: bool,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct MatchesResponse {
    pub matches: Connection<GraphQLMatch>,
    pub total_count: i64,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct DiscoveryResponse {
    pub profiles: Connection<GraphQLProfile>,
    pub total_count: i64,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct MatchStatsResponse {
    pub total_matches: i64,
    pub matches_last_week: i64,
    pub matches_last_month: i64,
    pub average_match_score: Option<f64>,
    pub last_match_date: Option<DateTime<Utc>>,
}

// Matching Resolvers
#[derive(Default)]
pub struct MatchingQuery;

#[Object]
impl MatchingQuery {
    async fn matches(
        &self,
        ctx: &Context<'_>,
        input: GetMatchesInput,
    ) -> Result<MatchesResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let matches = matching_service.get_matches(
            user_id,
            input.first.unwrap_or(20),
            0, // offset - would need cursor parsing
        ).await?;

        let edges = matches.into_iter().enumerate().map(|(index, m)| Edge {
            node: GraphQLMatch::from(m),
            cursor: index.to_string(),
        }).collect();

        let connection = Connection {
            edges,
            page_info: PageInfo {
                has_next_page: false,
                has_previous_page: false,
                start_cursor: Some("0".to_string()),
                end_cursor: Some((matches.len() - 1).to_string()),
            },
        };

        Ok(MatchesResponse {
            matches: connection,
            total_count: matches.len() as i64,
        })
    }

    async fn match_by_id(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<GraphQLMatch>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let uuid = Uuid::parse_str(&id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid match ID"))?;

        let match_record = matching_service.get_match(user_id, uuid).await?;
        Ok(match_record.map(GraphQLMatch::from))
    }

    async fn discovery_candidates(
        &self,
        ctx: &Context<'_>,
        input: DiscoveryInput,
    ) -> Result<DiscoveryResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let profiles = matching_service.get_discovery_candidates(
            user_id,
            input.first.unwrap_or(20),
            0, // offset - would need cursor parsing
        ).await?;

        let edges = profiles.into_iter().enumerate().map(|(index, profile)| Edge {
            node: GraphQLProfile::from(profile),
            cursor: index.to_string(),
        }).collect();

        let connection = Connection {
            edges,
            page_info: PageInfo {
                has_next_page: false,
                has_previous_page: false,
                start_cursor: Some("0".to_string()),
                end_cursor: Some((profiles.len() - 1).to_string()),
            },
        };

        Ok(DiscoveryResponse {
            profiles: connection,
            total_count: profiles.len() as i64,
        })
    }

    async fn top_picks(
        &self,
        ctx: &Context<'_>,
        input: GetTopPicksInput,
    ) -> Result<DiscoveryResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let profiles = matching_service.get_top_picks(
            user_id,
            input.first.unwrap_or(10),
            0, // offset - would need cursor parsing
        ).await?;

        let edges = profiles.into_iter().enumerate().map(|(index, profile)| Edge {
            node: GraphQLProfile::from(profile),
            cursor: index.to_string(),
        }).collect();

        let connection = Connection {
            edges,
            page_info: PageInfo {
                has_next_page: false,
                has_previous_page: false,
                start_cursor: Some("0".to_string()),
                end_cursor: Some((profiles.len() - 1).to_string()),
            },
        };

        Ok(DiscoveryResponse {
            profiles: connection,
            total_count: profiles.len() as i64,
        })
    }

    async fn match_statistics(
        &self,
        ctx: &Context<'_>,
    ) -> Result<MatchStatsResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let stats = matching_service.get_match_statistics(user_id).await?;
        
        // Parse the JSON stats into our response type
        let stats_obj = stats.as_object().ok_or_else(|| crate::errors::AppError::internal("Invalid stats format"))?;
        
        Ok(MatchStatsResponse {
            total_matches: stats_obj.get("total_matches")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            matches_last_week: stats_obj.get("matches_last_week")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            matches_last_month: stats_obj.get("matches_last_month")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            average_match_score: stats_obj.get("average_match_score")
                .and_then(|v| v.as_f64()),
            last_match_date: stats_obj.get("last_match_date")
                .and_then(|v| v.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok()),
        })
    }

    async fn mutual_likes(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<GraphQLUser>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let user_service = ctx.data::<crate::services::UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let mutual_like_ids = matching_service.get_mutual_likes(user_id).await?;
        let mut users = Vec::new();

        for id in mutual_like_ids {
            let user = user_service.get_user(id).await?;
            users.push(GraphQLUser::from(user));
        }

        Ok(users)
    }
}

#[derive(Default)]
pub struct MatchingMutation;

#[Object]
impl MatchingMutation {
    async fn swipe(
        &self,
        ctx: &Context<'_>,
        input: SwipeInput,
    ) -> Result<MatchResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let target_uuid = Uuid::parse_str(&input.target_id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid target user ID"))?;

        let request = crate::dto::requests::SwipeRequest {
            target_id: target_uuid,
            action_type: input.action_type,
            origin: input.origin,
            metadata: input.metadata,
        };

        let match_result = matching_service.swipe(user_id, request).await?;
        
        Ok(MatchResponse {
            match: match_result.map(GraphQLMatch::from),
            is_new_match: match_result.is_some(),
        })
    }

    async fn super_like(
        &self,
        ctx: &Context<'_>,
        input: SuperLikeInput,
    ) -> Result<MatchResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let target_uuid = Uuid::parse_str(&input.target_id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid target user ID"))?;

        let match_result = matching_service.super_like(
            user_id,
            target_uuid,
            input.origin.unwrap_or(Origin::SwipeDeck),
        ).await?;
        
        Ok(MatchResponse {
            match: match_result.map(GraphQLMatch::from),
            is_new_match: match_result.is_some(),
        })
    }

    async fn unmatch(
        &self,
        ctx: &Context<'_>,
        match_id: ID,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let match_uuid = Uuid::parse_str(&match_id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid match ID"))?;

        matching_service.unmatch(user_id, match_uuid).await?;
        
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn refresh_top_picks(
        &self,
        ctx: &Context<'_>,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        matching_service.refresh_top_picks(user_id).await?;
        
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn boost_profile(
        &self,
        ctx: &Context<'_>,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        matching_service.boost_profile(user_id).await?;
        
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn revert_action(
        &self,
        ctx: &Context<'_>,
        input: RevertActionInput,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let matching_service = ctx.data::<MatchingService>()
            .ok_or_else(|| crate::errors::AppError::internal("MatchingService not found"))?;

        let action_uuid = Uuid::parse_str(&input.action_id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid action ID"))?;

        matching_service.revert_action(user_id, action_uuid).await?;
        
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }
}
