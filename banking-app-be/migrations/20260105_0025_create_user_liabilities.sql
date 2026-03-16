-- Create user_liabilities table for non-debt liabilities
CREATE TABLE user_liabilities (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    liability_type VARCHAR(30) NOT NULL CHECK (liability_type IN ('tax_owed', 'legal', 'contingent', 'other')),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    amount NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    due_date DATE,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_user_liabilities_user ON user_liabilities(user_id);
CREATE INDEX idx_user_liabilities_type ON user_liabilities(liability_type);
CREATE INDEX idx_user_liabilities_active ON user_liabilities(is_active);
