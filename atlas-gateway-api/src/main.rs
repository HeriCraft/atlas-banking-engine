pub mod auth;
pub mod grpc_client;
pub mod handlers;
pub mod idempotency;
pub mod middleware;
pub mod logging;
pub mod seaweedfs;

use dotenvy::dotenv;
use handlers::{create_router, AppState};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "atlas_gateway_api=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(logging::SanitizedMakeWriter))
        .init();

    tracing::info!("Starting atlas-gateway-api...");

    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string());
    let redis_client = redis::Client::open(redis_url)?;

    let ledger_grpc_url = std::env::var("LEDGER_GRPC_URL").unwrap_or_else(|_| "http://127.0.0.1:50051".to_string());
    // In production we would use lazy connection / retries. Tonic connect is lazy anyway but `connect()` awaits initial resolution
    let grpc_client = grpc_client::GrpcClient::new(ledger_grpc_url).await?;

    let seaweed_url = std::env::var("SEAWEEDFS_MASTER_URL").unwrap_or_else(|_| "http://127.0.0.1:9333".to_string());
    let storage_client = seaweedfs::SeaweedFsClient::new(seaweed_url);

    let state = AppState {
        grpc_client,
        redis_client,
        storage_client,
    };

    let app = create_router(state);

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
