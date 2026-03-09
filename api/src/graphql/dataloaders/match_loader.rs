//! DataLoader pour Match : batch load par id (WHERE id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::Match;
use crate::error::AppError;
use crate::services::MatchService;

#[derive(Clone)]
pub struct MatchLoader {
    pub match_service: MatchService,
}

impl MatchLoader {
    pub fn new(match_service: MatchService) -> Self {
        Self { match_service }
    }
}

impl Loader<Uuid> for MatchLoader {
    type Value = Match;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let matches = self
            .match_service
            .get_matches(keys)
            .await
            .map_err(Arc::new)?;
        Ok(matches.into_iter().map(|m| (m.id, m)).collect())
    }
}
