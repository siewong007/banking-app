-- Create goal_contributions table for tracking contributions to goals
CREATE TABLE goal_contributions (
    id BIGSERIAL PRIMARY KEY,
    goal_id BIGINT NOT NULL REFERENCES financial_goals(id) ON DELETE CASCADE,
    transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
    savings_rule_id BIGINT REFERENCES savings_rules(id) ON DELETE SET NULL,
    amount NUMERIC(19, 4) NOT NULL,
    contribution_type VARCHAR(20) NOT NULL CHECK (contribution_type IN ('manual', 'automatic', 'round_up', 'percentage')),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_goal_contributions_goal ON goal_contributions(goal_id);
CREATE INDEX idx_goal_contributions_date ON goal_contributions(created_at);
CREATE INDEX idx_goal_contributions_type ON goal_contributions(contribution_type);
CREATE INDEX idx_goal_contributions_rule ON goal_contributions(savings_rule_id);
