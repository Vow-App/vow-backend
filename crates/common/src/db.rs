use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::PgPool;
use std::str::FromStr;

/// Builds the connection URL, optionally appending sslrootcert when SSL_ROOT_CERT is set.
fn connection_url(database_url: &str) -> String {
    let Some(ssl_root) = std::env::var("SSL_ROOT_CERT")
        .ok()
        .filter(|s| !s.is_empty())
    else {
        return database_url.to_string();
    };
    let separator = if database_url.contains('?') { '&' } else { '?' };
    format!("{}{}sslrootcert={}", database_url, separator, ssl_root)
}

/// Creates a Postgres pool. Uses statement_cache_capacity(0) for compatibility with
/// Supabase transaction pooler (port 6543), which does not support prepared statements.
pub async fn pg_pool(database_url: &str, max_connections: u32) -> anyhow::Result<PgPool> {
    let url = connection_url(database_url);
    let opts =
        PgConnectOptions::from_str(&url).map_err(|_| anyhow::anyhow!("Invalid DATABASE_URL"))?;
    let opts = opts.statement_cache_capacity(0);
    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect_with(opts)
        .await
        .map_err(|e| {
            // Avoid displaying the full sqlx error (non-UTF-8 message can panic in sqlx 0.7).
            // Only use the error code (e.g. 28P01 = auth failed) if available.
            let hint = e
                .as_database_error()
                .and_then(|d| d.code())
                .map(|c| format!(" (Postgres code: {})", c))
                .unwrap_or_default();
            anyhow::anyhow!(
                "Database connection failed{}. Check DATABASE_URL, password, and that the DB is reachable.",
                hint
            )
        })?;
    Ok(pool)
}
