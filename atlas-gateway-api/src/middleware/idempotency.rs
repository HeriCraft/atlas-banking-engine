use axum::{
    body::{Body, Bytes},
    extract::{Request, State},
    http::{HeaderMap, StatusCode, Method},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use http_body_util::BodyExt;
use redis::AsyncCommands;
use crate::handlers::AppState;

pub async fn idempotency_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Only apply to state-mutating requests
    if req.method() == Method::GET || req.method() == Method::OPTIONS {
        return Ok(next.run(req).await);
    }

    let idempotency_key = match headers.get("X-Idempotency-Key") {
        Some(key) => key.to_str().unwrap_or_default().to_string(),
        None => {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Missing X-Idempotency-Key header"})),
            )
                .into_response());
        }
    };

    if idempotency_key.is_empty() {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid X-Idempotency-Key header"})),
        )
            .into_response());
    }

    let cache_key = format!("idemp:{}", idempotency_key);
    let mut con = match state.redis_client.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let cached: Option<String> = con.get(&cache_key).await.unwrap_or(None);
    if let Some(cached_resp_json) = cached {
        tracing::info!("Returning cached response for X-Idempotency-Key: {}", idempotency_key);
        // We assume cached responses are valid JSON representing the response payload
        // This is a simplified approach; in production, you'd cache status code + headers too.
        if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&cached_resp_json) {
            return Ok((StatusCode::OK, Json(json_val)).into_response());
        }
    }

    // Call the next handler
    let res = next.run(req).await;

    // Only cache successful responses (e.g. 2xx)
    if res.status().is_success() {
        let (parts, body) = res.into_parts();
        
        let bytes = body.collect().await.map(|c| c.to_bytes()).unwrap_or_else(|_| Bytes::new());
        if let Ok(json_str) = String::from_utf8(bytes.to_vec()) {
            let _: () = con.set_ex(&cache_key, json_str, 86400).await.unwrap_or(());
        }
        
        // Reconstruct response
        let res = Response::from_parts(parts, Body::from(bytes));
        return Ok(res);
    }

    Ok(res)
}
