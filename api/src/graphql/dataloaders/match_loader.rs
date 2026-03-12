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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_empty_map_when_keys_empty() {
        // Use a MatchService that will never be called because keys is empty.
        // We can construct it with a dummy pool using PgPool::connect_lazy.
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let svc = MatchService::new(pool);
        let loader = MatchLoader::new(svc);

        let keys: Vec<Uuid> = Vec::new();
        let res = loader.load(&keys).await.unwrap();
        assert!(res.is_empty());
    }

    #[tokio::test]
    async fn load_propagates_error_from_service_as_arc_app_error() {
        // Use a clearly invalid URL so that get_matches_by_ids will fail,
        // exercising the error → Arc<AppError> mapping branch.
        let pool = sqlx::PgPool::connect_lazy("postgres://invalid/test").unwrap();
        let svc = MatchService::new(pool);
        let loader = MatchLoader::new(svc);

        let keys = vec![Uuid::new_v4()];
        let err = loader.load(&keys).await.err().expect("error");
        // Just ensure we got an AppError wrapped in Arc and not some panic.
        assert!(matches!(&*err, AppError::Internal(_)));
    }
}
