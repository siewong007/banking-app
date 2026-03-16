-- Create bills table for bill tracking
CREATE TABLE bills (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    payee_name VARCHAR(255) NOT NULL,
    category_id BIGINT REFERENCES expense_categories(id) ON DELETE SET NULL,
    amount NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    due_day_of_month INTEGER CHECK (due_day_of_month BETWEEN 1 AND 31),
    frequency VARCHAR(20) NOT NULL CHECK (frequency IN ('one_time', 'weekly', 'biweekly', 'monthly', 'quarterly', 'yearly')),
    next_due_date DATE NOT NULL,
    reminder_days_before INTEGER DEFAULT 3 NOT NULL,
    auto_pay_enabled BOOLEAN DEFAULT FALSE NOT NULL,
    auto_pay_account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    website_url VARCHAR(500),
    notes TEXT,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_bills_user_id ON bills(user_id);
CREATE INDEX idx_bills_next_due ON bills(next_due_date);
CREATE INDEX idx_bills_active ON bills(is_active);
CREATE INDEX idx_bills_category ON bills(category_id);
