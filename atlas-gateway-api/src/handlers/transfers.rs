use crate::{
    auth::ValidatedUser,
    grpc_client::{ledger::RecordTransactionRequest, GrpcClient},
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use redis::Client as RedisClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct TransferPayload {
    pub from_account_id: String,
    pub to_account_id: String,
    pub amount: u64, // amount in minor units, e.g., cents
    pub currency: String,
    pub memo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, ToSchema)]
pub struct TransferResponsePayload {
    pub transaction_id: String,
    pub status: String,
}

pub use crate::handlers::AppState;

#[utoipa::path(
    post,
    path = "/v1/transfers",
    request_body = TransferPayload,
    security(
        ("bearerAuth" = [])
    ),
    params(
        ("X-Idempotency-Key" = String, Header, description = "Idempotency Key")
    ),
    responses(
        (status = 201, description = "Transfer successful", body = TransferResponsePayload),
        (status = 400, description = "Bad Request"),
        (status = 422, description = "Unprocessable Entity"),
        (status = 429, description = "Too Many Requests"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn execute_transfer(
    State(state): State<AppState>,
    headers: HeaderMap,
    _user: ValidatedUser,
    Json(payload): Json<TransferPayload>,
) -> Response {
    let idempotency_key = match headers.get("X-Idempotency-Key") {
        Some(key) => key.to_str().unwrap_or_default().to_string(),
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Missing X-Idempotency-Key header"})),
            )
                .into_response()
        }
    };

    if idempotency_key.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid X-Idempotency-Key header"})),
        )
            .into_response();
    }

    if payload.from_account_id == payload.to_account_id {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({"error": "Cannot transfer to the same account"})),
        )
            .into_response();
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
