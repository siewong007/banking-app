-- Create accounts table
CREATE TABLE accounts (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_number VARCHAR(20) UNIQUE NOT NULL,
    account_type VARCHAR(50) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    balance NUMERIC(19, 4) DEFAULT 0.00 NOT NULL,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create index on user_id
CREATE INDEX idx_accounts_user_id ON accounts(user_id);

-- Create index on account_number
CREATE INDEX idx_accounts_account_number ON accounts(account_number);

-- Create index on is_active
CREATE INDEX idx_accounts_is_active ON accounts(is_active);
