-- Create net_worth_snapshots table for historical net worth tracking
CREATE TABLE net_worth_snapshots (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    snapshot_date DATE NOT NULL,
    total_assets NUMERIC(19, 4) NOT NULL,
    total_liabilities NUMERIC(19, 4) NOT NULL,
    net_worth NUMERIC(19, 4) NOT NULL,
    currency VARCHAR(3) DEFAULT 'USD' NOT NULL,
    breakdown JSONB, -- Detailed breakdown by category
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(user_id, snapshot_date)
);

-- Create indexes
CREATE INDEX idx_net_worth_snapshots_user ON net_worth_snapshots(user_id);
CREATE INDEX idx_net_worth_snapshots_date ON net_worth_snapshots(snapshot_date DESC);
