//! vow.messages and message_reactions

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Message, MessageReaction};

pub async fn get_message_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Message>, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        "SELECT id, match_id, sender_id, parent_message_id, metadata, content_type, body, is_edited, edit_history, sent_at, delivered_at, read_at, edited_at FROM vow.messages WHERE id = $1",
    )
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_messages_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Message>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, Message>(
        "SELECT id, match_id, sender_id, parent_message_id, metadata, content_type, body, is_edited, edit_history, sent_at, delivered_at, read_at, edited_at FROM vow.messages WHERE id = ANY($1)",
    )
        .bind(ids)
        .fetch_all(pool)
        .await?;
    let map: std::collections::HashMap<Uuid, Message> =
        rows.into_iter().map(|m| (m.id, m)).collect();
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
                "SELECT id, match_id, sender_id, parent_message_id, metadata, content_type, body, is_edited, edit_history, sent_at, delivered_at, read_at, edited_at FROM vow.messages WHERE match_id = $1 ORDER BY sent_at DESC NULLS LAST LIMIT $2",
            )
            .bind(match_id)
            .bind(limit)
            .fetch_all(pool)
            .await?
        }
        Some(c) => {
            sqlx::query_as::<_, Message>(
                r#"
                SELECT id, match_id, sender_id, parent_message_id, metadata, content_type, body, is_edited, edit_history, sent_at, delivered_at, read_at, edited_at FROM vow.messages
                WHERE match_id = $1 AND (sent_at, id) < (
                  (SELECT sent_at FROM vow.messages WHERE id = $2 AND match_id = $1),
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

pub async fn cursor_message_exists_for_match(
    pool: &PgPool,
    match_id: Uuid,
    cursor: Uuid,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS(
          SELECT 1
          FROM vow.messages
          WHERE id = $2
            AND match_id = $1
        )
        "#,
    )
    .bind(match_id)
    .bind(cursor)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}

pub async fn get_reactions_for_message(
    pool: &PgPool,
    message_id: Uuid,
) -> Result<Vec<MessageReaction>, sqlx::Error> {
    sqlx::query_as::<_, MessageReaction>(
        "SELECT message_id, user_id, emoji, created_at FROM vow.message_reactions WHERE message_id = $1",
    )
    .bind(message_id)
    .fetch_all(pool)
    .await
}

pub async fn get_reactions_for_message_ids(
    pool: &PgPool,
    message_ids: &[Uuid],
) -> Result<Vec<MessageReaction>, sqlx::Error> {
    if message_ids.is_empty() {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, MessageReaction>(
        "SELECT message_id, user_id, emoji, created_at FROM vow.message_reactions WHERE message_id = ANY($1)",
    )
    .bind(message_ids)
    .fetch_all(pool)
    .await
}

pub async fn get_last_messages_for_match_ids(
    pool: &PgPool,
    match_ids: &[Uuid],
) -> Result<Vec<Message>, sqlx::Error> {
    if match_ids.is_empty() {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, Message>(
        r#"
        SELECT DISTINCT ON (match_id)
          id, match_id, sender_id, parent_message_id, metadata, content_type, body,
          is_edited, edit_history, sent_at, delivered_at, read_at, edited_at
        FROM vow.messages
        WHERE match_id = ANY($1)
        ORDER BY match_id, sent_at DESC NULLS LAST, id DESC
        "#,
    )
    .bind(match_ids)
    .fetch_all(pool)
    .await
}

pub async fn create_message(
    pool: &PgPool,
    match_id: Uuid,
    sender_id: Uuid,
    parent_message_id: Option<Uuid>,
    content_type: Option<crate::domain::ContentType>,
    body: Option<&str>,
    metadata: Option<&serde_json::Value>,
) -> Result<Message, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO vow.messages (match_id, sender_id, parent_message_id, content_type, body, metadata)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#,
    )
    .bind(match_id)
    .bind(sender_id)
    .bind(parent_message_id)
    .bind(content_type)
    .bind(body)
    .bind(metadata)
    .fetch_one(pool)
    .await
}

pub async fn update_message(
    pool: &PgPool,
    message_id: Uuid,
    body: &str,
    edit_history: &serde_json::Value,
) -> Result<Message, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        "UPDATE vow.messages SET body = $1, is_edited = true, edit_history = $2, edited_at = now() WHERE id = $3 RETURNING *",
    )
    .bind(body)
    .bind(edit_history)
    .bind(message_id)
    .fetch_one(pool)
    .await
}

pub async fn add_reaction(
    pool: &PgPool,
    message_id: Uuid,
    user_id: Uuid,
    emoji: &str,
) -> Result<MessageReaction, sqlx::Error> {
    sqlx::query_as::<_, MessageReaction>(
        "INSERT INTO vow.message_reactions (message_id, user_id, emoji) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(message_id)
    .bind(user_id)
    .bind(emoji)
    .fetch_one(pool)
    .await
}

/// Delete a message by id and return the deleted row.
pub async fn delete_message(pool: &PgPool, message_id: Uuid) -> Result<Message, sqlx::Error> {
    sqlx::query_as::<_, Message>("DELETE FROM vow.messages WHERE id = $1 RETURNING *")
        .bind(message_id)
        .fetch_one(pool)
        .await
}
