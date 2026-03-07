use async_graphql::dataloader::DataLoader;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use futures_util::future::{BoxFuture, FutureExt};
use sqlx::PgPool;

use crate::domain::models::{User, Profile, Match, Message, Media};
use crate::errors::AppError;

// User DataLoader
pub struct UserLoader {
    pool: PgPool,
}

impl UserLoader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_users(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, User>, AppError> {
        let users = sqlx::query_as!(
            r#"
            SELECT * FROM vow.users 
            WHERE id = ANY($1) AND is_deleted = false
            "#
        )
        .bind(user_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut user_map = HashMap::new();
        for user in users {
            user_map.insert(user.id, user);
        }

        Ok(user_map)
    }
}

// Profile DataLoader
pub struct ProfileLoader {
    pool: PgPool,
}

impl ProfileLoader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_profiles(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, Profile>, AppError> {
        let profiles = sqlx::query_as!(
            r#"
            SELECT * FROM vow.profiles 
            WHERE user_id = ANY($1)
            "#
        )
        .bind(user_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut profile_map = HashMap::new();
        for profile in profiles {
            profile_map.insert(profile.user_id, profile);
        }

        Ok(profile_map)
    }
}

// Match DataLoader
pub struct MatchLoader {
    pool: PgPool,
}

impl MatchLoader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_matches(&self, match_ids: &[Uuid]) -> Result<HashMap<Uuid, Match>, AppError> {
        let matches = sqlx::query_as!(
            r#"
            SELECT * FROM vow.matches 
            WHERE id = ANY($1) AND is_deleted = false
            "#
        )
        .bind(match_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut match_map = HashMap::new();
        for m in matches {
            match_map.insert(m.id, m);
        }

        Ok(match_map)
    }

    pub async fn load_user_matches(&self, user_id: Uuid) -> Result<Vec<Match>, AppError> {
        let matches = sqlx::query_as!(
            r#"
            SELECT * FROM vow.matches 
            WHERE (user_one_id = $1 OR user_two_id = $1)
              AND is_deleted = false
            ORDER BY created_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(matches)
    }
}

// Message DataLoader
pub struct MessageLoader {
    pool: PgPool,
}

impl MessageLoader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_messages(&self, message_ids: &[Uuid]) -> Result<HashMap<Uuid, Message>, AppError> {
        let messages = sqlx::query_as!(
            r#"
            SELECT * FROM vow.messages 
            WHERE id = ANY($1)
            ORDER BY sent_at ASC
            "#
        )
        .bind(message_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut message_map = HashMap::new();
        for message in messages {
            message_map.insert(message.id, message);
        }

        Ok(message_map)
    }

    pub async fn load_conversation_messages(
        &self,
        match_id: Uuid,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<Message>, AppError> {
        let messages = sqlx::query_as!(
            r#"
            SELECT * FROM vow.messages 
            WHERE match_id = $1
            ORDER BY sent_at DESC
            LIMIT $2 OFFSET $3
            "#
        )
        .bind(match_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(messages)
    }
}

// Media DataLoader
pub struct MediaLoader {
    pool: PgPool,
}

impl MediaLoader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_user_media(&self, user_id: Uuid) -> Result<Vec<Media>, AppError> {
        let media = sqlx::query_as!(
            r#"
            SELECT * FROM vow.media 
            WHERE user_id = $1
            ORDER BY position ASC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(media)
    }

    pub async fn load_media(&self, media_ids: &[Uuid]) -> Result<HashMap<Uuid, Media>, AppError> {
        let media_items = sqlx::query_as!(
            r#"
            SELECT * FROM vow.media 
            WHERE id = ANY($1)
            ORDER BY position ASC
            "#
        )
        .bind(media_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)?;

        let mut media_map = HashMap::new();
        for media in media_items {
            media_map.insert(media.id, media);
        }

        Ok(media_map)
    }
}

// DataLoader trait implementations for async-graphql
impl async_graphql::dataloader::Loader<Uuid> for UserLoader {
    type Value = User;
    type Error = AppError;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.load_users(keys).await
    }
}

impl async_graphql::dataloader::Loader<Uuid> for ProfileLoader {
    type Value = Profile;
    type Error = AppError;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.load_profiles(keys).await
    }
}

impl async_graphql::dataloader::Loader<Uuid> for MatchLoader {
    type Value = Match;
    type Error = AppError;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.load_matches(keys).await
    }
}

impl async_graphql::dataloader::Loader<Uuid> for MessageLoader {
    type Value = Message;
    type Error = AppError;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.load_messages(keys).await
    }
}

impl async_graphql::dataloader::Loader<Uuid> for MediaLoader {
    type Value = Vec<Media>;
    type Error = AppError;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let mut media_map = HashMap::new();
        for user_id in keys {
            let media = self.load_user_media(*user_id).await?;
            media_map.insert(*user_id, media);
        }
        Ok(media_map)
    }
}
