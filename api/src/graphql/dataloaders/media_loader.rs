//! DataLoader pour Media : batch load par id (WHERE id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::Media;
use crate::error::AppError;
use crate::services::MediaService;

#[derive(Clone)]
pub struct MediaLoader {
    pub media_service: MediaService,
}

impl MediaLoader {
    pub fn new(media_service: MediaService) -> Self {
        Self { media_service }
    }
}

impl Loader<Uuid> for MediaLoader {
    type Value = Media;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let media = self
            .media_service
            .get_media_batch(keys)
            .await
            .map_err(Arc::new)?;
        Ok(media.into_iter().map(|m| (m.id, m)).collect())
    }
}
