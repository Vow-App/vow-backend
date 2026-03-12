//! DataLoader pour Profile : batch load par user_id (WHERE user_id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::Profile;
use crate::error::AppError;
use crate::services::ProfileService;

#[derive(Clone)]
pub struct ProfileLoader {
    pub profile_service: ProfileService,
}

impl ProfileLoader {
    pub fn new(profile_service: ProfileService) -> Self {
        Self { profile_service }
    }
}

impl Loader<Uuid> for ProfileLoader {
    type Value = Profile;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let profiles = self
            .profile_service
            .get_profiles(keys)
            .await
            .map_err(Arc::new)?;
        Ok(profiles.into_iter().map(|p| (p.user_id, p)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_empty_map_when_keys_empty() {
        // Use a ProfileService that will never be called because keys is empty.
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let svc = ProfileService::new(pool);
        let loader = ProfileLoader::new(svc);

        let keys: Vec<Uuid> = Vec::new();
        let res = loader.load(&keys).await.unwrap();
        assert!(res.is_empty());
    }

    #[tokio::test]
    async fn load_propagates_error_from_service_as_arc_app_error() {
        // Use an invalid URL so that underlying queries fail, exercising the error path.
        let pool = sqlx::PgPool::connect_lazy("postgres://invalid/test").unwrap();
        let svc = ProfileService::new(pool);
        let loader = ProfileLoader::new(svc);

        let keys = vec![Uuid::new_v4()];
        let err = loader.load(&keys).await.err().expect("error");
        assert!(matches!(&*err, AppError::Internal(_)));
    }
}
