//! vow.media repository

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::Media;

pub async fn get_media_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Media>, sqlx::Error> {
    sqlx::query_as::<_, Media>("SELECT id, user_id, url, type, is_validated, blur_rate, position, created_at, updated_at FROM vow.media WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_media_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Media>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Media>("SELECT id, user_id, url, type, is_validated, blur_rate, position, created_at, updated_at FROM vow.media WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let map: std::collections::HashMap<Uuid, Media> = rows.into_iter().map(|m| (m.id, m)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

pub async fn get_media_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Media>, sqlx::Error> {
    sqlx::query_as::<_, Media>(
        "SELECT id, user_id, url, type, is_validated, blur_rate, position, created_at, updated_at FROM vow.media WHERE user_id = $1 ORDER BY position",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
