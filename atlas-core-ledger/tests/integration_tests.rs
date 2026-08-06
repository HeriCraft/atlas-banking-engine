use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::Mutex;
use atlas_core_ledger::domain::ports::{AuditPublisher, LedgerRepository, TransactionEvent};
use atlas_core_ledger::domain::errors::LedgerError;
use atlas_core_ledger::infrastructure::db::PgLedgerRepository;
use atlas_core_ledger::application::services::LedgerAppService;
use std::str::FromStr;

struct MockAuditPublisher {
    pub events: Arc<Mutex<Vec<TransactionEvent>>>,
}

impl MockAuditPublisher {
    fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

#[async_trait]
impl AuditPublisher for MockAuditPublisher {
    async fn publish_transaction(&self, event: TransactionEvent) -> Result<(), LedgerError> {
        let mut events = self.events.lock().await;
        events.push(event);
        Ok(())
    }
}

#[sqlx::test]
async fn test_create_and_get_account(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let tenant_id = "tenant-1".to_string();
    let currency = "USD".to_string();

    let account_id = service.create_account(tenant_id.clone(), currency.clone()).await.expect("Failed to create account");

    let account = service.get_account_balance(&account_id.to_string()).await.expect("Failed to get account");

    assert_eq!(account.id, account_id);
    assert_eq!(account.tenant_id, tenant_id);
    assert_eq!(account.currency, currency);
    assert_eq!(account.balance, Decimal::new(0, 0));
}

#[sqlx::test]
async fn test_successful_transfer(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo.clone(), mock_publisher.clone());

    let source_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("tenant-2".to_string(), "USD".to_string()).await.unwrap();

    // Give source some initial money manually for testing
    sqlx::query!("UPDATE accounts SET balance = 100.00 WHERE id = $1", source_id)
        .execute(&pool)
        .await
        .unwrap();

    let idempotency_key = Uuid::new_v4().to_string();

    let tx_id = service.record_transaction(
        idempotency_key,
        &source_id.to_string(),
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Payment for services".to_string(),
    ).await.expect("Transfer failed");

    let source_account = service.get_account_balance(&source_id.to_string()).await.unwrap();
    let dest_account = service.get_account_balance(&dest_id.to_string()).await.unwrap();

    assert_eq!(source_account.balance, Decimal::from_str("50.00").unwrap());
    assert_eq!(dest_account.balance, Decimal::from_str("50.00").unwrap());

    // Check mock publisher
    let events = mock_publisher.events.lock().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].transaction_id, tx_id);
    assert_eq!(events[0].amount, "50.00");
}

#[sqlx::test]
async fn test_insufficient_funds(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo.clone(), mock_publisher);

    let source_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("tenant-2".to_string(), "USD".to_string()).await.unwrap();

    let idempotency_key = Uuid::new_v4().to_string();

    let result = service.record_transaction(
        idempotency_key,
        &source_id.to_string(),
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Payment for services".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::InsufficientFunds(_))));

    let source_account = service.get_account_balance(&source_id.to_string()).await.unwrap();
    let dest_account = service.get_account_balance(&dest_id.to_string()).await.unwrap();

    // Balances should be unchanged
    assert_eq!(source_account.balance, Decimal::new(0, 0));
    assert_eq!(dest_account.balance, Decimal::new(0, 0));
}
