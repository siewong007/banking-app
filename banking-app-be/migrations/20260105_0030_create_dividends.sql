-- Create dividends table for tracking dividend income
CREATE TABLE dividends (
    id BIGSERIAL PRIMARY KEY,
    asset_id BIGINT NOT NULL REFERENCES investment_assets(id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    amount NUMERIC(18, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    ex_dividend_date DATE,
    pay_date DATE NOT NULL,
    dividend_type VARCHAR(20) NOT NULL CHECK (dividend_type IN ('cash', 'stock', 'special', 'qualified', 'non_qualified')),
    shares_held_at_record NUMERIC(18, 8),
    per_share_amount NUMERIC(18, 6),
    is_reinvested BOOLEAN DEFAULT FALSE NOT NULL,
    reinvested_transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_dividends_asset ON dividends(asset_id);
CREATE INDEX idx_dividends_user ON dividends(user_id);
CREATE INDEX idx_dividends_pay_date ON dividends(pay_date);
CREATE INDEX idx_dividends_type ON dividends(dividend_type);
