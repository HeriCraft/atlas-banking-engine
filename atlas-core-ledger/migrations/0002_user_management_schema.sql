-- Alter existing accounts table to include status
ALTER TABLE accounts ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'PENDING';

-- Create tables for RBAC
CREATE TABLE roles (
    id UUID PRIMARY KEY,
    role_name VARCHAR(50) UNIQUE NOT NULL,
    description TEXT
);

CREATE TABLE permissions (
    id UUID PRIMARY KEY,
    permission_name VARCHAR(100) UNIQUE NOT NULL
);

-- Internal Staff
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    role_id UUID NOT NULL REFERENCES roles(id),
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE', -- ACTIVE, SUSPENDED, TERMINATED
    created_by UUID REFERENCES users(id), -- Tracks who created this user
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- External Clients
CREATE TABLE customers (
    id UUID PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE', -- ACTIVE, SUSPENDED, TERMINATED
    onboarded_by UUID NOT NULL REFERENCES users(id), -- Must be an AGENT
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Document storage for justified actions
CREATE TABLE justification_documents (
    id UUID PRIMARY KEY,
    uploader_id UUID NOT NULL, -- User ID (e.g., AGENT)
    document_url VARCHAR(512) NOT NULL,
    document_hash VARCHAR(256) NOT NULL, -- File checksum
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Immutable Audit Log
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY,
    actor_id UUID NOT NULL, -- ID of the User or Customer performing the action
    actor_type VARCHAR(20) NOT NULL, -- 'USER' or 'CUSTOMER'
    action VARCHAR(100) NOT NULL, -- e.g., 'ACCOUNT_FREEZE', 'CUSTOMER_ONBOARD'
    target_id UUID, -- ID of the affected entity
    target_type VARCHAR(50), -- e.g., 'ACCOUNT', 'CUSTOMER'
    reason TEXT, -- Mandatory for overrides
    justification_document_id UUID REFERENCES justification_documents(id),
    metadata JSONB, -- Additional context
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_audit_actor ON audit_logs(actor_id);
CREATE INDEX idx_audit_target ON audit_logs(target_id);

-- Insert predefined roles
INSERT INTO roles (id, role_name, description) VALUES
    ('00000000-0000-0000-0000-000000000001', 'ROLE_SUPERADMIN', 'System Administrator'),
    ('00000000-0000-0000-0000-000000000002', 'ROLE_ADMIN', 'Bank Administrator'),
    ('00000000-0000-0000-0000-000000000003', 'ROLE_AGENT', 'Customer Service Agent'),
    ('00000000-0000-0000-0000-000000000004', 'ROLE_FRONTOFFICE', 'Front Office Staff'),
    ('00000000-0000-0000-0000-000000000005', 'ROLE_BACKOFFICE', 'Back Office Staff'),
    ('00000000-0000-0000-0000-000000000006', 'ROLE_CUSTOMER', 'External Client');
