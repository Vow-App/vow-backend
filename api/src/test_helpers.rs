//! Test helpers for integration tests. Require DATABASE_URL when running DB-dependent tests.

use sqlx::PgPool;

/// Returns a pool if DATABASE_URL is set and connection succeeds. Used to skip DB tests when no DB.
pub async fn test_pool() -> Option<PgPool> {
    let url = std::env::var("DATABASE_URL").ok()?;
    common::db::pg_pool(&url, 2).await.ok()
}
