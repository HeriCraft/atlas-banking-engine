# Atlas Banking Engine (ABE)

## Purpose

The **Atlas Banking Engine (ABE)** is a highly secure, scalable, and resilient core banking ecosystem designed for Commercial Banks, Financial Institutions, and Mobile Money Operators (MMOs). 

The primary goal of ABE is to provide a unified platform that guarantees strict auditability, immutable financial state, and robust transaction processing. By leveraging a Zero-Trust Model, mTLS, granular RBAC (with Mandatory Justification workflows for high-risk actions), and an event-driven architecture, ABE is fully equipped to handle high-throughput scenarios, PCI-DSS compliance requirements, and ISO 20022 messaging standards.

## Architecture Overview

```mermaid
graph LR
    Client(("Client App")) -->|REST/gRPC| Gateway["atlas-gateway-api"]
    Gateway -->|mTLS gRPC| Ledger["atlas-core-ledger"]
    Gateway -.->|Token Check| Redis[("Redis")]
    Ledger -->|Tx Commit| DB[("PostgreSQL")]
    Ledger -->|Event Stream| Redpanda[("Redpanda")]
    Admin(("Portal Web")) -->|HTTPS| Gateway
```

The ABE ecosystem is split into three primary, domain-specific repositories/services:

1. **`atlas-core-ledger`**: The heart of the system. An Immutable Ledger Engine written in **Rust** that enforces double-entry accounting. It relies on **PostgreSQL** for relational state and **Redpanda** for immutable event streaming and audit trails.
2. **`atlas-gateway-api`**: The ingress API layer written in **Rust**. It handles routing, authentication (JWT), Redis-backed rate limiting, and exposes both REST and gRPC endpoints to external clients and partners.
3. **`atlas-portal-web`**: The unified frontend application built with **Angular 21**. It serves as both the administrative dashboard for bank operators and the client-facing portal.

## Documentation

For a deep dive into the system's design, security protocols (Zero-Trust), data flow, and threat models, please refer to the main architecture document:

- 🏗️ **[Global System Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md)**

### RFCs (Request for Comments)
For specific feature designs, data flow diagrams, and technical contracts, refer to the following RFCs:

- 📄 **[RFC 001: Account Provisioning & P2P Money Transfer (`docs/rfcs/001-account-provisioning-p2p.md`)](docs/rfcs/001-account-provisioning-p2p.md)**
- 📄 **[RFC 002: Customer & User Management System with Fine-Grained RBAC (`docs/rfcs/002-customer-user-management-rbac.md`)](docs/rfcs/002-customer-user-management-rbac.md)**
