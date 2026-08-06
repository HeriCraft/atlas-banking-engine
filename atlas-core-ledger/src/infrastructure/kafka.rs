use async_trait::async_trait;
use std::env;
use anyhow::Context;

use crate::domain::errors::LedgerError;
use crate::domain::ports::{AuditPublisher, TransactionEvent};

pub struct KafkaAuditPublisher {
    topic: String,
}

impl KafkaAuditPublisher {
    pub fn new() -> anyhow::Result<Self> {
        let _brokers = env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".to_string());
        let topic = env::var("KAFKA_AUDIT_TOPIC").unwrap_or_else(|_| "ledger-audit".to_string());

        // Dummy implementation since rdkafka fails to compile on this host (missing C toolchain).
        // In a real environment, this would initialize an rskafka or rdkafka client.
        Ok(Self { topic })
    }
}

#[async_trait]
impl AuditPublisher for KafkaAuditPublisher {
    async fn publish_transaction(&self, event: TransactionEvent) -> Result<(), LedgerError> {
        let payload = serde_json::to_string(&event)
            .map_err(|e| LedgerError::PublisherError(format!("Failed to serialize event: {}", e)))?;
        
        println!("(Dummy Kafka) Publishing to topic {}: {}", self.topic, payload);
        
        Ok(())
    }
}

