use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum LedgerError {
    #[error("Account not found: {0}")]
    AccountNotFound(Uuid),

    #[error("Insufficient funds for account: {0}")]
    InsufficientFunds(Uuid),

    #[error("Currency mismatch")]
    CurrencyMismatch,

    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("Transaction with this idempotency key already exists")]
    TransactionAlreadyExists,

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Event publisher error: {0}")]
    PublisherError(String),

    #[error("Invalid UUID format: {0}")]
    InvalidUuid(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

// Convert from parse errors if needed
impl From<uuid::Error> for LedgerError {
    fn From(err: uuid::Error) -> Self {
        LedgerError::InvalidUuid(err.to_string())
    }
}
