use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{Action, TopPick};
use crate::domain::enums::{ActionType, Origin};
use crate::errors::AppError;

pub struct InteractionRepository {
    pool: PgPool,
}

impl InteractionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Action methods
    pub async fn create_action(&self, action: &Action) -> Result<Action, AppError> {
        sqlx::query_as::<_, Action>(
            r#"
            INSERT INTO vow.actions (id, actor_id, target_id, action_type, origin, metadata, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#
        )
        .bind(action.id)
        .bind(action.actor_id)
        .bind(action.target_id)
        .bind(action.action_type)
        .bind(action.origin)
        .bind(action.metadata)
        .bind(action.created_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_action(&self, actor_id: Uuid, target_id: Uuid, action_type: ActionType) -> Result<Option<Action>, AppError> {
        sqlx::query_as::<_, Action>(
            r#"
            SELECT * FROM vow.actions 
            WHERE actor_id = $1 AND target_id = $2 AND action_type = $3
            ORDER BY created_at DESC
            LIMIT 1
            "#
        )
        .bind(actor_id)
        .bind(target_id)
        .bind(action_type)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_user_actions(
        &self,
        actor_id: Uuid,
        action_type: Option<ActionType>,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<Action>, AppError> {
        let query = if let Some(action_type) = action_type {
            sqlx::query_as::<_, Action>(
                r#"
                SELECT * FROM vow.actions 
                WHERE actor_id = $1 AND action_type = $2
                ORDER BY created_at DESC
                LIMIT $3 OFFSET $4
                "#
            )
            .bind(actor_id)
            .bind(action_type)
            .bind(limit)
            .bind(offset)
        } else {
            sqlx::query_as::<_, Action>(
                r#"
                SELECT * FROM vow.actions 
                WHERE actor_id = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#
            )
            .bind(actor_id)
            .bind(limit)
            .bind(offset)
        };

        query.fetch_all(&self.pool).await.map_err(AppError::from)
    }

    pub async fn get_received_actions(
        &self,
        target_id: Uuid,
        action_type: Option<ActionType>,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<Action>, AppError> {
        let query = if let Some(action_type) = action_type {
            sqlx::query_as::<_, Action>(
                r#"
                SELECT * FROM vow.actions 
                WHERE target_id = $1 AND action_type = $2
                ORDER BY created_at DESC
                LIMIT $3 OFFSET $4
                "#
            )
            .bind(target_id)
            .bind(action_type)
            .bind(limit)
            .bind(offset)
        } else {
            sqlx::query_as::<_, Action>(
                r#"
                SELECT * FROM vow.actions 
                WHERE target_id = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#
            )
            .bind(target_id)
            .bind(limit)
            .bind(offset)
        };

        query.fetch_all(&self.pool).await.map_err(AppError::from)
    }

    pub async fn delete_action(&self, action_id: Uuid, actor_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM vow.actions 
            WHERE id = $1 AND actor_id = $2
            "#
        )
        .bind(action_id)
        .bind(actor_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn get_mutual_likes(&self, user_id: Uuid) -> Result<Vec<Uuid>, AppError> {
        sqlx::query_as::<_, Uuid>(
            r#"
            SELECT DISTINCT a1.target_id as matched_user_id
            FROM vow.actions a1
            JOIN vow.actions a2 ON a1.target_id = a2.actor_id AND a1.actor_id = a2.target_id
            WHERE a1.action_type = 'like' 
              AND a2.action_type = 'like'
              AND a1.actor_id = $1
              AND a1.created_at > NOW() - INTERVAL '30 days'
              AND a2.created_at > NOW() - INTERVAL '30 days'
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_action_stats(&self, user_id: Uuid, days: i32) -> Result<serde_json::Value, AppError> {
        let stats = sqlx::query!(
            r#"
            SELECT 
                action_type,
                COUNT(*) as count,
                DATE(created_at) as date
            FROM vow.actions 
            WHERE actor_id = $1 
              AND created_at >= NOW() - INTERVAL '$2 days'
            GROUP BY action_type, DATE(created_at)
            ORDER BY date DESC
            "#,
            user_id,
            days
        )
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut result = serde_json::Map::new();
        for stat in stats {
            let date = stat.date.to_string();
            let action_type = stat.action_type;
            let count = stat.count;

            if !result.contains_key(&date) {
                result.insert(date.clone(), serde_json::Value::Object(serde_json::Map::new()));
            }

            if let Some(date_obj) = result.get_mut(&date) {
                if let serde_json::Value::Object(ref mut map) = date_obj {
                    map.insert(action_type, serde_json::Value::Number(count.into()));
                }
            }
        }

        Ok(serde_json::Value::Object(result))
    }

    // Top Picks methods
    pub async fn add_top_pick(&self, user_id: Uuid, suggested_user_id: Uuid) -> Result<TopPick, AppError> {
        sqlx::query_as::<_, TopPick>(
            r#"
            INSERT INTO vow.top_picks (user_id, suggested_user_id, created_at)
            VALUES ($1, $2, $3)
            ON CONFLICT (user_id, suggested_user_id) 
            DO UPDATE SET created_at = EXCLUDED.created_at
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(suggested_user_id)
        .bind(chrono::Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_top_picks(&self, user_id: Uuid, limit: i32, offset: i32) -> Result<Vec<TopPick>, AppError> {
        sqlx::query_as::<_, TopPick>(
            r#"
            SELECT tp.*, p.full_name, p.bio, p.birth_date, p.gender
            FROM vow.top_picks tp
            JOIN vow.profiles p ON tp.suggested_user_id = p.user_id
            JOIN vow.users u ON tp.suggested_user_id = u.id
            WHERE tp.user_id = $1 
              AND u.is_deleted = false
            ORDER BY tp.created_at DESC
            LIMIT $2 OFFSET $3
            "#
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn remove_top_pick(&self, user_id: Uuid, suggested_user_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM vow.top_picks 
            WHERE user_id = $1 AND suggested_user_id = $2
            "#
        )
        .bind(user_id)
        .bind(suggested_user_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn clear_top_picks(&self, user_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM vow.top_picks 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn get_top_picks_count(&self, user_id: Uuid) -> Result<i64, AppError> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) FROM vow.top_picks 
            WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(count.unwrap_or(0))
    }
}
