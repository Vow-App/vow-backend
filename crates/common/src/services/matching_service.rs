use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{Match, Action};
use crate::domain::enums::{ActionType, Origin};
use crate::dto::requests::SwipeRequest;
use crate::repositories::{MatchingRepository, InteractionRepository, UserRepository, ProfileRepository};
use crate::errors::AppError;

pub struct MatchingService {
    match_repo: MatchingRepository,
    interaction_repo: InteractionRepository,
    user_repo: UserRepository,
    profile_repo: ProfileRepository,
}

impl MatchingService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            match_repo: MatchingRepository::new(pool.clone()),
            interaction_repo: InteractionRepository::new(pool.clone()),
            user_repo: UserRepository::new(pool.clone()),
            profile_repo: ProfileRepository::new(pool),
        }
    }

    pub async fn swipe(&self, actor_id: Uuid, request: SwipeRequest) -> Result<Option<Match>, AppError> {
        // Check if user has daily quota available
        let quota = self.user_repo.get_daily_quota(actor_id).await?;
        if quota.swipe_count >= 100 {
            return Err(AppError::BadRequest("Daily swipe limit exceeded".to_string()));
        }

        // Check if action already exists
        if let Some(_) = self.interaction_repo.find_action(
            actor_id, 
            request.target_id, 
            request.action_type
        ).await? {
            return Err(AppError::Conflict("Action already performed".to_string()));
        }

        // Create action
        let action = Action {
            id: Uuid::new_v4(),
            actor_id,
            target_id: request.target_id,
            action_type: request.action_type,
            origin: request.origin,
            metadata: request.metadata,
            created_at: chrono::Utc::now(),
        };

        self.interaction_repo.create_action(&action).await?;

        // Increment swipe count
        self.user_repo.update_daily_quota(actor_id, quota.swipe_count + 1).await?;

        // Check for mutual like (match)
        if request.action_type == ActionType::Like {
            if let Some(_) = self.interaction_repo.find_action(
                request.target_id, 
                actor_id, 
                ActionType::Like
            ).await? {
                // Mutual like detected - create match
                let compatibility_score = self.match_repo
                    .calculate_match_compatibility(actor_id, request.target_id)
                    .await?;

                let new_match = Match {
                    id: Uuid::new_v4(),
                    user_one_id: actor_id.min(request.target_id),
                    user_two_id: actor_id.max(request.target_id),
                    match_score: compatibility_score,
                    is_deleted: false,
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                };

                let created_match = self.match_repo.create(&new_match).await?;
                return Ok(Some(created_match));
            }
        }

        Ok(None)
    }

    pub async fn super_like(&self, actor_id: Uuid, target_id: Uuid, origin: Origin) -> Result<Option<Match>, AppError> {
        // Check user wallet for super likes
        let wallet = self.user_repo.get_wallet(actor_id).await?;
        if wallet.super_likes_count <= 0 {
            return Err(AppError::BadRequest("No super likes available".to_string()));
        }

        // Create super like action
        let action = Action {
            id: Uuid::new_v4(),
            actor_id,
            target_id,
            action_type: ActionType::SuperLike,
            origin,
            metadata: None,
            created_at: chrono::Utc::now(),
        };

        self.interaction_repo.create_action(&action).await?;

        // Update wallet
        let mut updated_wallet = wallet;
        updated_wallet.super_likes_count -= 1;
        self.user_repo.update_wallet(&updated_wallet).await?;

        // Check for mutual like
        if let Some(_) = self.interaction_repo.find_action(
            target_id, 
            actor_id, 
            ActionType::Like
        ).await? {
            // Mutual like detected - create match with higher score
            let compatibility_score = self.match_repo
                .calculate_match_compatibility(actor_id, target_id)
                .await?;

            let new_match = Match {
                id: Uuid::new_v4(),
                user_one_id: actor_id.min(target_id),
                user_two_id: actor_id.max(target_id),
                match_score: compatibility_score + 20.0, // Bonus for super like
                is_deleted: false,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };

            let created_match = self.match_repo.create(&new_match).await?;
            return Ok(Some(created_match));
        }

        Ok(None)
    }

    pub async fn get_matches(&self, user_id: Uuid, limit: i32, offset: i32) -> Result<Vec<Match>, AppError> {
        self.match_repo.get_matches_with_profiles(user_id, limit, offset)
            .await
            .map(|matches_with_profiles| {
                matches_with_profiles.into_iter().map(|(m, _)| m).collect()
            })
    }

    pub async fn get_match(&self, user_id: Uuid, match_id: Uuid) -> Result<Option<Match>, AppError> {
        let match_record = self.match_repo.find_by_id(match_id).await?;
        
        // Verify user is part of the match
        if let Some(m) = &match_record {
            if m.user_one_id != user_id && m.user_two_id != user_id {
                return Ok(None);
            }
        }
        
        Ok(match_record)
    }

    pub async fn unmatch(&self, user_id: Uuid, match_id: Uuid) -> Result<(), AppError> {
        let match_record = self.match_repo.find_by_id(match_id).await?
            .ok_or(AppError::NotFound("Match not found".to_string()))?;

        // Verify user is part of the match
        if match_record.user_one_id != user_id && match_record.user_two_id != user_id {
            return Err(AppError::Unauthorized("Not authorized to unmatch".to_string()));
        }

        self.match_repo.soft_delete(match_id).await?;
        Ok(())
    }

    pub async fn get_match_statistics(&self, user_id: Uuid) -> Result<serde_json::Value, AppError> {
        self.match_repo.get_match_statistics(user_id).await
    }

    pub async fn get_discovery_candidates(
        &self,
        user_id: Uuid,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<crate::domain::models::Profile>, AppError> {
        // Get user's discovery filters
        let filters = self.profile_repo.get_discovery_filters(user_id).await?;
        
        if let Some(filters) = filters {
            // Convert interested_in enum to string for query
            let interested_in_str = match filters.interested_in {
                crate::domain::enums::InterestedIn::Men => "male",
                crate::domain::enums::InterestedIn::Women => "female",
                crate::domain::enums::InterestedIn::BeyondBinary => "non_binary",
                crate::domain::enums::InterestedIn::Everyone => "all",
            };

            self.profile_repo.search_profiles(
                user_id,
                filters.min_age,
                filters.max_age,
                filters.max_distance,
                interested_in_str,
                limit,
                offset,
            ).await
        } else {
            // Default filters if none set
            self.profile_repo.search_profiles(
                user_id,
                18,
                100,
                50, // 50km default
                "all",
                limit,
                offset,
            ).await
        }
    }

    pub async fn get_top_picks(&self, user_id: Uuid, limit: i32, offset: i32) -> Result<Vec<crate::domain::models::Profile>, AppError> {
        // Get user's top picks
        let top_picks = self.interaction_repo.get_top_picks(user_id, limit, offset).await?;
        
        // Extract profiles from top picks
        let mut profiles = Vec::new();
        for top_pick in top_picks {
            if let Some(profile) = self.profile_repo.find_by_user_id(top_pick.suggested_user_id).await? {
                profiles.push(profile);
            }
        }
        
        Ok(profiles)
    }

    pub async fn refresh_top_picks(&self, user_id: Uuid) -> Result<(), AppError> {
        // Clear existing top picks
        self.interaction_repo.clear_top_picks(user_id).await?;

        // Get discovery candidates
        let candidates = self.get_discovery_candidates(user_id, 10, 0).await?;

        // Add new top picks (simplified - in real app, you'd use a more sophisticated algorithm)
        for candidate in candidates {
            self.interaction_repo.add_top_pick(user_id, candidate.user_id).await?;
        }

        Ok(())
    }

    pub async fn calculate_match_score(&self, user_one_id: Uuid, user_two_id: Uuid) -> Result<f64, AppError> {
        self.match_repo.calculate_match_compatibility(user_one_id, user_two_id).await
    }

    pub async fn get_mutual_likes(&self, user_id: Uuid) -> Result<Vec<Uuid>, AppError> {
        self.interaction_repo.get_mutual_likes(user_id).await
    }

    pub async fn revert_action(&self, user_id: Uuid, action_id: Uuid) -> Result<(), AppError> {
        // Check if user has reverts available
        let wallet = self.user_repo.get_wallet(user_id).await?;
        if wallet.reverts_count <= 0 {
            return Err(AppError::BadRequest("No reverts available".to_string()));
        }

        // Delete the action
        self.interaction_repo.delete_action(action_id, user_id).await?;

        // Update wallet
        let mut updated_wallet = wallet;
        updated_wallet.reverts_count -= 1;
        self.user_repo.update_wallet(&updated_wallet).await?;

        Ok(())
    }

    pub async fn boost_profile(&self, user_id: Uuid) -> Result<(), AppError> {
        // Check user wallet for boosts
        let wallet = self.user_repo.get_wallet(user_id).await?;
        if wallet.boosts_count <= 0 {
            return Err(AppError::BadRequest("No boosts available".to_string()));
        }

        // Update wallet
        let mut updated_wallet = wallet;
        updated_wallet.boosts_count -= 1;
        self.user_repo.update_wallet(&updated_wallet).await?;

        // In a real implementation, you would:
        // 1. Set a boost flag on the user
        // 2. Schedule boost expiration
        // 3. Prioritize boosted users in discovery
        
        Ok(())
    }
}
