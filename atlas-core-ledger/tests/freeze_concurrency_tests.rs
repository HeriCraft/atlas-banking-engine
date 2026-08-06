use sqlx::PgPool;
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use async_trait::async_trait;
use tokio::task;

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
async fn test_freeze_mid_transaction_concurrency(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = Arc::new(LedgerAppService::new(repo.clone(), mock_publisher));

    let source_id = service.create_account("tenant-1".to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("tenant-2".to_string(), "USD".to_string()).await.unwrap();

    // Give source some initial money manually
    sqlx::query!("UPDATE accounts SET balance = 1000.00, status = 'ACTIVE' WHERE id = $1", source_id)
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query!("UPDATE accounts SET status = 'ACTIVE' WHERE id = $1", dest_id)
        .execute(&pool)
        .await
        .unwrap();

    let admin_caller = Arc::new(CallerContext {
        user_id: Uuid::new_v4(),
        role: Role::Admin,
    });

    let mut handles = vec![];

    // Spawn 10 concurrent transfers
    for i in 0..10 {
        let svc_clone = service.clone();
        let s_id = source_id;
        let d_id = dest_id;
        let idempotency = format!("concurrent-tx-{}", i);

        let handle = task::spawn(async move {
            svc_clone.record_transaction(
                idempotency,
                &s_id.to_string(),
                &d_id.to_string(),
                "10.00",
                "USD".to_string(),
                "Concurrent".to_string(),
            ).await
        });
        handles.push(handle);
    }

    // Immediately spawn a freeze action
    let svc_clone = service.clone();
    let s_id = source_id;
    let freeze_handle = task::spawn(async move {
        svc_clone.freeze_account(
            &admin_caller,
            s_id,
            "Fraud detected".to_string(),
            None
        ).await
    });

    // Wait for freeze
    let _ = freeze_handle.await.unwrap();

    // Wait for all transfers
    let mut successful_transfers = 0;
    let mut failed_due_to_freeze = 0;
    for handle in handles {
        match handle.await.unwrap() {
            Ok(_) => successful_transfers += 1,
            Err(LedgerError::AccountNotActive(_)) => failed_due_to_freeze += 1,
            Err(e) => panic!("Unexpected error: {:?}", e),
        }
    }

    // Because they run concurrently, some transfers might succeed BEFORE the freeze locks the row.
    // However, NO transfer should succeed AFTER the freeze commits.
    // The sum of successful and frozen-aborted transfers must equal 10.
    assert_eq!(successful_transfers + failed_due_to_freeze, 10);

    // Verify final balance exactly matches the successful transfers
    let final_account = service.get_account_balance(&source_id.to_string()).await.unwrap();
    
    // Balance should be 1000.00 - (successful_transfers * 10.00)
    use rust_decimal::Decimal;
    use std::str::FromStr;
    let expected_balance = Decimal::from_str("1000.00").unwrap() - (Decimal::from_str("10.00").unwrap() * Decimal::new(successful_transfers, 0));
    assert_eq!(final_account.balance, expected_balance);
}
