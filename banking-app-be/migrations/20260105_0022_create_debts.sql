-- Create debts table for debt tracking
CREATE TABLE debts (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT REFERENCES accounts(id) ON DELETE SET NULL,
    debt_type VARCHAR(30) NOT NULL CHECK (debt_type IN ('credit_card', 'mortgage', 'auto_loan', 'student_loan', 'personal_loan', 'medical', 'other')),
    creditor_name VARCHAR(255) NOT NULL,
    original_amount NUMERIC(19, 4) NOT NULL,
    current_balance NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    interest_rate NUMERIC(6, 4) NOT NULL, -- APR as decimal (e.g., 0.1899 for 18.99%)
    minimum_payment NUMERIC(19, 4) NOT NULL,
    payment_due_day INTEGER CHECK (payment_due_day BETWEEN 1 AND 31),
    start_date DATE NOT NULL,
    expected_payoff_date DATE,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_debts_user ON debts(user_id);
CREATE INDEX idx_debts_type ON debts(debt_type);
CREATE INDEX idx_debts_active ON debts(is_active);
CREATE INDEX idx_debts_creditor ON debts(creditor_name);
