use crate::{
    auth::ValidatedUser,
    grpc_client::{
        ledger::{LoginRequest, ResetPasswordRequest},
        GrpcClient,
    },
    handlers::AppState,
    seaweedfs::SeaweedFsClient,
};
use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct LoginPayload {
    pub username: String,
    pub password_hash: String,
}

#[utoipa::path(
    post,
    path = "/v1/auth/login",
    request_body = LoginPayload,
    responses(
        (status = 200, description = "Login successful"),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Response {
    let mut client = state.grpc_client.client.clone();
    let request = tonic::Request::new(LoginRequest {
        username: payload.username,
        password_hash: payload.password_hash,
    });

    match client.login(request).await {
        Ok(response) => {
            let inner = response.into_inner();
            
            // In a real system, we'd sign a JWT here using the returned role and user_id.
            // For now, let's just generate a dummy token.
            let dummy_token = format!("jwt_for_{}_{}", inner.user_id, inner.role);

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "access_token": dummy_token,
                    "refresh_token": "dummy_refresh_token"
                })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("Login failed: {:?}", e);
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Invalid credentials"})),
            )
                .into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/v1/auth/password-reset",
    request_body(content_type = "multipart/form-data"),
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Password reset successful"),
        (status = 400, description = "Missing required fields"),
        (status = 403, description = "Insufficient permissions"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn password_reset_handler(
    State(state): State<AppState>,
    user: ValidatedUser,
    mut multipart: Multipart,
) -> Response {
    // Only AGENT or ADMIN can do password resets for clients (or self) according to the spec
    if user.0.role != "AGENT" && user.0.role != "ADMIN" {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Insufficient permissions"})),
        )
            .into_response();
    }

    let mut user_id = String::new();
    let mut new_password_hash = String::new();
    let mut reason = String::new();
    let mut document_url = String::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        
        if name == "user_id" {
            user_id = field.text().await.unwrap_or_default();
        } else if name == "new_password_hash" {
            new_password_hash = field.text().await.unwrap_or_default();
        } else if name == "reason" {
            reason = field.text().await.unwrap_or_default();
        } else if name == "document" {
            let filename = field.file_name().unwrap_or("doc.pdf").to_string();
            let content_type = field.content_type().unwrap_or("application/pdf").to_string();
            let data = field.bytes().await.unwrap_or_default().to_vec();

            if !data.is_empty() {
                // Upload to SeaweedFS
                match state.storage_client.upload_file(filename, content_type, data).await {
                    Ok(url) => document_url = url,
                    Err(e) => {
                        tracing::error!("Failed to upload document: {}", e);
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({"error": "File upload failed"})),
                        )
                            .into_response();
                    }
                }
            }
        }
    }

    if user_id.is_empty() || new_password_hash.is_empty() || reason.is_empty() || document_url.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Missing required fields (user_id, new_password_hash, reason, document)"})),
        )
            .into_response();
    }

    let mut client = state.grpc_client.client.clone();
    let request = tonic::Request::new(ResetPasswordRequest {
        user_id,
        new_password_hash,
        reason,
        document_url,
    });

    match client.reset_password(request).await {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({"status": "Password reset successfully"})),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("Reset password failed: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to reset password"})),
            )
                .into_response()
        }
    }
}
