use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::Match;
use crate::errors::AppError;

pub struct MatchingRepository {
    pool: PgPool,
}

impl MatchingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, match_record: &Match) -> Result<Match, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            INSERT INTO vow.matches (id, user_one_id, user_two_id, match_score, is_deleted, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#
        )
        .bind(match_record.id)
        .bind(match_record.user_one_id)
        .bind(match_record.user_two_id)
        .bind(match_record.match_score)
        .bind(match_record.is_deleted)
        .bind(match_record.created_at)
        .bind(match_record.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Match>, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            SELECT * FROM vow.matches 
            WHERE id = $1 AND is_deleted = false
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn find_by_users(&self, user_one_id: Uuid, user_two_id: Uuid) -> Result<Option<Match>, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            SELECT * FROM vow.matches 
            WHERE ((user_one_id = $1 AND user_two_id = $2) 
                OR (user_one_id = $2 AND user_two_id = $1))
              AND is_deleted = false
            "#
        )
        .bind(user_one_id)
        .bind(user_two_id)
        .bind(user_one_id)
        .bind(user_two_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_user_matches(
        &self,
        user_id: Uuid,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<Match>, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            SELECT * FROM vow.matches 
            WHERE (user_one_id = $1 OR user_two_id = $1)
              AND is_deleted = false
            ORDER BY created_at DESC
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

    pub async fn get_matches_with_profiles(
        &self,
        user_id: Uuid,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<(Match, crate::domain::models::Profile)>, AppError> {
        sqlx::query_as::<_, (Match, crate::domain::models::Profile)>(
            r#"
            SELECT 
                m.*,
                p.*
            FROM vow.matches m
            JOIN vow.profiles p ON (
                CASE 
                    WHEN m.user_one_id = $1 THEN p.user_id = m.user_two_id
                    ELSE p.user_id = m.user_one_id
                END
            )
            WHERE (m.user_one_id = $1 OR m.user_two_id = $1)
              AND m.is_deleted = false
            ORDER BY m.created_at DESC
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

    pub async fn update_match_score(&self, match_id: Uuid, new_score: f64) -> Result<Match, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            UPDATE vow.matches 
            SET match_score = $2, updated_at = $3
            WHERE id = $1 AND is_deleted = false
            RETURNING *
            "#
        )
        .bind(match_id)
        .bind(new_score)
        .bind(chrono::Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn soft_delete(&self, match_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE vow.matches 
            SET is_deleted = true, updated_at = $1
            WHERE id = $2
            "#
        )
        .bind(chrono::Utc::now())
        .bind(match_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }

    pub async fn get_match_count(&self, user_id: Uuid) -> Result<i64, AppError> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) FROM vow.matches 
            WHERE (user_one_id = $1 OR user_two_id = $1)
              AND is_deleted = false
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(count.unwrap_or(0))
    }

    pub async fn get_recent_matches(
        &self,
        user_id: Uuid,
        days: i32,
        limit: i32,
    ) -> Result<Vec<Match>, AppError> {
        sqlx::query_as::<_, Match>(
            r#"
            SELECT * FROM vow.matches 
            WHERE (user_one_id = $1 OR user_two_id = $1)
              AND is_deleted = false
              AND created_at >= NOW() - INTERVAL '$2 days'
            ORDER BY created_at DESC
            LIMIT $3
            "#
        )
        .bind(user_id)
        .bind(days)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn calculate_match_compatibility(
        &self,
        user_one_id: Uuid,
        user_two_id: Uuid,
    ) -> Result<f64, AppError> {
        let compatibility = sqlx::query_scalar!(
            r#"
            WITH user1_prefs AS (
                SELECT * FROM vow.lifestyle_preferences WHERE user_id = $1
            ),
            user2_prefs AS (
                SELECT * FROM vow.lifestyle_preferences WHERE user_id = $2
            ),
            user1_habits AS (
                SELECT * FROM vow.habits WHERE user_id = $1
            ),
            user2_habits AS (
                SELECT * FROM vow.habits WHERE user_id = $2
            )
            SELECT 
                -- Base compatibility score
                50.0 +
                -- Age compatibility (max 10 points)
                CASE 
                    WHEN ABS(EXTRACT(YEAR FROM AGE(p1.birth_date, p2.birth_date))) <= 5 THEN 10.0
                    WHEN ABS(EXTRACT(YEAR FROM AGE(p1.birth_date, p2.birth_date))) <= 10 THEN 5.0
                    ELSE 0.0
                END +
                -- Location compatibility (max 15 points)
                CASE 
                    WHEN p1.city = p2.city THEN 15.0
                    WHEN p1.country = p2.country THEN 10.0
                    ELSE 0.0
                END +
                -- Interest compatibility (max 15 points)
                CASE 
                    WHEN p1.interests IS NOT NULL AND p2.interests IS NOT NULL THEN 15.0
                    ELSE 0.0
                END +
                -- Lifestyle compatibility (max 10 points)
                CASE 
                    WHEN user1_prefs.relationship_intent = user2_prefs.relationship_intent THEN 5.0
                    ELSE 0.0
                END +
                CASE 
                    WHEN array_length(user1_prefs.sexual_orientation, 1) > 0 
                     AND user2_prefs.gender = ANY(user1_prefs.sexual_orientation) THEN 5.0
                    ELSE 0.0
                END as compatibility_score
            FROM vow.profiles p1
            JOIN vow.profiles p2 ON p1.user_id = $1 AND p2.user_id = $2
            LEFT JOIN user1_prefs ON true
            LEFT JOIN user2_prefs ON true
            "#,
            user_one_id,
            user_two_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(compatibility.unwrap_or(50.0))
    }

    pub async fn get_match_statistics(&self, user_id: Uuid) -> Result<serde_json::Value, AppError> {
        let stats = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) as total_matches,
                COUNT(CASE WHEN created_at >= NOW() - INTERVAL '7 days' THEN 1 END) as matches_last_week,
                COUNT(CASE WHEN created_at >= NOW() - INTERVAL '30 days' THEN 1 END) as matches_last_month,
                AVG(match_score) as average_match_score,
                MAX(created_at) as last_match_date
            FROM vow.matches 
            WHERE (user_one_id = $1 OR user_two_id = $1)
              AND is_deleted = false
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)?;

        let result = serde_json::json!({
            "total_matches": stats.total_matches,
            "matches_last_week": stats.matches_last_week,
            "matches_last_month": stats.matches_last_month,
            "average_match_score": stats.average_match_score,
            "last_match_date": stats.last_match_date
        });

        Ok(result)
    }
}
