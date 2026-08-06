# Atlas Banking Engine (ABE) - Global System Architecture

## 1. Executive Summary
The Atlas Banking Engine (ABE) is a secure, high-performance, and scalable banking ecosystem designed for Commercial Banks, Financial Institutions, and Mobile Money Operators (MMOs). It strictly adheres to a Zero-Trust Model, is PCI-DSS compliant, ISO 20022 ready, and ensures a completely immutable audit trail for all financial operations.

## 2. High-Level Architecture

The ABE ecosystem is functionally partitioned into three primary repositories:

1. **`atlas-core-ledger`**: The Immutable Ledger Engine. Responsible for double-entry accounting, transaction immutability, balance calculations, and core financial state. Built in **Rust** using **PostgreSQL** (relational state) and **Redpanda** (Kafka-compatible event streaming for immutable audit logs).
2. **`atlas-gateway-api`**: The API Gateway & Webservice layer. Acts as the ingress point for all external clients, handling authentication, fine-grained Role-Based Access Control (RBAC), rate limiting, and request validation (including cryptographic Justification payloads) before routing them internally. Built in **Rust** using **Redis** (caching, rate-limiting) and exposes both **REST** and **gRPC** endpoints.
3. **`atlas-portal-web`**: The Administrative Dashboard and Client Portal. A monolithic frontend built with **Angular 21**, providing interfaces for bank operators, system administrators, and client support teams.

### 2.1 Component Interaction & Data Flow

```mermaid
flowchart TD
    subgraph External_Clients ["External Clients"]
        Web["atlas-portal-web (Angular 21)"]
        MobileApp["Mobile / Third-Party Apps"]
        B2B["B2B ISO 20022 Integrations"]
    end

    subgraph API_Gateway ["API Gateway Layer"]
        Auth["Authentication & Rate Limiting"]
        REST["REST Endpoint"]
        gRPC_In["gRPC Endpoint"]
    end

    subgraph Core_Ledger ["Core Ledger Layer"]
        TxEngine["Transaction Engine"]
        AccountSvc["Account Service"]
    end

    subgraph Persistence_Layer ["Persistence Layer"]
        PostgreSQL[("PostgreSQL")]
        Redis[("Redis Cache")]
        Redpanda[("Redpanda Event Stream")]
    end

    Web -->|HTTPS / REST| Auth
    MobileApp -->|HTTPS / REST| Auth
    B2B -->|mTLS / gRPC| gRPC_In


    Auth --> REST
    REST -->|mTLS / gRPC| TxEngine
    REST -->|mTLS / gRPC| AccountSvc
    gRPC_In -->|mTLS / gRPC| TxEngine

    Auth -.->|Token Val| Redis
    TxEngine -->|Commit Tx| PostgreSQL
    TxEngine -->|Publish Event| Redpanda
    AccountSvc -->|Read/Write| PostgreSQL
```

## 3. Security Architecture (Zero-Trust Model)

ABE implements a strict Zero-Trust Model across all communication boundaries:
- **mTLS Everywhere**: All internal service-to-service communication (e.g., `atlas-gateway-api` to `atlas-core-ledger`) is secured using mutual TLS.
- **PCI-DSS Compliance**: No sensitive cardholder data (PAN, CVV) is logged. Vaulting and tokenization are employed for any required payment instruments.
- **Authentication & Authorization (Granular RBAC)**: Handled at the API Gateway using short-lived JWTs with strict entity separation (Internal Users vs. External Customers). Roles (e.g., `SUPERADMIN`, `ADMIN`, `AGENT`) dictate strict hierarchies and access rights.
- **Justification Integrity**: Any high-risk action (e.g., account freezes, soft-deletes) requires a cryptographic document upload and mandatory textual reason, tied atomically to the core database action and immutable audit log.

### 3.1 Authentication Information Flow

```mermaid
sequenceDiagram
    participant C as Client
    participant G as atlas-gateway-api
    participant R as Redis (Session Cache)
    participant Core as atlas-core-ledger

    C->>G: POST /auth/login (Credentials)
    G->>R: Validate Credentials/Generate JWT
    R-->>G: JWT Session Token
    G-->>C: Return JWT

    C->>G: POST /v1/resource (Authorization: Bearer JWT)
    G->>R: Verify Token & Check RBAC
    R-->>G: Valid
    G->>Core: mTLS gRPC Request
    Core-->>G: gRPC Response
    G-->>C: 200 OK
```

## 4. Threat Model

| Threat | Mitigation Strategy |
|--------|---------------------|
| **Man-in-the-Middle (MitM) Attacks** | Strict mTLS enforced between all microservices. Public endpoints force TLS 1.3. |
| **Replay Attacks** | Mandatory Idempotency Keys (`Idempotency-Key` header) for all mutating API endpoints, verified via Redis/PostgreSQL. |
| **Data Tampering (Internal)** | All transactions are published to Redpanda as an immutable event stream. PostgreSQL ledgers use cryptographic hashing/chaining (optional) to detect tampering. |
| **DDoS Attacks** | Redis-backed rate limiting at the `atlas-gateway-api` level per IP, API Key, and Tenant. |
| **SQL Injection** | Exclusive use of parameterized queries and ORM/Query Builders in Rust. Strict input validation at the gateway boundary. |
| **Unauthorized High-Risk Actions** | Mandatory cryptographic justification document uploads and atomic audit logging for all account overrides (Freeze/Soft-Delete). Strict RBAC hierarchy separating Internal Users from External Customers. |

## 5. ISO 20022 Readiness
All internal messages and data structures are designed to be trivially mapped to ISO 20022 standard formats (e.g., `pacs.008` for Customer Credit Transfers), ensuring seamless integration with global payment networks.
