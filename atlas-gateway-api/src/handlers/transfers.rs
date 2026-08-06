use crate::{
    auth::ValidatedUser,
    grpc_client::{ledger::RecordTransactionRequest, GrpcClient},
    idempotency::{check_idempotency, save_idempotency},
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use redis::Client as RedisClient;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct TransferPayload {
    pub from_account_id: String,
    pub to_account_id: String,
    pub amount: u64, // amount in minor units, e.g., cents
    pub currency: String,
    pub memo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TransferResponsePayload {
    pub transaction_id: String,
    pub status: String,
}

pub use crate::handlers::AppState;

pub async fn execute_transfer(
    State(state): State<AppState>,
    headers: HeaderMap,
    _user: ValidatedUser,
    Json(payload): Json<TransferPayload>,
) -> Response {
    let idempotency_key = match headers.get("Idempotency-Key") {
        Some(key) => key.to_str().unwrap_or_default().to_string(),
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Missing Idempotency-Key header"})),
            )
                .into_response()
        }
    };

    if idempotency_key.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid Idempotency-Key header"})),
        )
            .into_response();
    }

    // 1. Check idempotency
    let cache_key = format!("transfer:idemp:{}", idempotency_key);
    match check_idempotency::<TransferResponsePayload>(&state.redis_client, &cache_key).await {
        Ok(Some(cached_response)) => {
            tracing::info!("Returning cached response for idempotency key: {}", idempotency_key);
            return (StatusCode::OK, Json(cached_response)).into_response();
        }
        Ok(None) => {}
        Err(e) => {
            tracing::error!("Redis error checking idempotency: {:?}", e);
            // proceed or fail depending on strictness. Let's fail secure.
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Internal server error checking cache"})),
            )
                .into_response();
        }
    }

    // 2. Call Core Ledger
    let mut client = state.grpc_client.client.clone();
    let request = tonic::Request::new(RecordTransactionRequest {
        idempotency_key: idempotency_key.clone(),
        source_account_id: payload.from_account_id,
        destination_account_id: payload.to_account_id,
        amount: payload.amount.to_string(),
        currency: payload.currency,
        description: payload.memo.unwrap_or_default(),
    });

    match client.record_transaction(request).await {
        Ok(response) => {
            let inner = response.into_inner();
            let res = TransferResponsePayload {
                transaction_id: inner.transaction_id,
                status: inner.status,
            };
            
            // 3. Cache response
            if let Err(e) = save_idempotency(&state.redis_client, &cache_key, &res).await {
                tracing::error!("Failed to cache response in Redis: {:?}", e);
            }

            (StatusCode::CREATED, Json(res)).into_response()
        }
        Err(e) => {
            tracing::error!("gRPC record_transaction failed: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Transfer failed"})),
            )
                .into_response()
        }
    }
}
