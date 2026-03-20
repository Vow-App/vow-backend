//! vow.matches repository

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Match;

pub async fn get_match_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Match>, sqlx::Error> {
    sqlx::query_as::<_, Match>(
        "SELECT id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at FROM vow.matches WHERE id = $1 AND is_deleted = false",
    )
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_matches_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Match>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Match>(
        "SELECT id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at FROM vow.matches WHERE id = ANY($1) AND is_deleted = false",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    let map: std::collections::HashMap<Uuid, Match> = rows.into_iter().map(|m| (m.id, m)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

pub async fn get_matches_for_user(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
    cursor: Option<Uuid>,
) -> Result<Vec<Match>, sqlx::Error> {
    let rows = match cursor {
        None => {
            sqlx::query_as::<_, Match>(
                r#"
                SELECT id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at FROM vow.matches
                WHERE (user_one_id = $1 OR user_two_id = $1) AND is_deleted = false
                ORDER BY created_at DESC, id DESC
                LIMIT $2
                "#,
            )
            .bind(user_id)
            .bind(limit)
            .fetch_all(pool)
            .await?
        }
        Some(c) => {
            sqlx::query_as::<_, Match>(
                r#"
                SELECT id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at FROM vow.matches
                WHERE (user_one_id = $1 OR user_two_id = $1) AND is_deleted = false
                  AND (
                    created_at < (
                      SELECT created_at FROM vow.matches
                      WHERE id = $2
                        AND is_deleted = false
                        AND (user_one_id = $1 OR user_two_id = $1)
                    )
                    OR (
                      created_at = (
                        SELECT created_at FROM vow.matches
                        WHERE id = $2
                          AND is_deleted = false
                          AND (user_one_id = $1 OR user_two_id = $1)
                      )
                      AND id < $2
                    )
                  )
                ORDER BY created_at DESC, id DESC
                LIMIT $3
                "#,
            )
            .bind(user_id)
            .bind(c)
            .bind(limit)
            .fetch_all(pool)
            .await?
        }
    };
    Ok(rows)
}

pub async fn cursor_match_exists_for_user(
    pool: &PgPool,
    user_id: Uuid,
    cursor: Uuid,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS(
          SELECT 1
          FROM vow.matches
          WHERE id = $2
            AND is_deleted = false
            AND (user_one_id = $1 OR user_two_id = $1)
        )
        "#,
    )
    .bind(user_id)
    .bind(cursor)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}

/// Find an active (non-deleted) match between two users. Uses canonical order (min, max of UUIDs).
pub async fn find_active_match_between(
    pool: &PgPool,
    user_a: Uuid,
    user_b: Uuid,
) -> Result<Option<Match>, sqlx::Error> {
    let (u1, u2) = if user_a <= user_b {
        (user_a, user_b)
    } else {
        (user_b, user_a)
    };
    sqlx::query_as::<_, Match>(
        r#"
        SELECT id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at FROM vow.matches
        WHERE user_one_id = $1 AND user_two_id = $2 AND is_deleted = false
        "#,
    )
    .bind(u1)
    .bind(u2)
    .fetch_optional(pool)
    .await
}

pub async fn create_match(
    pool: &PgPool,
    user_one_id: Uuid,
    user_two_id: Uuid,
    match_score: f64,
) -> Result<Match, sqlx::Error> {
    sqlx::query_as::<_, Match>(
        r#"
        INSERT INTO vow.matches (user_one_id, user_two_id, match_score)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(user_one_id)
    .bind(user_two_id)
    .bind(match_score)
    .fetch_one(pool)
    .await
}

/// Soft delete a match by id for a given user (user_one or user_two).
pub async fn soft_delete_match(
    pool: &PgPool,
    match_id: Uuid,
    user_id: Uuid,
) -> Result<Match, sqlx::Error> {
    sqlx::query_as::<_, Match>(
        r#"
        UPDATE vow.matches
        SET is_deleted = true, updated_at = now()
        WHERE id = $1
          AND is_deleted = false
          AND (user_one_id = $2 OR user_two_id = $2)
        RETURNING *
        "#,
    )
    .bind(match_id)
    .bind(user_id)
    .fetch_one(pool)
    .await
}
