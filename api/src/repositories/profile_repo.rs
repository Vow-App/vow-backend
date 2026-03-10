//! vow.profiles and related (app_settings, habits, discovery_filters, etc.)

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{AppSettings, DiscoveryFilters, Habits, Profile};

pub async fn get_profile_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Profile>, sqlx::Error> {
    sqlx::query_as::<_, Profile>("SELECT * FROM vow.profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn get_profiles_by_user_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<Profile>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Profile>("SELECT * FROM vow.profiles WHERE user_id = ANY($1)")
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let map: std::collections::HashMap<Uuid, Profile> =
        rows.into_iter().map(|p| (p.user_id, p)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

pub async fn get_app_settings(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<AppSettings>, sqlx::Error> {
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

pub async fn get_discovery_filters(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<DiscoveryFilters>, sqlx::Error> {
    sqlx::query_as::<_, DiscoveryFilters>("SELECT * FROM vow.discovery_filters WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn upsert_profile(pool: &PgPool, profile: &Profile) -> Result<Profile, sqlx::Error> {
    sqlx::query_as::<_, Profile>(
        r#"
        INSERT INTO vow.profiles (user_id, full_name, bio, birth_date, gender, city, country, pronoun, height, fun_fact, job_title, company, school, education_level, spoken_languages, interests)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
        ON CONFLICT (user_id) DO UPDATE SET
          full_name = EXCLUDED.full_name, bio = EXCLUDED.bio, birth_date = EXCLUDED.birth_date,
          gender = EXCLUDED.gender, city = EXCLUDED.city, country = EXCLUDED.country,
          pronoun = EXCLUDED.pronoun, height = EXCLUDED.height, fun_fact = EXCLUDED.fun_fact,
          job_title = EXCLUDED.job_title, company = EXCLUDED.company, school = EXCLUDED.school,
          education_level = EXCLUDED.education_level, spoken_languages = EXCLUDED.spoken_languages,
          interests = EXCLUDED.interests
        RETURNING *
        "#,
    )
    .bind(profile.user_id)
    .bind(&profile.full_name)
    .bind(&profile.bio)
    .bind(profile.birth_date)
    .bind(profile.gender)
    .bind(&profile.city)
    .bind(&profile.country)
    .bind(profile.pronoun.as_ref())
    .bind(profile.height)
    .bind(profile.fun_fact.as_ref())
    .bind(&profile.job_title)
    .bind(&profile.company)
    .bind(&profile.school)
    .bind(profile.education_level)
    .bind(profile.spoken_languages.as_ref())
    .bind(profile.interests.as_ref())
    .fetch_one(pool)
    .await
}

/// Delete a profile by user_id. Returns the deleted profile if it existed.
pub async fn delete_profile(pool: &PgPool, user_id: Uuid) -> Result<Profile, sqlx::Error> {
    sqlx::query_as::<_, Profile>("DELETE FROM vow.profiles WHERE user_id = $1 RETURNING *")
        .bind(user_id)
        .fetch_one(pool)
        .await
}
