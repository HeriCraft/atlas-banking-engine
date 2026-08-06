use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;
use chrono::Utc;
use std::sync::Arc;

use crate::domain::errors::LedgerError;
use crate::domain::models::Account;
use crate::domain::ports::{LedgerRepository, AuditPublisher, TransactionEvent};

pub struct LedgerAppService<R, P> {
    repository: Arc<R>,
    audit_publisher: Arc<P>,
}

impl<R, P> LedgerAppService<R, P>
where
    R: LedgerRepository,
    P: AuditPublisher,
{
    pub fn new(repository: Arc<R>, audit_publisher: Arc<P>) -> Self {
        Self { repository, audit_publisher }
    }

    pub async fn create_account(&self, tenant_id: String, currency: String) -> Result<Uuid, LedgerError> {
        let account_id = Uuid::new_v4();
        let balance = Decimal::new(0, 0);
        
        self.repository.create_account(account_id, tenant_id, currency, balance).await?;
        
        Ok(account_id)
    }

    pub async fn get_account_balance(&self, account_id_str: &str) -> Result<Account, LedgerError> {
        let account_id = Uuid::from_str(account_id_str).map_err(|e| LedgerError::InvalidUuid(e.to_string()))?;
        self.repository.get_account(account_id).await
    }

    pub async fn record_transaction(
        &self,
        idempotency_key: String,
        source_account_id_str: &str,
        destination_account_id_str: &str,
        amount_str: &str,
        currency: String,
        description: String,
    ) -> Result<Uuid, LedgerError> {
        let source_id = Uuid::from_str(source_account_id_str)?;
        let dest_id = Uuid::from_str(destination_account_id_str)?;
        let amount = Decimal::from_str(amount_str).map_err(|_| LedgerError::InvalidAmount("Invalid amount format".to_string()))?;
        
        if amount <= Decimal::new(0, 0) {
            return Err(LedgerError::InvalidAmount("Amount must be strictly positive".to_string()));
        }

        let transaction_id = Uuid::new_v4();

        self.repository.execute_transfer(
            idempotency_key,
            source_id,
            dest_id,
            amount,
            currency.clone(),
            description,
            transaction_id,
        ).await?;

        // Publish Audit Event to Redpanda
        let event = TransactionEvent {
            transaction_id,
            source_account_id: source_id,
            destination_account_id: dest_id,
            amount: amount.to_string(),
            currency,
            status: "COMPLETED".to_string(),
            timestamp: Utc::now(),
        };

        if let Err(e) = self.audit_publisher.publish_transaction(event).await {
            eprintln!("Warning: Failed to publish audit event: {}", e);
        }

        Ok(transaction_id)
    }
}

