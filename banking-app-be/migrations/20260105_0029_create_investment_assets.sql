-- Create investment_assets table for enhanced investment tracking
CREATE TABLE investment_assets (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id BIGINT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    asset_type VARCHAR(30) NOT NULL CHECK (asset_type IN ('stock', 'etf', 'mutual_fund', 'bond', 'crypto', 'reit', 'commodity', 'other')),
    symbol VARCHAR(20) NOT NULL,
    name VARCHAR(255) NOT NULL,
    quantity NUMERIC(18, 8) NOT NULL,
    average_cost_basis NUMERIC(18, 4) NOT NULL,
    total_invested NUMERIC(18, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    sector VARCHAR(100),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(account_id, symbol)
);

-- Create indexes
CREATE INDEX idx_investment_assets_user ON investment_assets(user_id);
CREATE INDEX idx_investment_assets_account ON investment_assets(account_id);
CREATE INDEX idx_investment_assets_type ON investment_assets(asset_type);
CREATE INDEX idx_investment_assets_symbol ON investment_assets(symbol);
CREATE INDEX idx_investment_assets_sector ON investment_assets(sector);
