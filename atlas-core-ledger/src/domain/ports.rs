use async_trait::async_trait;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serialize;

use super::errors::LedgerError;
use super::models::{Account, AccountStatus, Justification, Transaction, LedgerEntry, User, Customer};

// We abstract the transaction so the application service can use it without being tied to sqlx in its signature,
// but for simplicity and pragmatism in Rust, we often just pass `&mut sqlx::Transaction` to repositories.
// To keep the ports pure, we can define the repositories as taking no transaction and handling it internally,
// OR define a UnitOfWork trait. For now, we'll design the repository to take a transaction handle if needed,
// but standard `sqlx` makes this slightly coupled.
// A pragmatic Hexagonal approach is to let the Application layer start a transaction, and pass it to repositories.

#[async_trait]
pub trait LedgerRepository: Send + Sync {
    // This trait represents a unit of work that handles the entire transaction logic.
    // It's a pragmatic abstraction over `sqlx::Transaction`.
    
    async fn create_account(&self, id: Uuid, tenant_id: String, currency: String, balance: Decimal) -> Result<(), LedgerError>;
    
    async fn get_account(&self, id: Uuid) -> Result<Account, LedgerError>;
    
    async fn update_account_status(&self, id: Uuid, status: AccountStatus, justification: Justification, actor_id: Uuid) -> Result<(), LedgerError>;
    
    async fn create_user(&self, user: User) -> Result<(), LedgerError>;
    
    async fn create_customer(&self, customer: Customer) -> Result<(), LedgerError>;

    // Executes a ledger transaction atomically
    async fn execute_transfer(
        &self,
        idempotency_key: String,
        source_account_id: Uuid,
        destination_account_id: Uuid,
        amount: Decimal,
        currency: String,
        description: String,
        transaction_id: Uuid,
    ) -> Result<(), LedgerError>;
}

#[derive(Debug, Serialize)]
pub struct TransactionEvent {
    pub transaction_id: Uuid,
    pub source_account_id: Uuid,
    pub destination_account_id: Uuid,
    pub amount: String, // String representation for precise logging
    pub currency: String,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

#[async_trait]
pub trait AuditPublisher: Send + Sync {
    async fn publish_transaction(&self, event: TransactionEvent) -> Result<(), LedgerError>;
}
