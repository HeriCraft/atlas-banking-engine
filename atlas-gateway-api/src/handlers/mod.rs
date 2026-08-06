pub mod accounts;
pub mod transfers;
pub mod auth;
pub mod users;

use crate::{grpc_client::GrpcClient, seaweedfs::SeaweedFsClient};
use axum::{routing::{post, get, delete}, Router};
use redis::Client as RedisClient;

#[derive(Clone)]
pub struct AppState {
    pub grpc_client: GrpcClient,
    pub redis_client: RedisClient,
    pub storage_client: SeaweedFsClient,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/accounts", post(accounts::create_account))
        .route("/v1/transfers", post(transfers::execute_transfer))
        .route("/v1/auth/login", post(auth::login_handler))
        .route("/v1/auth/password-reset", post(auth::password_reset_handler))
        .route("/v1/users", post(users::create_user_handler))
        .route("/v1/customers/onboard", post(users::onboard_customer_handler))
        .route("/v1/accounts/:id/freeze", post(accounts::freeze_account_handler))
        .route("/v1/accounts/:id/unfreeze", post(accounts::unfreeze_account_handler))
        .route("/v1/accounts/:id", get(accounts::get_account_ledger_handler).delete(accounts::delete_account_handler))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::idempotency::idempotency_middleware,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::rate_limit::rate_limit_middleware,
        ))
        .with_state(state)
}
