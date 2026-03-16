-- Create stock_holdings table
-- This table tracks users' stock portfolios
CREATE TABLE IF NOT EXISTS stock_holdings (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    symbol VARCHAR(10) NOT NULL,
    company_name VARCHAR(255) NOT NULL,
    quantity DECIMAL(18, 8) NOT NULL CHECK (quantity > 0),
    average_purchase_price DECIMAL(18, 2) NOT NULL CHECK (average_purchase_price > 0),
    total_invested DECIMAL(18, 2) NOT NULL CHECK (total_invested >= 0),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,

    -- Ensure unique holdings per symbol per account
    UNIQUE(account_id, symbol)
);

-- Create index for faster lookups
CREATE INDEX idx_stock_holdings_user_id ON stock_holdings(user_id);
CREATE INDEX idx_stock_holdings_account_id ON stock_holdings(account_id);
CREATE INDEX idx_stock_holdings_symbol ON stock_holdings(symbol);

-- Create stock_transactions table
-- This table tracks all stock buy/sell transactions
CREATE TABLE IF NOT EXISTS stock_transactions (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    holding_id BIGINT REFERENCES stock_holdings(id) ON DELETE SET NULL,
    transaction_type VARCHAR(10) NOT NULL CHECK (transaction_type IN ('BUY', 'SELL')),
    symbol VARCHAR(10) NOT NULL,
    company_name VARCHAR(255) NOT NULL,
    quantity DECIMAL(18, 8) NOT NULL CHECK (quantity > 0),
    price_per_share DECIMAL(18, 2) NOT NULL CHECK (price_per_share > 0),
    total_amount DECIMAL(18, 2) NOT NULL CHECK (total_amount > 0),
    fees DECIMAL(18, 2) DEFAULT 0 CHECK (fees >= 0),
    status VARCHAR(20) DEFAULT 'COMPLETED' CHECK (status IN ('PENDING', 'COMPLETED', 'FAILED', 'CANCELLED')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Create indexes for stock_transactions
CREATE INDEX idx_stock_transactions_user_id ON stock_transactions(user_id);
CREATE INDEX idx_stock_transactions_account_id ON stock_transactions(account_id);
CREATE INDEX idx_stock_transactions_holding_id ON stock_transactions(holding_id);
CREATE INDEX idx_stock_transactions_symbol ON stock_transactions(symbol);
CREATE INDEX idx_stock_transactions_type ON stock_transactions(transaction_type);
CREATE INDEX idx_stock_transactions_created_at ON stock_transactions(created_at DESC);

-- Add comments
COMMENT ON TABLE stock_holdings IS 'User stock portfolios and holdings';
COMMENT ON TABLE stock_transactions IS 'History of all stock buy/sell transactions';
COMMENT ON COLUMN stock_holdings.average_purchase_price IS 'Average cost basis per share';
COMMENT ON COLUMN stock_holdings.total_invested IS 'Total amount invested in this holding';
COMMENT ON COLUMN stock_transactions.fees IS 'Trading fees/commissions';
