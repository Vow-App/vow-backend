//! Test helpers for integration tests. Require DATABASE_URL when running DB-dependent tests.

use sqlx::PgPool;

/// Returns a pool if DATABASE_URL is set and connection succeeds. Used to skip DB tests when no DB.
pub async fn test_pool() -> Option<PgPool> {
    let url = std::env::var("DATABASE_URL").ok()?;
    common::db::pg_pool(&url, 2).await.ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    static ENV_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

    fn env_lock() -> &'static tokio::sync::Mutex<()> {
        ENV_LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
    }

    fn clear_database_url() {
        std::env::remove_var("DATABASE_URL");
    }

    #[tokio::test]
    async fn test_pool_none_when_database_url_missing() {
        let _g = env_lock().lock().await;
        clear_database_url();
        let pool = test_pool().await;
        assert!(pool.is_none());
    }

    #[tokio::test]
    async fn test_pool_none_when_database_url_invalid() {
        let _g = env_lock().lock().await;
        std::env::set_var("DATABASE_URL", "not-a-valid-url");
        let pool = test_pool().await;
        assert!(pool.is_none());
        clear_database_url();
    }
}
