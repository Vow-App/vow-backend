//! vow.profiles and related (app_settings, habits, discovery_filters, etc.)

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Profile, AppSettings, Habits, DiscoveryFilters};

pub async fn get_profile_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<Option<Profile>, sqlx::Error> {
    sqlx::query_as::<_, Profile>("SELECT * FROM vow.profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn get_profiles_by_user_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Profile>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Profile>("SELECT * FROM vow.profiles WHERE user_id = ANY($1)")
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let map: std::collections::HashMap<Uuid, Profile> = rows.into_iter().map(|p| (p.user_id, p)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

pub async fn get_app_settings(pool: &PgPool, user_id: Uuid) -> Result<Option<AppSettings>, sqlx::Error> {
    sqlx::query_as::<_, AppSettings>("SELECT * FROM vow.app_settings WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn get_habits(pool: &PgPool, user_id: Uuid) -> Result<Option<Habits>, sqlx::Error> {
    sqlx::query_as::<_, Habits>("SELECT * FROM vow.habits WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn get_discovery_filters(pool: &PgPool, user_id: Uuid) -> Result<Option<DiscoveryFilters>, sqlx::Error> {
    sqlx::query_as::<_, DiscoveryFilters>("SELECT * FROM vow.discovery_filters WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}
