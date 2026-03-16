-- Create user_assets table for non-investment assets (property, vehicles, etc.)
CREATE TABLE user_assets (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_type VARCHAR(30) NOT NULL CHECK (asset_type IN ('property', 'vehicle', 'valuables', 'cash', 'collectibles', 'other')),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    estimated_value NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    purchase_date DATE,
    purchase_price NUMERIC(19, 4),
    depreciation_rate NUMERIC(5, 2), -- Annual depreciation percentage
    last_valuation_date DATE,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_user_assets_user ON user_assets(user_id);
CREATE INDEX idx_user_assets_type ON user_assets(asset_type);
CREATE INDEX idx_user_assets_active ON user_assets(is_active);
