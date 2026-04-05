//! Achievements, badges, blocked_contacts, daily_quotas, user_wallets, top_picks

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{DailyQuota, TopPick, UserWallet};

pub async fn get_daily_quota(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<DailyQuota>, sqlx::Error> {
    sqlx::query_as::<_, DailyQuota>("SELECT * FROM vow.daily_quotas WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// Count of like and super_like actions by this user today (UTC).
pub async fn count_like_superlike_today(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint
        FROM vow.actions
        WHERE actor_id = $1
          AND action_type IN ('like', 'super_like')
          AND (created_at AT TIME ZONE 'UTC')::date = (current_timestamp AT TIME ZONE 'UTC')::date
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn get_user_wallet(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<UserWallet>, sqlx::Error> {
    sqlx::query_as::<_, UserWallet>("SELECT * FROM vow.user_wallets WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn is_blocked(
    pool: &PgPool,
    user_id: Uuid,
    target_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM vow.actions WHERE actor_id = $1 AND target_id = $2 AND action_type = 'block'::vow.action_type_enum)",
    )
    .bind(user_id)
    .bind(target_id)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn get_top_picks_for_user(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<TopPick>, sqlx::Error> {
    sqlx::query_as::<_, TopPick>(
        "SELECT * FROM vow.top_picks WHERE user_id = $1 ORDER BY created_at DESC NULLS LAST LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_top_pick_candidate_ids_for_user(
    pool: &PgPool,
    user_id: Uuid,
    candidate_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    if candidate_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows: Vec<(Uuid,)> = sqlx::query_as(
        r#"
        SELECT suggested_user_id
        FROM vow.top_picks
        WHERE user_id = $1
          AND suggested_user_id = ANY($2)
        "#,
    )
    .bind(user_id)
    .bind(candidate_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}
