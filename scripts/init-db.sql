-- Initialize the database
CREATE SCHEMA IF NOT EXISTS abe_core;
CREATE TABLE IF NOT EXISTS abe_core.transactions (
    id UUID PRIMARY KEY,
    amount DECIMAL(15, 2) NOT NULL,
    status VARCHAR(50) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
