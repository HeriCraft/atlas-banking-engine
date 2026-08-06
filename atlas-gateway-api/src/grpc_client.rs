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
        let client = LedgerClient::connect(url).await?;
        Ok(Self { client })
    }
}
