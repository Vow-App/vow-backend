//! vow.messages and message_reactions

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Message, MessageReaction};

pub async fn get_message_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Message>, sqlx::Error> {
    sqlx::query_as::<_, Message>("SELECT * FROM vow.messages WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_messages_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Message>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Message>("SELECT * FROM vow.messages WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let map: std::collections::HashMap<Uuid, Message> = rows.into_iter().map(|m| (m.id, m)).collect();
    Ok(ids.iter().filter_map(|id| map.get(id).cloned()).collect())
}

pub async fn get_messages_for_match(
    pool: &PgPool,
    match_id: Uuid,
    limit: i64,
    cursor: Option<Uuid>,
) -> Result<Vec<Message>, sqlx::Error> {
    let rows = match cursor {
        None => {
            sqlx::query_as::<_, Message>(
                "SELECT * FROM vow.messages WHERE match_id = $1 ORDER BY sent_at DESC NULLS LAST LIMIT $2",
            )
            .bind(match_id)
            .bind(limit)
            .fetch_all(pool)
            .await?
        }
        Some(c) => {
            sqlx::query_as::<_, Message>(
                r#"
                SELECT * FROM vow.messages
                WHERE match_id = $1 AND (sent_at, id) < (
                  (SELECT sent_at FROM vow.messages WHERE id = $2),
                  $2
                )
                ORDER BY sent_at DESC NULLS LAST LIMIT $3
                "#,
            )
            .bind(match_id)
            .bind(c)
            .bind(limit)
            .fetch_all(pool)
            .await?
        }
    };
    Ok(rows)
}

pub async fn get_reactions_for_message(pool: &PgPool, message_id: Uuid) -> Result<Vec<MessageReaction>, sqlx::Error> {
    sqlx::query_as::<_, MessageReaction>("SELECT * FROM vow.message_reactions WHERE message_id = $1")
        .bind(message_id)
        .fetch_all(pool)
        .await
}
