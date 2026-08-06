# RFC 001: Account Provisioning & P2P Money Transfer (Bank & Mobile Money Routing)

**Status:** Proposed  
**Author:** HeriCraft  
**Target Domain:** Commercial Banks, Financial Institutions, Mobile Money Operators (MMOs)

## 1. Objective
Define the technical specification for provisioning new financial accounts and executing Peer-to-Peer (P2P) money transfers across internal bank accounts and external Mobile Money wallets. This RFC covers data contracts, database schemas, and data flow.

## 2. Requirements
- **Account Provisioning**: Ability to create distinct ledgers for users (e.g., Checking, Savings, Mobile Wallet).
- **P2P Transfer**: Atomic transfers between two accounts (Intra-bank) and routing logic for out-of-network transfers (Inter-bank / MMO).
- **Security & Idempotency**: All requests must be idempotent. Access Control strictly adheres to the granular RBAC model defined in RFC 002 (e.g., only `AGENT`s can provision accounts, only `CUSTOMER`s can execute transfers from their own accounts).
- **Auditability**: Every transaction must be logged to the immutable event stream (Redpanda).

## 3. Flow Diagrams

### 3.1 Business Flow: P2P Transfer

```mermaid
flowchart TD
    A(("Customer (Sender)")) -->|Initiates P2P Transfer| B{"Sufficient Balance?"}
    B -- No --> C["Reject Transfer"]
    C --> D(("Notify Sender (Failed)"))
    B -- Yes --> E["Deduct Funds"]
    E --> F["Credit Receiver"]
    F --> G(("Notify Sender (Success)"))
    F --> H(("Notify Receiver (Success)"))
```

### 3.2 Technical Data Flow: Account Provisioning Use Case

```mermaid
sequenceDiagram
    participant Admin
    participant Gateway as atlas-gateway-api
    participant Core as atlas-core-ledger
    participant DB as PostgreSQL

    Admin->>Gateway: POST /v1/accounts (User Info, Type)
    Gateway->>Core: gRPC CreateAccountRequest
    Core->>DB: INSERT INTO accounts
    DB-->>Core: Return UUID
    Core-->>Gateway: CreateAccountResponse
    Gateway-->>Admin: 201 Created (Account ID)
```

### 3.3 Technical Data Flow: P2P Money Transfer Use Case

```mermaid
sequenceDiagram
    participant Client
    participant API as atlas-gateway-api
    participant Redis as Redis Cache
    participant Core as atlas-core-ledger
    participant DB as PostgreSQL
    participant RP as Redpanda

    Client->>API: POST /v1/transfers (Idempotency-Key)
    API->>Redis: Check Idempotency-Key
    alt Key Exists
        Redis-->>API: Return cached response
        API-->>Client: 200 OK (Cached)
    else Key New
        API->>Core: gRPC TransferRequest
        Core->>DB: BEGIN Transaction
        Core->>DB: Debit Sender (Check Balance)
        Core->>DB: Credit Receiver
        Core->>DB: COMMIT Transaction
        Core->>RP: Publish TransferEvent
        Core-->>API: gRPC TransferResponse
        API->>Redis: Cache response against Idempotency-Key
        API-->>Client: 201 Created
    end
```

## 4. API Contracts

### 4.1 gRPC Protobuf Definitions
The following definitions specify the contract between `atlas-gateway-api` and `atlas-core-ledger`.

```protobuf
syntax = "proto3";
package atlas.ledger.v1;

import "google/protobuf/timestamp.proto";

// Account Provisioning
message CreateAccountRequest {
    string idempotency_key = 1;
    string owner_id = 2;
    string currency = 3;
    AccountType type = 4;
}

enum AccountType {
    ACCOUNT_TYPE_UNSPECIFIED = 0;
    ACCOUNT_TYPE_CHECKING = 1;
    ACCOUNT_TYPE_SAVINGS = 2;
    ACCOUNT_TYPE_MOBILE_MONEY = 3;
}

message CreateAccountResponse {
    string account_id = 1;
    string status = 2;
    google.protobuf.Timestamp created_at = 3;
}

// P2P Transfer
message TransferRequest {
    string idempotency_key = 1;
    string from_account_id = 2;
    string to_account_id = 3;
    int64 amount = 4; // Minor units (e.g., cents)
    string currency = 5;
    string memo = 6;
}

message TransferResponse {
    string transaction_id = 1;
    string status = 2;
    google.protobuf.Timestamp executed_at = 3;
}

service LedgerService {
    rpc CreateAccount(CreateAccountRequest) returns (CreateAccountResponse);
    rpc ExecuteTransfer(TransferRequest) returns (TransferResponse);
}
```

### 4.2 REST API Endpoints (atlas-gateway-api)

**POST /v1/accounts**
- **Headers**: `Authorization: Bearer <JWT>`, `Idempotency-Key: <UUID>`
- **Body**: `{ "owner_id": "user_123", "currency": "USD", "type": "CHECKING" }`

**POST /v1/transfers**
- **Headers**: `Authorization: Bearer <JWT>`, `Idempotency-Key: <UUID>`
- **Body**: `{ "from_account_id": "acc_123", "to_account_id": "acc_456", "amount": 5000, "currency": "USD", "memo": "Dinner" }`

## 5. Database Schemas (PostgreSQL DDL)

```sql
-- executed in atlas-core-ledger

CREATE TABLE IF NOT EXISTS accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id VARCHAR(255) NOT NULL,
    currency CHAR(3) NOT NULL,
    account_type VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Core Ledger Entries (Double-entry accounting)
CREATE TABLE IF NOT EXISTS ledger_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL,
    account_id UUID NOT NULL REFERENCES accounts(id),
    amount_minor_units BIGINT NOT NULL, -- positive for credit, negative for debit
    currency CHAR(3) NOT NULL,
    direction VARCHAR(10) NOT NULL, -- 'CREDIT' or 'DEBIT'
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT zero_sum CHECK (amount_minor_units != 0)
);

CREATE INDEX idx_ledger_account ON ledger_entries(account_id);
CREATE INDEX idx_ledger_transaction ON ledger_entries(transaction_id);

-- Current Balances (Materialized view / Fast lookup table updated via trigger/code)
CREATE TABLE IF NOT EXISTS account_balances (
    account_id UUID PRIMARY KEY REFERENCES accounts(id),
    balance_minor_units BIGINT NOT NULL DEFAULT 0,
    currency CHAR(3) NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT non_negative_balance CHECK (balance_minor_units >= 0)
);
```

## 6. Security, Idempotency, and Audit Trail

- **Security**: Endpoint requests are authenticated via JWTs. `atlas-gateway-api` translates REST to gRPC over mTLS.
- **Idempotency**: All requests use an `Idempotency-Key`. The gateway intercepts requests, checking Redis for duplicate keys within a 24-hour window. If a duplicate is found, the cached outcome is returned, preventing double-spending.
- **Immutable Audit Trail**: On successful commit in PostgreSQL, a `TransferCompletedEvent` is published to Redpanda. This allows for historical rebuilding of state and asynchronous processing by downstream risk or notification services. No UPDATE or DELETE operations are permitted on `ledger_entries`.
