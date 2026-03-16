-- Create transactions table
CREATE TABLE transactions (
    id BIGSERIAL PRIMARY KEY,
    from_account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    to_account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    amount NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    transaction_type VARCHAR(50) NOT NULL,
    description TEXT,
    status VARCHAR(20) DEFAULT 'pending' NOT NULL,
    reference_number VARCHAR(50) UNIQUE,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create index on from_account_id
CREATE INDEX idx_transactions_from_account ON transactions(from_account_id);

-- Create index on to_account_id
CREATE INDEX idx_transactions_to_account ON transactions(to_account_id);

-- Create index on status
CREATE INDEX idx_transactions_status ON transactions(status);

-- Create index on created_at (descending for recent first)
CREATE INDEX idx_transactions_created_at ON transactions(created_at DESC);
