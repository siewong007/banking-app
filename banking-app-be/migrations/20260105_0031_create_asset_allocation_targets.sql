-- Create asset_allocation_targets table for investment allocation planning
CREATE TABLE asset_allocation_targets (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_class VARCHAR(50) NOT NULL, -- 'stocks', 'bonds', 'crypto', 'cash', 'real_estate', etc.
    target_percentage NUMERIC(5, 2) NOT NULL CHECK (target_percentage >= 0 AND target_percentage <= 100),
    tolerance_percentage NUMERIC(5, 2) DEFAULT 5.00 NOT NULL,
    priority INTEGER DEFAULT 1 NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(user_id, asset_class)
);

-- Create indexes
CREATE INDEX idx_asset_allocation_user ON asset_allocation_targets(user_id);
