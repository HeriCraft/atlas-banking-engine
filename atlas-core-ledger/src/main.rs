mod application;
mod domain;
mod grpc;
mod infrastructure;

use std::sync::Arc;
use tonic::transport::Server;
use dotenv::dotenv;
use anyhow::Context;

use application::services::LedgerAppService;
use domain::ports::{AuditPublisher, LedgerRepository};
use grpc::server::GrpcLedgerServer;
use grpc::proto::ledger_server::LedgerServer;
use infrastructure::db;
use infrastructure::kafka::KafkaAuditPublisher;
use infrastructure::db::PgLedgerRepository;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file if present
    dotenv().ok();

    println!("Starting atlas-core-ledger service...");

    let addr = "[::1]:50051".parse().context("Failed to parse gRPC server address")?;
    
    // Initialize database pool
    let pool = db::establish_connection().await?;
    println!("Connected to database and ran migrations.");

    let repository = Arc::new(PgLedgerRepository::new(pool));

    // Initialize Kafka producer
    let audit_publisher = Arc::new(KafkaAuditPublisher::new()?);
    println!("Initialized Redpanda audit producer.");

    let app_service = LedgerAppService::new(repository, audit_publisher);
    let grpc_server = GrpcLedgerServer::new(app_service);

    println!("gRPC server listening on {}", addr);

    Server::builder()
        .add_service(LedgerServer::new(grpc_server))
        .serve(addr)
        .await
        .context("gRPC server error")?;

    Ok(())
}
