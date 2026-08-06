use sqlx::PgPool;
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use async_trait::async_trait;

use atlas_core_ledger::domain::ports::{AuditPublisher, TransactionEvent};
use atlas_core_ledger::domain::errors::LedgerError;
use atlas_core_ledger::infrastructure::db::PgLedgerRepository;
use atlas_core_ledger::application::services::LedgerAppService;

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

// -----------------------------------------------------------------------------
// get_account_balance Error Scenarios
// -----------------------------------------------------------------------------

#[sqlx::test]
async fn test_get_account_balance_invalid_uuid(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let result = service.get_account_balance("not-a-uuid").await;
    
    assert!(matches!(result, Err(LedgerError::InvalidUuid(_))));
}

#[sqlx::test]
async fn test_get_account_balance_not_found(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let random_id = Uuid::new_v4();
    let result = service.get_account_balance(&random_id.to_string()).await;
    
    match result {
        Err(LedgerError::AccountNotFound(id)) => assert_eq!(id, random_id),
        _ => panic!("Expected AccountNotFound error, got {:?}", result),
    }
}

// -----------------------------------------------------------------------------
// record_transaction Error Scenarios
// -----------------------------------------------------------------------------

#[sqlx::test]
async fn test_record_transaction_invalid_source_uuid(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let idempotency_key = Uuid::new_v4().to_string();
    let dest_id = Uuid::new_v4();

    let result = service.record_transaction(
        idempotency_key,
        "invalid-source",
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Test".to_string(),
    ).await;

    // The uuid parsing map_err currently maps directly via `?` operator.
    // In current implementation `Uuid::from_str` returns uuid::Error, which is converted to LedgerError if From is implemented, 
    // or mapped explicitly. Wait, `Uuid::from_str(source_account_id_str)?` is used.
    // Let's assert it's an error. 
    assert!(result.is_err());
}

#[sqlx::test]
async fn test_record_transaction_invalid_amount_format(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let idempotency_key = Uuid::new_v4().to_string();
    let source_id = Uuid::new_v4();
    let dest_id = Uuid::new_v4();

    let result = service.record_transaction(
        idempotency_key,
        &source_id.to_string(),
        &dest_id.to_string(),
        "not-a-number",
        "USD".to_string(),
        "Test".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::InvalidAmount(_))));
}

#[sqlx::test]
async fn test_record_transaction_zero_amount(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let source_id = service.create_account("t1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("t2".to_string(), "USD".to_string()).await.unwrap();

    let result = service.record_transaction(
        Uuid::new_v4().to_string(),
        &source_id.to_string(),
        &dest_id.to_string(),
        "0.00",
        "USD".to_string(),
        "Test".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::InvalidAmount(_))));
}

#[sqlx::test]
async fn test_record_transaction_negative_amount(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let source_id = service.create_account("t1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("t2".to_string(), "USD".to_string()).await.unwrap();

    let result = service.record_transaction(
        Uuid::new_v4().to_string(),
        &source_id.to_string(),
        &dest_id.to_string(),
        "-50.00",
        "USD".to_string(),
        "Test".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::InvalidAmount(_))));
}

#[sqlx::test]
async fn test_record_transaction_currency_mismatch(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    // Create accounts with DIFFERENT currencies
    let source_id = service.create_account("t1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("t2".to_string(), "EUR".to_string()).await.unwrap();

    // Give source some initial money manually
    sqlx::query!("UPDATE accounts SET balance = 100.00 WHERE id = $1", source_id)
        .execute(&pool)
        .await
        .unwrap();

    let result = service.record_transaction(
        Uuid::new_v4().to_string(),
        &source_id.to_string(),
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(), // Requesting USD transfer
        "Test".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::CurrencyMismatch)));
}

#[sqlx::test]
async fn test_record_transaction_duplicate_idempotency_key(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let source_id = service.create_account("t1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("t2".to_string(), "USD".to_string()).await.unwrap();

    // Give source some initial money manually
    sqlx::query!("UPDATE accounts SET balance = 100.00 WHERE id = $1", source_id)
        .execute(&pool)
        .await
        .unwrap();

    let idempotency_key = Uuid::new_v4().to_string();

    // First transaction should succeed
    service.record_transaction(
        idempotency_key.clone(),
        &source_id.to_string(),
        &dest_id.to_string(),
        "20.00",
        "USD".to_string(),
        "First Transfer".to_string(),
    ).await.expect("First transfer failed");

    // Second transaction with EXACT SAME idempotency key should fail
    let result2 = service.record_transaction(
        idempotency_key,
        &source_id.to_string(),
        &dest_id.to_string(),
        "30.00",
        "USD".to_string(),
        "Second Transfer Attempt".to_string(),
    ).await;

    assert!(matches!(result2, Err(LedgerError::TransactionAlreadyExists)));
}
