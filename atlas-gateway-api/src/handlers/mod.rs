pub mod accounts;
pub mod transfers;
pub mod auth;
pub mod users;

use crate::{grpc_client::GrpcClient, seaweedfs::SeaweedFsClient};
use axum::{routing::{post, get, delete}, response::Redirect, Router};
use redis::Client as RedisClient;
use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        accounts::create_account,
        accounts::freeze_account_handler,
        accounts::unfreeze_account_handler,
        accounts::delete_account_handler,
        accounts::get_account_ledger_handler,
        transfers::execute_transfer,
        auth::login_handler,
        auth::password_reset_handler,
        users::create_user_handler,
        users::onboard_customer_handler,
    ),
    components(
        schemas(
            accounts::CreateAccountPayload,
            accounts::CreateAccountResponsePayload,
            transfers::TransferPayload,
            transfers::TransferResponsePayload,
            auth::LoginPayload,
            users::CreateUserPayload,
            users::OnboardCustomerPayload,
        )
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearerAuth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            )
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub grpc_client: GrpcClient,
    pub redis_client: RedisClient,
    pub storage_client: SeaweedFsClient,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/", get(|| async { Redirect::temporary("/swagger-ui/") }))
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
