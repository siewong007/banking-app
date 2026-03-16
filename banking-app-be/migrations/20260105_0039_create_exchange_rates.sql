-- Create exchange_rates table for currency conversion
CREATE TABLE exchange_rates (
    id BIGSERIAL PRIMARY KEY,
    base_currency VARCHAR(3) NOT NULL,
    target_currency VARCHAR(3) NOT NULL,
    rate NUMERIC(18, 8) NOT NULL,
    rate_date DATE NOT NULL,
    source VARCHAR(50) DEFAULT 'open_exchange_rates' NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(base_currency, target_currency, rate_date)
);

-- Create indexes
CREATE INDEX idx_exchange_rates_currencies ON exchange_rates(base_currency, target_currency);
CREATE INDEX idx_exchange_rates_date ON exchange_rates(rate_date DESC);

-- Insert some initial exchange rates (USD base)
INSERT INTO exchange_rates (base_currency, target_currency, rate, rate_date, source) VALUES
('USD', 'EUR', 0.92, CURRENT_DATE, 'system'),
('USD', 'GBP', 0.79, CURRENT_DATE, 'system'),
('USD', 'JPY', 148.50, CURRENT_DATE, 'system'),
('USD', 'CAD', 1.36, CURRENT_DATE, 'system'),
('USD', 'AUD', 1.54, CURRENT_DATE, 'system'),
('USD', 'CHF', 0.88, CURRENT_DATE, 'system'),
('USD', 'CNY', 7.24, CURRENT_DATE, 'system'),
('USD', 'INR', 83.12, CURRENT_DATE, 'system'),
('USD', 'MXN', 17.15, CURRENT_DATE, 'system'),
('USD', 'BRL', 4.97, CURRENT_DATE, 'system');
