pub mod accounts;
pub mod transfers;

use crate::grpc_client::GrpcClient;
use axum::{routing::post, Router};
use redis::Client as RedisClient;

#[derive(Clone)]
pub struct AppState {
    pub grpc_client: GrpcClient,
    pub redis_client: RedisClient,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/accounts", post(accounts::create_account))
        .route("/v1/transfers", post(transfers::execute_transfer))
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
