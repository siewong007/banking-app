-- Create income_sources table for income management
CREATE TABLE income_sources (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    name VARCHAR(255) NOT NULL,
    income_type VARCHAR(30) NOT NULL CHECK (income_type IN ('salary', 'freelance', 'investment', 'rental', 'side_hustle', 'pension', 'social_security', 'bonus', 'commission', 'tips', 'other')),
    expected_amount NUMERIC(19, 4),
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    frequency VARCHAR(20) CHECK (frequency IN ('weekly', 'biweekly', 'monthly', 'quarterly', 'yearly', 'irregular')),
    next_payment_date DATE,
    is_taxable BOOLEAN DEFAULT TRUE NOT NULL,
    tax_withholding_rate NUMERIC(5, 2),
    employer_name VARCHAR(255),
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_income_sources_user ON income_sources(user_id);
CREATE INDEX idx_income_sources_type ON income_sources(income_type);
CREATE INDEX idx_income_sources_active ON income_sources(is_active);
CREATE INDEX idx_income_sources_next_payment ON income_sources(next_payment_date);
