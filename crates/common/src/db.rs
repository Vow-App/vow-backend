use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::PgPool;
use std::str::FromStr;

/// Builds the connection URL, optionally appending sslrootcert when SSL_ROOT_CERT is set.
pub(crate) fn connection_url(database_url: &str) -> String {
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
        .acquire_timeout(std::time::Duration::from_secs(25))
        .connect_with(opts)
        .await
        .map_err(|e| {
            let db_code = e
                .as_database_error()
                .and_then(|d| d.code())
                .map(|c| c.to_string());
            let kind_hint = match &e {
                sqlx::Error::Io(ioe) => format!(" (I/O: {})", ioe),
                sqlx::Error::Tls(tlse) => format!(" (TLS: {})", tlse),
                sqlx::Error::PoolTimedOut => " (pool timeout)".to_string(),
                sqlx::Error::Database(_) => db_code
                    .as_ref()
                    .map(|c| format!(" (Postgres code: {})", c))
                    .unwrap_or_else(|| " (database error without code)".to_string()),
                _ => String::new(),
            };
            anyhow::anyhow!(
                "Database connection failed{}. Check DATABASE_URL, password, TLS mode, and DB reachability.",
                kind_hint
            )
        })?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn connection_url_without_ssl() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::remove_var("SSL_ROOT_CERT");
        assert_eq!(
            connection_url("postgres://localhost/db"),
            "postgres://localhost/db"
        );
    }

    #[test]
    fn connection_url_with_ssl_no_question_mark() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::set_var("SSL_ROOT_CERT", "/path/to/cert");
        assert_eq!(
            connection_url("postgres://localhost/db"),
            "postgres://localhost/db?sslrootcert=/path/to/cert"
        );
        std::env::remove_var("SSL_ROOT_CERT");
    }

    #[test]
    fn connection_url_with_ssl_and_params() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::set_var("SSL_ROOT_CERT", "cert.pem");
        assert_eq!(
            connection_url("postgres://localhost/db?sslmode=require"),
            "postgres://localhost/db?sslmode=require&sslrootcert=cert.pem"
        );
        std::env::remove_var("SSL_ROOT_CERT");
    }

    #[tokio::test]
    async fn pg_pool_invalid_url_returns_err() {
        let res = pg_pool("not-a-valid-url", 1).await;
        assert!(res.is_err());
    }
}
