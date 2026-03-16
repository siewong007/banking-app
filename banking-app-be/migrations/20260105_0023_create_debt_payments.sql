-- Create debt_payments table for tracking debt payments
CREATE TABLE debt_payments (
    id BIGSERIAL PRIMARY KEY,
    debt_id BIGINT NOT NULL REFERENCES debts(id) ON DELETE CASCADE,
    transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
    payment_date DATE NOT NULL,
    amount NUMERIC(19, 4) NOT NULL,
    principal_paid NUMERIC(19, 4) NOT NULL,
    interest_paid NUMERIC(19, 4) NOT NULL,
    fees_paid NUMERIC(19, 4) DEFAULT 0 NOT NULL,
    balance_after NUMERIC(19, 4) NOT NULL,
    payment_type VARCHAR(20) NOT NULL CHECK (payment_type IN ('minimum', 'extra', 'payoff')),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_debt_payments_debt ON debt_payments(debt_id);
CREATE INDEX idx_debt_payments_date ON debt_payments(payment_date);
CREATE INDEX idx_debt_payments_type ON debt_payments(payment_type);
