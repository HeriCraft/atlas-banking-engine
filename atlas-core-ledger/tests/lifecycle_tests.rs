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
async fn test_full_lifecycle(pool: PgPool) {
    let repo = Arc::new(PgLedgerRepository::new(pool.clone()));
    let mock_publisher = Arc::new(MockAuditPublisher::new());
    let service = LedgerAppService::new(repo, mock_publisher);

    // 1. Create a SuperAdmin user
    let admin_id = service.create_user(
        "admin@atlas.banking".to_string(), 
        "SecureP@ssw0rd!", 
        Role::SuperAdmin
    ).await.unwrap();

    let admin_caller = CallerContext {
        user_id: admin_id,
        role: Role::SuperAdmin,
    };

    // 2. SuperAdmin creates an Agent user
    let agent_id = service.create_user(
        "agent1@atlas.banking".to_string(), 
        "AgentPassw0rd!", 
        Role::Agent
    ).await.unwrap();

    let agent_caller = CallerContext {
        user_id: agent_id,
        role: Role::Agent,
    };

    // 3. Agent onboards a new Customer
    let customer_email = format!("customer_{}@test.com", Uuid::new_v4());
    let customer_id = service.create_customer(
        &agent_caller,
        customer_email,
        "CustomerPass123"
    ).await.unwrap();

    // Verify hashing works
    let db_customer = sqlx::query!("SELECT password_hash FROM customers WHERE id = $1", customer_id)
        .fetch_one(&pool).await.unwrap();
    let is_valid = atlas_core_ledger::domain::auth::verify_password("CustomerPass123", &db_customer.password_hash).unwrap();
    assert!(is_valid);

    // 4. Create an account for the customer (simplified for test, normally agent or customer might do this)
    let account_id = service.create_account(customer_id.to_string(), "USD".to_string()).await.unwrap();
    let dest_id = service.create_account("tenant-2".to_string(), "USD".to_string()).await.unwrap();

    // Manually fund account
    sqlx::query!("UPDATE accounts SET balance = 5000.00, status = 'ACTIVE' WHERE id = $1", account_id)
        .execute(&pool).await.unwrap();
    sqlx::query!("UPDATE accounts SET status = 'ACTIVE' WHERE id = $1", dest_id)
        .execute(&pool).await.unwrap();

    // 5. Customer initiates a transfer
    let transfer_res = service.record_transaction(
        Uuid::new_v4().to_string(),
        &account_id.to_string(),
        &dest_id.to_string(),
        "200.00",
        "USD".to_string(),
        "Payment for services".to_string()
    ).await;
    assert!(transfer_res.is_ok());

    // 6. Suspicious activity detected -> Agent freezes the account
    let freeze_res = service.freeze_account(
        &agent_caller, 
        account_id, 
        "Suspicious large outbound transfers".to_string(), 
        Some("https://internal.atlas.banking/docs/fraud-case-123.pdf".to_string())
    ).await;
    assert!(freeze_res.is_ok());

    // 7. Customer tries another transfer -> fails due to FROZEN status
    let blocked_res = service.record_transaction(
        Uuid::new_v4().to_string(),
        &account_id.to_string(),
        &dest_id.to_string(),
        "50.00",
        "USD".to_string(),
        "Will be blocked".to_string()
    ).await;
    assert!(matches!(blocked_res, Err(LedgerError::AccountNotActive(_))));

    // 8. Verify the immutable audit log was created
    let audit_log = sqlx::query!(
        "SELECT action, reason FROM audit_logs WHERE target_id = $1 AND action = 'ACCOUNT_STATUS_CHANGE'",
        account_id
    ).fetch_one(&pool).await.unwrap();
    
    assert_eq!(audit_log.action, "ACCOUNT_STATUS_CHANGE");
    assert_eq!(audit_log.reason, Some("Suspicious large outbound transfers".to_string()));
}
