use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

pub async fn check_idempotency<T: for<'de> Deserialize<'de>>(
    redis_client: &redis::Client,
    key: &str,
) -> Result<Option<T>, redis::RedisError> {
    let mut con = redis_client.get_multiplexed_async_connection().await?;
    let cached: Option<String> = con.get(key).await?;

    if let Some(json) = cached {
        if let Ok(res) = serde_json::from_str(&json) {
            return Ok(Some(res));
        }
    }
    Ok(None)
}

pub async fn save_idempotency<T: Serialize>(
    redis_client: &redis::Client,
    key: &str,
    response: &T,
) -> Result<(), redis::RedisError> {
    let mut con = redis_client.get_multiplexed_async_connection().await?;
    let json = serde_json::to_string(response).unwrap_or_default();
    // Cache for 24 hours (86400 seconds)
    con.set_ex(key, json, 86400).await?;
    Ok(())
}
