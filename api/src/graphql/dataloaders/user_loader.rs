//! DataLoader pour User : batch load par id (WHERE id = ANY($1)).

use std::collections::HashMap;
use std::sync::Arc;

use async_graphql::dataloader::Loader;
use uuid::Uuid;

use crate::domain::User;
use crate::error::AppError;
use crate::services::UserService;

#[derive(Clone)]
pub struct UserLoader {
    pub user_service: UserService,
}

impl UserLoader {
    pub fn new(user_service: UserService) -> Self {
        Self { user_service }
    }
}

impl Loader<Uuid> for UserLoader {
    type Value = User;
    type Error = Arc<AppError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let users = self
            .user_service
            .get_users(keys)
            .await
            .map_err(Arc::new)?;
        Ok(users.into_iter().map(|u| (u.id, u)).collect())
    }
}
