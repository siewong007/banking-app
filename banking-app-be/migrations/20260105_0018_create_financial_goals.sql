-- Create financial_goals table for savings goals
CREATE TABLE financial_goals (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL, -- Dedicated savings account
    name VARCHAR(255) NOT NULL,
    description TEXT,
    goal_type VARCHAR(50) DEFAULT 'savings' NOT NULL CHECK (goal_type IN ('savings', 'emergency_fund', 'vacation', 'house', 'car', 'education', 'retirement', 'debt_payoff', 'investment', 'other')),
    target_amount NUMERIC(19, 4) NOT NULL,
    current_amount NUMERIC(19, 4) DEFAULT 0 NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    target_date DATE,
    icon VARCHAR(50),
    color VARCHAR(7),
    priority INTEGER DEFAULT 1 NOT NULL,
    status VARCHAR(20) DEFAULT 'active' NOT NULL CHECK (status IN ('active', 'paused', 'completed', 'cancelled')),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_financial_goals_user ON financial_goals(user_id);
CREATE INDEX idx_financial_goals_status ON financial_goals(status);
CREATE INDEX idx_financial_goals_type ON financial_goals(goal_type);
CREATE INDEX idx_financial_goals_target_date ON financial_goals(target_date);
