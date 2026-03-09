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
