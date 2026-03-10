//! vow.subscriptions repository

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Subscription;

pub async fn get_subscription_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Subscription>, sqlx::Error> {
    sqlx::query_as::<_, Subscription>("SELECT * FROM vow.subscriptions WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_active_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Subscription>, sqlx::Error> {
    sqlx::query_as::<_, Subscription>(
        "SELECT * FROM vow.subscriptions WHERE user_id = $1 AND status = 'activated'::vow.subscription_status_enum AND expires_at > now() ORDER BY expires_at DESC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn get_subscriptions_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<Subscription>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows =
        sqlx::query_as::<_, Subscription>("SELECT * FROM vow.subscriptions WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(pool)
            .await?;
    let map: std::collections::HashMap<Uuid, Subscription> =
        rows.into_iter().map(|s| (s.id, s)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

/// Delete a subscription by id and owner. Returns the deleted subscription.
pub async fn delete_subscription(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
) -> Result<Subscription, sqlx::Error> {
    sqlx::query_as::<_, Subscription>(
        "DELETE FROM vow.subscriptions WHERE id = $1 AND user_id = $2 RETURNING *",
    )
    .bind(id)
    .bind(user_id)
    .fetch_one(pool)
    .await
}
