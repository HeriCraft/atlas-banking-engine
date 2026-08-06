use crate::{
    auth::ValidatedUser,
    grpc_client::{
        ledger::{CreateUserRequest, OnboardCustomerRequest},
        GrpcClient,
    },
    handlers::AppState,
};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CreateUserPayload {
    pub username: String,
    pub password_hash: String,
    pub role: String,
}

#[utoipa::path(
    post,
    path = "/v1/users",
    request_body = CreateUserPayload,
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 201, description = "User created successfully"),
        (status = 403, description = "Insufficient permissions"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn create_user_handler(
    State(state): State<AppState>,
    user: ValidatedUser,
    Json(payload): Json<CreateUserPayload>,
) -> Response {
    // Basic RBAC
    if user.0.role != "ADMIN" && user.0.role != "AGENT" {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Insufficient permissions"})),
        )
            .into_response();
    }

    if user.0.role == "AGENT" && payload.role == "ADMIN" {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "AGENTs cannot create ADMIN users"})),
        )
            .into_response();
    }

    let mut client = state.grpc_client.client.clone();
    let request = tonic::Request::new(CreateUserRequest {
        username: payload.username,
        password_hash: payload.password_hash,
        role: payload.role,
    });

    match client.create_user(request).await {
        Ok(response) => {
            let inner = response.into_inner();
            (
                StatusCode::CREATED,
                Json(serde_json::json!({"user_id": inner.user_id})),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("Create user failed: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to create user"})),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct OnboardCustomerPayload {
    pub email: String,
    pub full_name: String,
}

#[utoipa::path(
    post,
    path = "/v1/customers/onboard",
    request_body = OnboardCustomerPayload,
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 201, description = "Customer onboarded successfully"),
        (status = 403, description = "Insufficient permissions"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn onboard_customer_handler(
    State(state): State<AppState>,
    user: ValidatedUser,
    Json(payload): Json<OnboardCustomerPayload>,
) -> Response {
    // Agents or Admins can onboard customers
    if user.0.role != "ADMIN" && user.0.role != "AGENT" {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Insufficient permissions"})),
        )
            .into_response();
    }

    let mut client = state.grpc_client.client.clone();
    let request = tonic::Request::new(OnboardCustomerRequest {
        email: payload.email.clone(),
        full_name: payload.full_name,
    });

    match client.onboard_customer(request).await {
        Ok(response) => {
            let inner = response.into_inner();
            
            // Simulate Email Dispatch
            tracing::info!("Simulating email dispatch to: {}", payload.email);
            tracing::info!("Subject: Welcome to Atlas Banking Engine");
            tracing::info!("Body: Your customer ID is {}. Please login to change your temporary password.", inner.customer_id);

            (
                StatusCode::CREATED,
                Json(serde_json::json!({
                    "customer_id": inner.customer_id,
                    "status": inner.status
                })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("Onboard customer failed: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to onboard customer"})),
            )
                .into_response()
        }
    }
}
