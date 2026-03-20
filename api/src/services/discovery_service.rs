//! Discovery service — builds the swipe deck candidates list.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{DistanceUnit, Profile};
use crate::error::AppError;
use crate::repositories::{discovery_repo, profile_repo};

#[derive(Clone)]
pub struct DiscoveryService {
    pool: PgPool,
}

pub struct DiscoveryCandidatesPage {
    pub items: Vec<Profile>,
    pub has_next_page: bool,
    /// Cursor for the next page (candidate `user_id`). Always non-null to match
    /// the front pagination contract.
    pub end_cursor: String,
}

impl DiscoveryService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_candidates(
        &self,
        user_id: Uuid,
        limit: i64,
        after: Option<Uuid>,
    ) -> Result<DiscoveryCandidatesPage, AppError> {
        if let Some(cursor) = after {
            let exists = discovery_repo::cursor_user_exists(&self.pool, cursor)
                .await
                .map_err(AppError::from)?;
            if !exists {
                return Err(AppError::Validation("invalid cursor".to_string()));
            }
        }

        let Some(filters) = profile_repo::get_discovery_filters(&self.pool, user_id)
            .await
            .map_err(AppError::from)?
        else {
            return Ok(DiscoveryCandidatesPage {
                items: vec![],
                has_next_page: false,
                end_cursor: "".to_string(),
            });
        };

        // Effective filters according to flex flags.
        // - age_flexible: +/- 5 years
        // - distance_flexible: * 2
        let mut min_age_effective = filters.min_age;
        let mut max_age_effective = filters.max_age;
        if filters.age_flexible {
            min_age_effective = (min_age_effective - 5).max(18);
            max_age_effective = (max_age_effective + 5).min(150);
        }
        if min_age_effective > max_age_effective {
            std::mem::swap(&mut min_age_effective, &mut max_age_effective);
        }

        let max_distance_effective = if filters.distance_flexible {
            filters.max_distance as f64 * 2.0
        } else {
            filters.max_distance as f64
        };

        // Distance conversion for ST_DWithin (meters).
        let distance_unit = profile_repo::get_app_settings(&self.pool, user_id)
            .await
            .map_err(AppError::from)?
            .map(|s| s.distance_unit)
            .unwrap_or(DistanceUnit::Km);

        let max_distance_meters = match distance_unit {
            DistanceUnit::Km => max_distance_effective * 1000.0,
            DistanceUnit::Miles => max_distance_effective * 1609.344,
        };

        // Keyset pagination: request `limit + 1`, trim to `limit`, set `has_next_page`.
        let rows = discovery_repo::get_candidates_for_user(
            &self.pool,
            user_id,
            &filters,
            &discovery_repo::DiscoveryCandidatesParams {
                min_age: min_age_effective,
                max_age: max_age_effective,
                max_distance_meters,
                limit: limit + 1,
                cursor: after,
            },
        )
        .await
        .map_err(AppError::from)?;

        let has_next_page = rows.len() as i64 > limit;
        let page_items: Vec<Profile> = rows.into_iter().take(limit as usize).collect();
        let end_cursor = page_items
            .last()
            .map(|p| p.user_id.to_string())
            .unwrap_or_default();

        Ok(DiscoveryCandidatesPage {
            items: page_items,
            has_next_page,
            end_cursor,
        })
    }
}
