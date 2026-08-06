pub mod ledger {
    tonic::include_proto!("ledger");
}

use ledger::ledger_client::LedgerClient;
use tonic::transport::Channel;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct GrpcClient {
    pub client: LedgerClient<Channel>,
}

impl GrpcClient {
    pub async fn new(url: String) -> Result<Self, tonic::transport::Error> {
        use tonic::transport::{ClientTlsConfig, Identity, Certificate};
        
        let certs_dir = std::env::var("CERTS_DIR").unwrap_or_else(|_| "../atlas-infrastructure/certs".to_string());
        
        let cert_pem = std::fs::read_to_string(format!("{}/client.crt", certs_dir)).unwrap_or_default();
        let key_pem = std::fs::read_to_string(format!("{}/client.key", certs_dir)).unwrap_or_default();
        let ca_pem = std::fs::read_to_string(format!("{}/ca.crt", certs_dir)).unwrap_or_default();
        
        let identity = Identity::from_pem(cert_pem, key_pem);
        let ca = Certificate::from_pem(ca_pem);
        
        let tls = ClientTlsConfig::new()
            .domain_name("localhost")
            .ca_certificate(ca)
            .identity(identity);

        let channel = tonic::transport::Channel::from_shared(url)?
            .tls_config(tls)?
            .connect()
            .await?;
            
        let client = LedgerClient::new(channel);
        Ok(Self { client })
    }
}
