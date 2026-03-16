-- Create budget_periods table for tracking actual vs budget per period
CREATE TABLE budget_periods (
    id BIGSERIAL PRIMARY KEY,
    budget_id BIGINT NOT NULL REFERENCES budgets(id) ON DELETE CASCADE,
    period_start DATE NOT NULL,
    period_end DATE NOT NULL,
    budgeted_amount NUMERIC(19, 4) NOT NULL,
    actual_amount NUMERIC(19, 4) DEFAULT 0 NOT NULL,
    rollover_amount NUMERIC(19, 4) DEFAULT 0 NOT NULL,
    status VARCHAR(20) DEFAULT 'active' NOT NULL CHECK (status IN ('active', 'completed', 'over_budget')),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(budget_id, period_start)
);

-- Create indexes
CREATE INDEX idx_budget_periods_budget ON budget_periods(budget_id);
CREATE INDEX idx_budget_periods_dates ON budget_periods(period_start, period_end);
CREATE INDEX idx_budget_periods_status ON budget_periods(status);
