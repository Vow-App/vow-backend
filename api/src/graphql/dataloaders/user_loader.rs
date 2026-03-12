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
        let users = self.user_service.get_users(keys).await.map_err(Arc::new)?;
        Ok(users.into_iter().map(|u| (u.id, u)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_empty_map_when_keys_empty() {
        // Use a UserService that will never be called because keys is empty.
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let svc = UserService::new(pool);
        let loader = UserLoader::new(svc);

        let keys: Vec<Uuid> = Vec::new();
        let res = loader.load(&keys).await.unwrap();
        assert!(res.is_empty());
    }

    #[tokio::test]
    async fn load_propagates_error_from_service_as_arc_app_error() {
        // Use an invalid URL so that underlying queries fail, exercising the error path.
        let pool = sqlx::PgPool::connect_lazy("postgres://invalid/test").unwrap();
        let svc = UserService::new(pool);
        let loader = UserLoader::new(svc);

        let keys = vec![Uuid::new_v4()];
        let err = loader.load(&keys).await.err().expect("error");
        assert!(matches!(&*err, AppError::Internal(_)));
    }
}
