use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use redis::AsyncCommands;
use std::net::SocketAddr;
use crate::handlers::AppState;

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Basic IP-based rate limiting
    let ip = req
        .extensions()
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().to_string())
        .unwrap_or_else(|| "unknown_ip".to_string());

    let current_minute = chrono::Utc::now().timestamp() / 60;
    let cache_key = format!("rate_limit:{}:{}", ip, current_minute);

    let mut con = match state.redis_client.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let count: i32 = con.incr(&cache_key, 1).await.unwrap_or(1);
    if count == 1 {
        let _: () = con.expire(&cache_key, 60).await.unwrap_or(());
    }

    let max_requests = 100; // 100 requests per minute
    if count > max_requests {
        tracing::warn!("Rate limit exceeded for IP: {}", ip);
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({"error": "Rate limit exceeded"})),
        )
            .into_response());
    }

    Ok(next.run(req).await)
}
