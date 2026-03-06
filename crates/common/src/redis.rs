pub type RedisConn = redis::aio::MultiplexedConnection;

pub async fn redis_conn(redis_url: &str) -> anyhow::Result<RedisConn> {
    let client = redis::Client::open(redis_url)?;
    let conn = client.get_multiplexed_async_connection().await?;
    Ok(conn)
}
