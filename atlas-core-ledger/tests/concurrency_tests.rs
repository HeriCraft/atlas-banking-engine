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
use tokio::task;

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
async fn test_high_concurrency_transfers(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = Arc::new(LedgerAppService::new(repo.clone(), mock_publisher.clone()));

    // Create a central pool account with 10,000.00
    let pool_id = service.create_account("tenant-core".to_string(), "USD".to_string()).await.unwrap();
    sqlx::query!("UPDATE accounts SET balance = 10000.00 WHERE id = $1", pool_id)
        .execute(&pool)
        .await
        .unwrap();

    // Create a destination account
    let dest_id = service.create_account("tenant-dest".to_string(), "USD".to_string()).await.unwrap();

    let num_tasks = 1000;
    let amount_per_task = "1.00";

    let mut tasks = Vec::new();

    for _ in 0..num_tasks {
        let svc = service.clone();
        let pool_id = pool_id.to_string();
        let dest_id = dest_id.to_string();
        let idempotency_key = Uuid::new_v4().to_string();

        let task = task::spawn(async move {
            let res = svc.record_transaction(
                idempotency_key,
                &pool_id,
                &dest_id,
                amount_per_task,
                "USD".to_string(),
                "Concurrent transfer".to_string(),
            ).await;
            
            res.is_ok()
        });
        tasks.push(task);
    }

    let mut successful_transfers = 0;
    for task in tasks {
        if task.await.unwrap() {
            successful_transfers += 1;
        }
    }

    assert_eq!(successful_transfers, num_tasks);

    let pool_account = service.get_account_balance(&pool_id.to_string()).await.unwrap();
    let dest_account = service.get_account_balance(&dest_id.to_string()).await.unwrap();

    // The pool should have exactly 10,000 - (1000 * 1.00) = 9000.00
    assert_eq!(pool_account.balance, Decimal::from_str("9000.00").unwrap());
    
    // The destination should have exactly 1000.00
    assert_eq!(dest_account.balance, Decimal::from_str("1000.00").unwrap());

    // Double check ledger entries sum up correctly
    let dest_entries: (Option<Decimal>,) = sqlx::query_as(
        "SELECT SUM(amount) FROM ledger_entries WHERE account_id = $1"
    )
    .bind(dest_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(dest_entries.0.unwrap(), Decimal::from_str("1000.00").unwrap());
}
