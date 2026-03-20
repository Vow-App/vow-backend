//! Discovery candidates (swipe deck) repository.
//!
//! Provides a single SQL query to retrieve candidate profiles for the current user,
//! applying:
//! - age + interested_in filters from `vow.discovery_filters`
//! - optional distance filter via PostGIS ST_DWithin (geography, SRID=4326)
//! - exclusion of already liked/passed users via `vow.actions`
//! - exclusion of blocked users in both directions via `vow.actions`
//! - only activated & not deleted users
//! - cursor pagination based on candidate recency (`vow.users.updated_at`)

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{DiscoveryFilters, InterestedIn, Profile};

pub struct DiscoveryCandidatesParams {
    pub min_age: i32,
    pub max_age: i32,
    pub max_distance_meters: f64,
    pub limit: i64,
    pub cursor: Option<Uuid>,
}

/// Cursor pagination cursor: candidate user_id (UUID).
/// Ordering: `vow.users.updated_at DESC, vow.users.id DESC`.
pub async fn get_candidates_for_user(
    pool: &PgPool,
    user_id: Uuid,
    filters: &DiscoveryFilters,
    params: &DiscoveryCandidatesParams,
) -> Result<Vec<Profile>, sqlx::Error> {
    // interested_in mapping to candidate profile gender happens in SQL
    // to keep the whole filtering work in one query.
    let interested_in: InterestedIn = filters.interested_in;
    let min_age = params.min_age;
    let max_age = params.max_age;
    let max_distance_meters = params.max_distance_meters.max(0.0);
    let limit = params.limit;
    let cursor = params.cursor;

    let query_no_cursor = r#"
        SELECT p.*
        FROM vow.profiles p
        JOIN vow.users cand_u ON cand_u.id = p.user_id
        JOIN vow.users cur_u ON cur_u.id = $1
        WHERE
            cand_u.id <> $1
            AND cand_u.is_deleted = false
            AND cand_u.account_status = 'activated'::vow.account_status_enum
            AND p.birth_date <= (current_date - make_interval(years => $2))
            AND p.birth_date >= (current_date - make_interval(years => $3 + 1))
            AND (
                ($4 = 'men'::vow.interested_in_enum AND p.gender = 'male'::vow.gender_enum)
                OR ($4 = 'women'::vow.interested_in_enum AND p.gender = 'female'::vow.gender_enum)
                OR ($4 = 'beyond_binary'::vow.interested_in_enum AND p.gender = 'non_binary'::vow.gender_enum)
                OR ($4 = 'everyone'::vow.interested_in_enum)
            )
            AND (
                $5 <= 0
                OR (
                    cur_u.location IS NOT NULL
                    AND cand_u.location IS NOT NULL
                    AND ST_DWithin(
                        cur_u.location,
                        cand_u.location,
                        $5
                    )
                )
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions a
                WHERE a.actor_id = $1
                  AND a.target_id = p.user_id
                  AND a.action_type IN (
                      'like'::vow.action_type_enum,
                      'pass'::vow.action_type_enum
                  )
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions b
                WHERE b.actor_id = $1
                  AND b.target_id = p.user_id
                  AND b.action_type = 'block'::vow.action_type_enum
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions c
                WHERE c.actor_id = p.user_id
                  AND c.target_id = $1
                  AND c.action_type = 'block'::vow.action_type_enum
            )
        ORDER BY cand_u.updated_at DESC, cand_u.id DESC
        LIMIT $6
    "#;

    let query_with_cursor = r#"
        WITH cursor_user AS (
            SELECT u.updated_at, u.id
            FROM vow.users u
            WHERE u.id = $7
              AND u.is_deleted = false
              AND u.account_status = 'activated'::vow.account_status_enum
        )
        SELECT p.*
        FROM vow.profiles p
        JOIN vow.users cand_u ON cand_u.id = p.user_id
        JOIN vow.users cur_u ON cur_u.id = $1
        CROSS JOIN cursor_user
        WHERE
            cand_u.id <> $1
            AND cand_u.is_deleted = false
            AND cand_u.account_status = 'activated'::vow.account_status_enum
            AND p.birth_date <= (current_date - make_interval(years => $2))
            AND p.birth_date >= (current_date - make_interval(years => $3 + 1))
            AND (
                ($4 = 'men'::vow.interested_in_enum AND p.gender = 'male'::vow.gender_enum)
                OR ($4 = 'women'::vow.interested_in_enum AND p.gender = 'female'::vow.gender_enum)
                OR ($4 = 'beyond_binary'::vow.interested_in_enum AND p.gender = 'non_binary'::vow.gender_enum)
                OR ($4 = 'everyone'::vow.interested_in_enum)
            )
            AND (
                $5 <= 0
                OR (
                    cur_u.location IS NOT NULL
                    AND cand_u.location IS NOT NULL
                    AND ST_DWithin(
                        cur_u.location,
                        cand_u.location,
                        $5
                    )
                )
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions a
                WHERE a.actor_id = $1
                  AND a.target_id = p.user_id
                  AND a.action_type IN (
                      'like'::vow.action_type_enum,
                      'pass'::vow.action_type_enum
                  )
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions b
                WHERE b.actor_id = $1
                  AND b.target_id = p.user_id
                  AND b.action_type = 'block'::vow.action_type_enum
            )
            AND NOT EXISTS (
                SELECT 1
                FROM vow.actions c
                WHERE c.actor_id = p.user_id
                  AND c.target_id = $1
                  AND c.action_type = 'block'::vow.action_type_enum
            )
            AND (
                cand_u.updated_at < cursor_user.updated_at
                OR (
                    cand_u.updated_at = cursor_user.updated_at
                    AND cand_u.id < cursor_user.id
                )
            )
        ORDER BY cand_u.updated_at DESC, cand_u.id DESC
        LIMIT $6
    "#;

    if let Some(c) = cursor {
        sqlx::query_as::<_, Profile>(query_with_cursor)
            .bind(user_id) // $1
            .bind(min_age) // $2
            .bind(max_age) // $3
            .bind(interested_in) // $4
            .bind(max_distance_meters) // $5
            .bind(limit) // $6
            .bind(c) // $7
            .fetch_all(pool)
            .await
    } else {
        sqlx::query_as::<_, Profile>(query_no_cursor)
            .bind(user_id) // $1
            .bind(min_age) // $2
            .bind(max_age) // $3
            .bind(interested_in) // $4
            .bind(max_distance_meters) // $5
            .bind(limit) // $6
            .fetch_all(pool)
            .await
    }
}

pub async fn cursor_user_exists(
    pool: &PgPool,
    cursor: Uuid,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS(
          SELECT 1
          FROM vow.users u
          WHERE u.id = $1
            AND u.is_deleted = false
            AND u.account_status = 'activated'::vow.account_status_enum
        )
        "#,
    )
    .bind(cursor)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}
