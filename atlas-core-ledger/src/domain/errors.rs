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

    #[error("Account not active (e.g. pending, suspended, frozen): {0}")]
    AccountNotActive(Uuid),

    #[error("Cannot transfer to the same account")]
    SelfTransferNotAllowed,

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

    #[error("Unauthorized: {0}")]
    Unauthorized(String),
}

// Convert from parse errors if needed
impl From<uuid::Error> for LedgerError {
    fn from(err: uuid::Error) -> Self {
        LedgerError::InvalidUuid(err.to_string())
    }
}
