//! vow.actions repository

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Action;

pub async fn get_action_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Action>, sqlx::Error> {
    sqlx::query_as::<_, Action>("SELECT * FROM vow.actions WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn create(
    pool: &PgPool,
    actor_id: Uuid,
    target_id: Uuid,
    action_type: crate::domain::ActionType,
    origin: crate::domain::Origin,
    metadata: Option<serde_json::Value>,
) -> Result<Action, sqlx::Error> {
    let row = sqlx::query_as::<_, Action>(
        r#"
        INSERT INTO vow.actions (actor_id, target_id, action_type, origin, metadata)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
    )
    .bind(actor_id)
    .bind(target_id)
    .bind(action_type)
    .bind(origin)
    .bind(metadata)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

/// Returns true if there exists at least one action of type Like or SuperLike from actor_id to target_id.
pub async fn exists_like_or_superlike_from_to(
    pool: &PgPool,
    actor_id: Uuid,
    target_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS(
            SELECT 1 FROM vow.actions
            WHERE actor_id = $1 AND target_id = $2
              AND action_type IN ('like', 'super_like')
        )
        "#,
    )
    .bind(actor_id)
    .bind(target_id)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

/// Delete an action by id and actor. Returns the deleted action.
pub async fn delete_action(pool: &PgPool, id: Uuid, actor_id: Uuid) -> Result<Action, sqlx::Error> {
    let row = sqlx::query_as::<_, Action>(
        r#"
        DELETE FROM vow.actions
        WHERE id = $1 AND actor_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(actor_id)
    .fetch_one(pool)
    .await?;
    Ok(row)
}
