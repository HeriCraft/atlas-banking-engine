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
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CreateAccountPayload {
    pub owner_id: String,
    pub currency: String,
    pub account_type: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct CreateAccountResponsePayload {
    pub account_id: String,
    pub status: String,
}

#[utoipa::path(
    post,
    path = "/v1/accounts",
    request_body = CreateAccountPayload,
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 201, description = "Account created successfully", body = CreateAccountResponsePayload),
        (status = 500, description = "Internal Server Error")
    )
)]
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

// Helper to extract multipart for overrides
async fn handle_override_multipart(
    mut multipart: axum::extract::Multipart,
    storage: &crate::seaweedfs::SeaweedFsClient,
) -> Result<(String, String), Response> {
    let mut reason = String::new();
    let mut document_url = String::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        
        if name == "reason" {
            reason = field.text().await.unwrap_or_default();
        } else if name == "document" {
            let filename = field.file_name().unwrap_or("doc.pdf").to_string();
            let content_type = field.content_type().unwrap_or("application/pdf").to_string();
            let data = field.bytes().await.unwrap_or_default().to_vec();

            if !data.is_empty() {
                match storage.upload_file(filename, content_type, data).await {
                    Ok(url) => document_url = url,
                    Err(e) => {
                        tracing::error!("Failed to upload document: {}", e);
                        return Err((
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({"error": "File upload failed"})),
                        )
                            .into_response());
                    }
                }
            }
        }
    }

    if reason.is_empty() || document_url.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Missing required fields (reason, document)"})),
        )
            .into_response());
    }

    Ok((reason, document_url))
}

#[utoipa::path(
    post,
    path = "/v1/accounts/{id}/freeze",
    request_body(content_type = "multipart/form-data"),
    params(
        ("id" = String, Path, description = "Account ID")
    ),
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Account frozen successfully"),
        (status = 403, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn freeze_account_handler(
    State(state): State<crate::handlers::AppState>,
    user: ValidatedUser,
    axum::extract::Path(account_id): axum::extract::Path<String>,
    multipart: axum::extract::Multipart,
) -> Response {
    if user.0.role != "ADMIN" {
        return (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Unauthorized"}))).into_response();
    }

    let (reason, document_url) = match handle_override_multipart(multipart, &state.storage_client).await {
        Ok(data) => data,
        Err(err_response) => return err_response,
    };

    let mut client = state.grpc_client.client.clone();
    let req = tonic::Request::new(crate::grpc_client::ledger::AccountOverrideRequest {
        account_id,
        reason,
        document_url,
    });

    match client.freeze_account(req).await {
        Ok(res) => (StatusCode::OK, Json(serde_json::json!({"status": res.into_inner().status}))).into_response(),
        Err(e) => {
            tracing::error!("Freeze account failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Failed to freeze account"}))).into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/v1/accounts/{id}/unfreeze",
    request_body(content_type = "multipart/form-data"),
    params(
        ("id" = String, Path, description = "Account ID")
    ),
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Account unfrozen successfully"),
        (status = 403, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn unfreeze_account_handler(
    State(state): State<crate::handlers::AppState>,
    user: ValidatedUser,
    axum::extract::Path(account_id): axum::extract::Path<String>,
    multipart: axum::extract::Multipart,
) -> Response {
    if user.0.role != "ADMIN" {
        return (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Unauthorized"}))).into_response();
    }

    let (reason, document_url) = match handle_override_multipart(multipart, &state.storage_client).await {
        Ok(data) => data,
        Err(err_response) => return err_response,
    };

    let mut client = state.grpc_client.client.clone();
    let req = tonic::Request::new(crate::grpc_client::ledger::AccountOverrideRequest {
        account_id,
        reason,
        document_url,
    });

    match client.unfreeze_account(req).await {
        Ok(res) => (StatusCode::OK, Json(serde_json::json!({"status": res.into_inner().status}))).into_response(),
        Err(e) => {
            tracing::error!("Unfreeze account failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Failed to unfreeze account"}))).into_response()
        }
    }
}

#[utoipa::path(
    delete,
    path = "/v1/accounts/{id}",
    request_body(content_type = "multipart/form-data"),
    params(
        ("id" = String, Path, description = "Account ID")
    ),
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Account deleted successfully"),
        (status = 403, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn delete_account_handler(
    State(state): State<crate::handlers::AppState>,
    user: ValidatedUser,
    axum::extract::Path(account_id): axum::extract::Path<String>,
    multipart: axum::extract::Multipart,
) -> Response {
    if user.0.role != "ADMIN" {
        return (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Unauthorized"}))).into_response();
    }

    let (reason, document_url) = match handle_override_multipart(multipart, &state.storage_client).await {
        Ok(data) => data,
        Err(err_response) => return err_response,
    };

    let mut client = state.grpc_client.client.clone();
    let req = tonic::Request::new(crate::grpc_client::ledger::AccountOverrideRequest {
        account_id,
        reason,
        document_url,
    });

    match client.delete_account(req).await {
        Ok(res) => (StatusCode::OK, Json(serde_json::json!({"status": res.into_inner().status}))).into_response(),
        Err(e) => {
            tracing::error!("Delete account failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Failed to delete account"}))).into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/v1/accounts/{id}",
    params(
        ("id" = String, Path, description = "Account ID")
    ),
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Ledger fetched successfully"),
        (status = 403, description = "Unauthorized")
    )
)]
pub async fn get_account_ledger_handler(
    State(_state): State<crate::handlers::AppState>,
    user: ValidatedUser,
    axum::extract::Path(account_id): axum::extract::Path<String>,
) -> Response {
    if user.0.role == "CUSTOMER" && user.0.sub != account_id {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Cannot access another customer's ledger"})),
        )
            .into_response();
    }

    // Dummy ledger response for E2E testing
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "account_id": account_id,
            "balance": 1000,
            "currency": "USD"
        })),
    )
        .into_response()
}
