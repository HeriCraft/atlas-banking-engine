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
use grpc::auth_server::proto::auth_service_server::AuthServiceServer;
use grpc::auth_server::proto::user_management_service_server::UserManagementServiceServer;
use grpc::auth_server::proto::account_action_service_server::AccountActionServiceServer;
use grpc::auth_server::{GrpcAuthServer, GrpcUserManagementServer};
use grpc::account_action_server::GrpcAccountActionServer;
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
    let auth_server = GrpcAuthServer::new(pool.clone());
    let user_mgmt_server = GrpcUserManagementServer::new(pool.clone());
    let account_action_server = GrpcAccountActionServer::new(pool.clone());

    println!("gRPC server listening on {}", addr);

    use tonic::transport::{ServerTlsConfig, Identity, Certificate};
    let certs_dir = std::env::var("CERTS_DIR").unwrap_or_else(|_| "../atlas-infrastructure/certs".to_string());
    
    let cert_pem = std::fs::read_to_string(format!("{}/server.crt", certs_dir)).context("Failed to read server.crt")?;
    let key_pem = std::fs::read_to_string(format!("{}/server.key", certs_dir)).context("Failed to read server.key")?;
    let ca_pem = std::fs::read_to_string(format!("{}/ca.crt", certs_dir)).context("Failed to read ca.crt")?;
    
    let identity = Identity::from_pem(cert_pem, key_pem);
    let client_ca = Certificate::from_pem(ca_pem);
    
    let tls = ServerTlsConfig::new()
        .identity(identity)
        .client_ca_root(client_ca);

    Server::builder()
        .tls_config(tls)?
        .add_service(LedgerServer::new(grpc_server))
        .add_service(AuthServiceServer::new(auth_server))
        .add_service(UserManagementServiceServer::new(user_mgmt_server))
        .add_service(AccountActionServiceServer::new(account_action_server))
        .serve(addr)
        .await
        .context("gRPC server error")?;

    Ok(())
}
