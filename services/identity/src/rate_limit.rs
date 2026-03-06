use redis::AsyncCommands;

pub async fn rate_limit_simple(
    conn: &mut redis::aio::MultiplexedConnection,
    key: &str,
    limit: i64,
    window_seconds: usize,
) -> anyhow::Result<bool> {
    let count: i64 = conn.incr(key, 1).await?;
    if count == 1 {
        let _: () = conn.expire(key, window_seconds as i64).await?;
    }

    Ok(count <= limit)
}
