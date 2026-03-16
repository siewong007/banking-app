-- Create savings_rules table for automatic savings
CREATE TABLE savings_rules (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    goal_id BIGINT REFERENCES financial_goals(id) ON DELETE SET NULL,
    source_account_id BIGINT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    destination_account_id BIGINT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    rule_type VARCHAR(30) NOT NULL CHECK (rule_type IN ('round_up', 'percentage', 'fixed_amount', 'spare_change')),
    amount NUMERIC(19, 4), -- For fixed_amount type
    percentage NUMERIC(5, 2), -- For percentage type
    round_up_to NUMERIC(10, 2) DEFAULT 1.00 NOT NULL, -- Round up to nearest X
    max_per_transaction NUMERIC(19, 4),
    max_per_month NUMERIC(19, 4),
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    total_saved NUMERIC(19, 4) DEFAULT 0 NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_savings_rules_user ON savings_rules(user_id);
CREATE INDEX idx_savings_rules_goal ON savings_rules(goal_id);
CREATE INDEX idx_savings_rules_active ON savings_rules(is_active);
CREATE INDEX idx_savings_rules_source ON savings_rules(source_account_id);
CREATE INDEX idx_savings_rules_dest ON savings_rules(destination_account_id);
