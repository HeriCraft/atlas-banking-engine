# RFC 002: Customer & User Management System with Fine-Grained RBAC

**Status:** Proposed  
**Author:** HeriCraft  
**Target Domain:** Commercial Banks, Financial Institutions, Mobile Money Operators (MMOs)

## 1. Objective
Define the technical specification for Customer and internal User management within the Atlas Banking Engine (ABE). This RFC enforces a strict, hierarchical Role-Based Access Control (RBAC) model to ensure that high-risk actions are justified, tracked, and immutably audited.

## 2. Key Domain Vocabulary
- **User**: Internal bank staff or operational personnel. This includes `SUPERADMIN`, `ADMIN`, `AGENT`, `FRONTOFFICE`, and `BACKOFFICE` roles.
- **Customer** (or Client): External retail or corporate banking clients who hold accounts and interact via client-facing portals or mobile endpoints.

## 3. Functional Requirements & RBAC Matrix

### 3.1 `ROLE_SUPERADMIN`
- **User Management**: Can ONLY create `ROLE_ADMIN` users.
- **Platform Management**: Can update global platform configuration settings via the Portal.

### 3.2 `ROLE_ADMIN`
- **User Management**: Can ONLY create `ROLE_AGENT`, `ROLE_FRONTOFFICE`, and `ROLE_BACKOFFICE` users.
- **Security Actions**: Can reset passwords for users under their management. Can suspend/reactivate user profiles within their scope.
- **Audit & Telemetry**: 
  - Can track action history (audit logs) of managed users, with filtering by user ID/name.
  - Can track all account movements with filtering by account number or customer ID.
  - Can monitor real-time transaction streams and telemetry data.

### 3.3 `ROLE_AGENT`
- **Customer Onboarding**: Can ONLY onboard/create `ROLE_CUSTOMER` entities. Cannot view default credentials (the system generates a default password and emails it directly to the Customer with login instructions).
- **Audit & History**: 
  - Can track `ROLE_CUSTOMER` action and audit history.
  - Can track all accounts registered under a specific `ROLE_CUSTOMER` and view their history.
- **High-Risk Actions (Justification Required)**:
  - **Password Resets**: Can reset `ROLE_CUSTOMER` passwords ONLY when attaching a justification file (signed document upload) and a mandatory text reason.
  - **Account Status (Freeze/Unfreeze)**: Can Freeze and Unfreeze accounts by uploading justification files (e.g., PDF/email) and providing mandatory reasons.
  - **Account Termination**: Can Soft-Delete/Terminate accounts and user profiles, requiring justification file uploads and mandatory reasons.

### 3.4 `ROLE_CUSTOMER`
- **Access**: Can log into the Portal/Mobile endpoints.
- **Visibility**: Can ONLY view their own account balances and transaction history.
- **Transactions**: Can execute P2P transfer transactions to another valid account. (Validation rule: Transfers to the exact same source account are strictly prohibited).

### 3.5 Business Flow: High-Risk Action (e.g., Account Freeze)

```mermaid
flowchart TD
    A(("Bank Agent")) -->|Initiates Account Freeze| B{"Uploads Justification?"}
    B -- No --> C["Action Blocked (Validation Error)"]
    B -- Yes --> D["System Validates Document"]
    D --> E["Store Document & Append Audit Log"]
    E --> F["Update Account Status to FROZEN"]
    F --> G(("Notify Customer (Account Frozen)"))
```

### 3.6 Technical Data Flow: Execute Override

```mermaid
sequenceDiagram
    participant Agent
    participant Gateway as atlas-gateway-api
    participant Core as atlas-core-ledger
    participant DB as PostgreSQL
    
    Agent->>Gateway: POST /v1/accounts/123/freeze (Justification PDF)
    Gateway->>Gateway: Validate JWT & RBAC
    Gateway->>Core: gRPC ExecuteOverride
    Core->>DB: BEGIN Transaction
    Core->>DB: INSERT INTO justification_documents
    Core->>DB: UPDATE accounts SET status='FROZEN'
    Core->>DB: INSERT INTO audit_logs
    Core->>DB: COMMIT Transaction
    Core-->>Gateway: ActionResponse
    Gateway-->>Agent: 200 OK (Audit ID)
```

## 4. Technical Specifications

### 4.1 JWT Claims Specification
All authenticated requests routed through `atlas-gateway-api` will carry a standardized JWT payload. 

```json
{
  "sub": "b2f6b8c9-1234-4567-89ab-cdef01234567",  // User or Customer ID
  "type": "USER",                                 // 'USER' or 'CUSTOMER'
  "tenant_id": "bank_tenant_01",
  "role": "ROLE_AGENT",
  "permissions": [
    "customer:create",
    "customer:read_history",
    "account:freeze"
  ],
  "iat": 1691350000,
  "exp": 1691353600
}
```

### 4.2 Database DDL Schema (PostgreSQL)

```sql
-- executed in atlas-core-ledger or an auth-specific database

CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    role_name VARCHAR(50) UNIQUE NOT NULL,
    description TEXT
);

CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    permission_name VARCHAR(100) UNIQUE NOT NULL
);

-- Internal Staff
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    role_id UUID NOT NULL REFERENCES roles(id),
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE', -- ACTIVE, SUSPENDED, TERMINATED
    created_by UUID REFERENCES users(id), -- Tracks who created this user
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- External Clients
CREATE TABLE customers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE', -- ACTIVE, SUSPENDED, TERMINATED
    onboarded_by UUID NOT NULL REFERENCES users(id), -- Must be an AGENT
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Document storage for justified actions
CREATE TABLE justification_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    uploader_id UUID NOT NULL, -- User ID (e.g., AGENT)
    document_url VARCHAR(512) NOT NULL,
    document_hash VARCHAR(256) NOT NULL, -- File checksum
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Immutable Audit Log
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_id UUID NOT NULL, -- ID of the User or Customer performing the action
    actor_type VARCHAR(20) NOT NULL, -- 'USER' or 'CUSTOMER'
    action VARCHAR(100) NOT NULL, -- e.g., 'ACCOUNT_FREEZE', 'CUSTOMER_ONBOARD'
    target_id UUID, -- ID of the affected entity
    target_type VARCHAR(50), -- e.g., 'ACCOUNT', 'CUSTOMER'
    reason TEXT, -- Mandatory for overrides
    justification_document_id UUID REFERENCES justification_documents(id),
    metadata JSONB, -- Additional context
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_actor ON audit_logs(actor_id);
CREATE INDEX idx_audit_target ON audit_logs(target_id);
```

### 4.3 Protobuf Contracts (.proto)

```protobuf
syntax = "proto3";
package atlas.auth.v1;

import "google/protobuf/timestamp.proto";

// --- Enums ---
enum UserRole {
    ROLE_UNSPECIFIED = 0;
    ROLE_SUPERADMIN = 1;
    ROLE_ADMIN = 2;
    ROLE_AGENT = 3;
    ROLE_FRONTOFFICE = 4;
    ROLE_BACKOFFICE = 5;
    ROLE_CUSTOMER = 6;
}

// --- Auth Definitions ---
message LoginRequest {
    string email = 1;
    string password = 2;
}

message LoginResponse {
    string token = 1; // JWT Token
    UserRole role = 2;
}

// --- User & Customer Management ---
message CreateUserRequest {
    string email = 1;
    UserRole role = 2; // Validated strictly by caller's role
}

message CreateCustomerRequest {
    string email = 1;
    string full_name = 2;
    // Password is auto-generated by the system and omitted here.
}

// --- High-Risk Action Overrides ---
message Justification {
    string reason = 1;
    string document_url = 2;
    string document_hash = 3;
}

message AccountOverrideRequest {
    string account_id = 1;
    OverrideAction action = 2;
    Justification justification = 3;
}

enum OverrideAction {
    ACTION_UNSPECIFIED = 0;
    ACTION_FREEZE = 1;
    ACTION_UNFREEZE = 2;
    ACTION_SOFT_DELETE = 3;
}

message CustomerPasswordResetRequest {
    string customer_id = 1;
    Justification justification = 2;
}

// --- Services ---
service AuthService {
    rpc Login(LoginRequest) returns (LoginResponse);
}

service UserManagementService {
    rpc CreateUser(CreateUserRequest) returns (CreateUserResponse);
    rpc CreateCustomer(CreateCustomerRequest) returns (CreateCustomerResponse);
    rpc ResetCustomerPassword(CustomerPasswordResetRequest) returns (ActionResponse);
}

service AccountActionService {
    rpc ExecuteOverride(AccountOverrideRequest) returns (ActionResponse);
}

message CreateUserResponse {
    string id = 1;
    google.protobuf.Timestamp created_at = 2;
}

message CreateCustomerResponse {
    string customer_id = 1;
    google.protobuf.Timestamp created_at = 2;
}

message ActionResponse {
    bool success = 1;
    string audit_id = 2;
}
```

## 5. Security & Validation Rules
- **Cross-Account P2P Transfer Restriction**: The `TransferRequest` logic must strictly validate that `from_account_id != to_account_id`.
- **Justification Integrity**: Any gRPC request containing a `Justification` message will automatically create a record in `justification_documents` and `audit_logs` atomically with the core action. If document processing fails, the action fails (rollback).
