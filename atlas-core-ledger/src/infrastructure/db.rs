use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;
use async_trait::async_trait;
use rust_decimal::Decimal;
use uuid::Uuid;
use anyhow::Context;

use crate::domain::errors::LedgerError;
use crate::domain::models::{Account, AccountStatus, Justification, User, Customer, Role};
use crate::domain::ports::LedgerRepository;

pub async fn establish_connection() -> anyhow::Result<PgPool> {
    let database_url = env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    
    let pool = PgPoolOptions::new()
        .max_connections(50)
        .connect(&database_url)
        .await
        .context("Failed to connect to the database")?;

    // Run migrations automatically
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("Failed to run database migrations")?;

    Ok(pool)
}

pub struct PgLedgerRepository {
    pool: PgPool,
}

impl PgLedgerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LedgerRepository for PgLedgerRepository {
    async fn create_account(&self, id: Uuid, tenant_id: String, currency: String, balance: Decimal) -> Result<(), LedgerError> {
        sqlx::query!(
            "INSERT INTO accounts (id, tenant_id, currency, balance, status) VALUES ($1, $2, $3, $4, $5)",
            id, tenant_id, currency, balance, AccountStatus::Pending.to_string()
        )
        .execute(&self.pool)
        .await
        .map_err(LedgerError::DatabaseError)?;

        Ok(())
    }

    async fn get_account(&self, id: Uuid) -> Result<Account, LedgerError> {
        let record = sqlx::query!(
            "SELECT id, tenant_id, currency, balance, created_at, updated_at, status FROM accounts WHERE id = $1",
            id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => LedgerError::AccountNotFound(id),
            _ => LedgerError::DatabaseError(e),
        })?;

        Ok(Account {
            id: record.id,
            tenant_id: record.tenant_id,
            currency: record.currency,
            balance: record.balance,
            status: record.status.parse().unwrap_or(AccountStatus::Pending),
            created_at: record.created_at.unwrap_or_default(),
            updated_at: record.updated_at.unwrap_or_default(),
        })
    }

    async fn update_account_status(&self, id: Uuid, status: AccountStatus, justification: Justification, actor_id: Uuid) -> Result<(), LedgerError> {
        let mut tx = self.pool.begin().await.map_err(LedgerError::DatabaseError)?;

        let rows_affected = sqlx::query!(
            "UPDATE accounts SET status = $1, updated_at = CURRENT_TIMESTAMP WHERE id = $2",
            status.to_string(), id
        )
        .execute(&mut *tx)
        .await
        .map_err(LedgerError::DatabaseError)?
        .rows_affected();

        if rows_affected == 0 {
            return Err(LedgerError::AccountNotFound(id));
        }

        // Insert justification doc link if present
        let mut justification_id = None;
        if let Some(url) = justification.document_url() {
            let jid = Uuid::new_v4();
            sqlx::query!(
                "INSERT INTO justification_documents (id, uploader_id, document_url, document_hash) VALUES ($1, $2, $3, 'NO_HASH')",
                jid, actor_id, url
            )
            .execute(&mut *tx)
            .await
            .map_err(LedgerError::DatabaseError)?;
            justification_id = Some(jid);
        }

        let audit_id = Uuid::new_v4();
        sqlx::query!(
            "INSERT INTO audit_logs (id, actor_id, actor_type, action, target_id, target_type, reason, justification_document_id)
             VALUES ($1, $2, 'USER', 'ACCOUNT_STATUS_CHANGE', $3, 'ACCOUNT', $4, $5)",
            audit_id, actor_id, id, justification.reason(), justification_id
        )
        .execute(&mut *tx)
        .await
        .map_err(LedgerError::DatabaseError)?;

        tx.commit().await.map_err(LedgerError::DatabaseError)?;
        Ok(())
    }

    async fn create_user(&self, user: User) -> Result<(), LedgerError> {
        // Map Role enum to UUID based on migrations (0002_user_management_schema.sql)
        let role_id_str = match user.role {
            Role::SuperAdmin => "00000000-0000-0000-0000-000000000001",
            Role::Admin => "00000000-0000-0000-0000-000000000002",
            Role::Agent => "00000000-0000-0000-0000-000000000003",
            Role::FrontOffice => "00000000-0000-0000-0000-000000000004",
            Role::BackOffice => "00000000-0000-0000-0000-000000000005",
            Role::Customer => "00000000-0000-0000-0000-000000000006",
        };
        let role_id = Uuid::parse_str(role_id_str).unwrap();

        sqlx::query!(
            "INSERT INTO users (id, email, password_hash, role_id, status) VALUES ($1, $2, $3, $4, $5)",
            user.id, user.email, user.password_hash, role_id, user.status
        )
        .execute(&self.pool)
        .await
        .map_err(LedgerError::DatabaseError)?;

        Ok(())
    }

    async fn create_customer(&self, customer: Customer) -> Result<(), LedgerError> {
        sqlx::query!(
            "INSERT INTO customers (id, email, password_hash, status, onboarded_by) VALUES ($1, $2, $3, $4, $5)",
            customer.id, customer.email, customer.password_hash, customer.status, customer.onboarded_by
        )
        .execute(&self.pool)
        .await
        .map_err(LedgerError::DatabaseError)?;

        Ok(())
    }

    async fn execute_transfer(
        &self,
        idempotency_key: String,
        source_account_id: Uuid,
        destination_account_id: Uuid,
        amount: Decimal,
        currency: String,
        description: String,
        transaction_id: Uuid,
    ) -> Result<(), LedgerError> {
        let mut tx = self.pool.begin().await.map_err(LedgerError::DatabaseError)?;

        // 1. Check self-transfer
        if source_account_id == destination_account_id {
            return Err(LedgerError::SelfTransferNotAllowed);
        }

        // 2. Pessimistic Locking: SELECT ... FOR UPDATE
        // Lock both accounts. Order by ID to prevent deadlocks.
        let (first_id, second_id) = if source_account_id < destination_account_id {
            (source_account_id, destination_account_id)
        } else {
            (destination_account_id, source_account_id)
        };

        let first_account = sqlx::query!(
            "SELECT id, balance, currency, status FROM accounts WHERE id = $1 FOR UPDATE",
            first_id
        ).fetch_one(&mut *tx).await.map_err(|_| LedgerError::AccountNotFound(first_id))?;

        let second_account = sqlx::query!(
            "SELECT id, balance, currency, status FROM accounts WHERE id = $1 FOR UPDATE",
            second_id
        ).fetch_one(&mut *tx).await.map_err(|_| LedgerError::AccountNotFound(second_id))?;

        if first_account.status != "ACTIVE" {
            return Err(LedgerError::AccountNotActive(first_id));
        }

        if second_account.status != "ACTIVE" {
            return Err(LedgerError::AccountNotActive(second_id));
        }

        if first_account.currency != currency || second_account.currency != currency {
            return Err(LedgerError::CurrencyMismatch);
        }

        let source_balance = if first_id == source_account_id {
            first_account.balance
        } else {
            second_account.balance
        };

        if source_balance < amount {
            return Err(LedgerError::InsufficientFunds(source_account_id));
        }

        // 2. Deduplication check (Idempotency Key)
        let insert_tx_result = sqlx::query!(
            "INSERT INTO transactions (id, idempotency_key, status, description) VALUES ($1, $2, $3, $4)",
            transaction_id, idempotency_key, "COMPLETED", description
        ).execute(&mut *tx).await;

        if let Err(e) = insert_tx_result {
            if let sqlx::Error::Database(ref db_err) = e {
                if db_err.constraint() == Some("transactions_idempotency_key_key") {
                    return Err(LedgerError::TransactionAlreadyExists);
                }
            }
            return Err(LedgerError::DatabaseError(e));
        }

        // 3. Update balances
        sqlx::query!(
            "UPDATE accounts SET balance = balance - $1, updated_at = CURRENT_TIMESTAMP WHERE id = $2",
            amount, source_account_id
        ).execute(&mut *tx).await.map_err(LedgerError::DatabaseError)?;

        sqlx::query!(
            "UPDATE accounts SET balance = balance + $1, updated_at = CURRENT_TIMESTAMP WHERE id = $2",
            amount, destination_account_id
        ).execute(&mut *tx).await.map_err(LedgerError::DatabaseError)?;

        // 4. Record ledger entries
        sqlx::query!(
            "INSERT INTO ledger_entries (id, transaction_id, account_id, amount, currency) VALUES ($1, $2, $3, $4, $5)",
            Uuid::new_v4(), transaction_id, source_account_id, -amount, currency
        ).execute(&mut *tx).await.map_err(LedgerError::DatabaseError)?;

        sqlx::query!(
            "INSERT INTO ledger_entries (id, transaction_id, account_id, amount, currency) VALUES ($1, $2, $3, $4, $5)",
            Uuid::new_v4(), transaction_id, destination_account_id, amount, currency
        ).execute(&mut *tx).await.map_err(LedgerError::DatabaseError)?;

        // Commit DB transaction
        tx.commit().await.map_err(LedgerError::DatabaseError)?;

        Ok(())
    }
}
