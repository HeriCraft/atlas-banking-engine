use sqlx::PgPool;
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use async_trait::async_trait;

use atlas_core_ledger::domain::ports::{AuditPublisher, TransactionEvent};
use atlas_core_ledger::domain::errors::LedgerError;
use atlas_core_ledger::infrastructure::db::PgLedgerRepository;
use atlas_core_ledger::application::services::{LedgerAppService, CallerContext};
use atlas_core_ledger::domain::models::Role;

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
async fn test_rbac_unauthorized_freeze(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let account_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();

    let customer_caller = CallerContext {
        user_id: Uuid::new_v4(),
        role: Role::Customer,
    };

    let result = service.freeze_account(&customer_caller, account_id, "Suspicious activity".to_string(), None).await;
    
    assert!(matches!(result, Err(LedgerError::Unauthorized(_))));
}

#[sqlx::test]
async fn test_rbac_authorized_freeze(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let account_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();

    let admin_caller = CallerContext {
        user_id: Uuid::new_v4(),
        role: Role::Admin,
    };

    let result = service.freeze_account(&admin_caller, account_id, "Suspicious activity".to_string(), None).await;
    
    assert!(result.is_ok());

    // Verify account is frozen by trying to transfer
    let dest_id = service.create_account("tenant-2".to_string(), "USD".to_string()).await.unwrap();
    let transfer_res = service.record_transaction(
        Uuid::new_v4().to_string(),
        &account_id.to_string(),
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Test".to_string(),
    ).await;

    assert!(matches!(transfer_res, Err(LedgerError::AccountNotActive(_))));
}

#[sqlx::test]
async fn test_self_transfer_rejection(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    let account_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();

    let result = service.record_transaction(
        Uuid::new_v4().to_string(),
        &account_id.to_string(),
        &account_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Self transfer".to_string(),
    ).await;

    assert!(matches!(result, Err(LedgerError::SelfTransferNotAllowed)));
}
