-- Create budgets table for budget management
CREATE TABLE budgets (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category_id BIGINT REFERENCES expense_categories(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    amount NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    cycle_type VARCHAR(20) NOT NULL CHECK (cycle_type IN ('weekly', 'biweekly', 'monthly', 'quarterly', 'yearly')),
    start_date DATE NOT NULL,
    end_date DATE, -- NULL means ongoing
    rollover_unused BOOLEAN DEFAULT FALSE NOT NULL,
    alert_threshold NUMERIC(5, 2) DEFAULT 80.00 NOT NULL, -- Percentage threshold for alerts
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_budgets_user_id ON budgets(user_id);
CREATE INDEX idx_budgets_category_id ON budgets(category_id);
CREATE INDEX idx_budgets_active ON budgets(is_active);
CREATE INDEX idx_budgets_cycle ON budgets(cycle_type);
CREATE INDEX idx_budgets_dates ON budgets(start_date, end_date);
