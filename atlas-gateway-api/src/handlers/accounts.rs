use crate::{
    auth::ValidatedUser,
    grpc_client::{ledger::CreateAccountRequest, GrpcClient},
};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateAccountPayload {
    pub owner_id: String,
    pub currency: String,
    pub account_type: Option<String>,
}

#[derive(Serialize)]
pub struct CreateAccountResponsePayload {
    pub account_id: String,
    pub status: String,
}

pub async fn create_account(
    State(state): State<crate::handlers::AppState>,
    _user: ValidatedUser,
    Json(payload): Json<CreateAccountPayload>,
) -> Response {
    let mut client = state.grpc_client.client.clone();

    let request = tonic::Request::new(CreateAccountRequest {
        tenant_id: payload.owner_id, // Map owner_id to tenant_id based on ledger.proto
        currency: payload.currency,
    });

    match client.create_account(request).await {
        Ok(response) => {
            let inner = response.into_inner();
            let res = CreateAccountResponsePayload {
                account_id: inner.account_id,
                status: inner.status,
            };
            (StatusCode::CREATED, Json(res)).into_response()
        }
        Err(e) => {
            tracing::error!("gRPC create_account failed: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to create account"})),
            )
                .into_response()
        }
    }
}
