use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AccountStatus {
    Pending,
    Active,
    Suspended,
    Terminated,
    Frozen,
}

impl ToString for AccountStatus {
    fn to_string(&self) -> String {
        match self {
            AccountStatus::Pending => "PENDING".to_string(),
            AccountStatus::Active => "ACTIVE".to_string(),
            AccountStatus::Suspended => "SUSPENDED".to_string(),
            AccountStatus::Terminated => "TERMINATED".to_string(),
            AccountStatus::Frozen => "FROZEN".to_string(),
        }
    }
}

impl std::str::FromStr for AccountStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "PENDING" => Ok(AccountStatus::Pending),
            "ACTIVE" => Ok(AccountStatus::Active),
            "SUSPENDED" => Ok(AccountStatus::Suspended),
            "TERMINATED" => Ok(AccountStatus::Terminated),
            "FROZEN" => Ok(AccountStatus::Frozen),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub tenant_id: String,
    pub currency: String,
    pub balance: Decimal,
    pub status: AccountStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub idempotency_key: String,
    pub status: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub account_id: Uuid,
    pub amount: Decimal,
    pub currency: String,
    pub created_at: DateTime<Utc>,
}

// -----------------------------------------------------------------------------
// Identity & Access Management (RBAC)
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    SuperAdmin,
    Admin,
    Agent,
    FrontOffice,
    BackOffice,
    Customer,
}

impl Role {
    pub fn can_freeze_accounts(&self) -> bool {
        matches!(self, Role::SuperAdmin | Role::Admin | Role::Agent)
    }

    pub fn can_onboard_customers(&self) -> bool {
        matches!(self, Role::SuperAdmin | Role::Admin | Role::Agent)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: Role,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub status: String,
    pub onboarded_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// -----------------------------------------------------------------------------
// Immutability: Value Objects
// -----------------------------------------------------------------------------

/// Immutable Justification Value Object for audit trails.
/// Once created, it cannot be modified, guaranteeing the integrity
/// of audit reasons and justification document links in memory before persistence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Justification {
    reason: String,
    document_url: Option<String>,
}

impl Justification {
    pub fn new(reason: impl Into<String>, document_url: Option<String>) -> Self {
        Self {
            reason: reason.into(),
            document_url,
        }
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub fn document_url(&self) -> Option<&str> {
        self.document_url.as_deref()
    }
}
