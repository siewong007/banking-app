-- Create financial_health_scores table for overall financial wellness tracking
CREATE TABLE financial_health_scores (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    score INTEGER NOT NULL CHECK (score >= 0 AND score <= 100),
    score_date DATE NOT NULL,
    components JSONB NOT NULL, -- Breakdown of score components
    -- Example: {"savings_rate": 85, "debt_ratio": 70, "emergency_fund": 90, "spending": 75, "investment": 60}
    strengths TEXT[],
    weaknesses TEXT[],
    recommendations JSONB,
    -- Example: [{"category": "savings", "action": "Increase monthly savings by 5%", "impact": "high"}]
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(user_id, score_date)
);

-- Create indexes
CREATE INDEX idx_financial_health_user ON financial_health_scores(user_id);
CREATE INDEX idx_financial_health_date ON financial_health_scores(score_date DESC);
CREATE INDEX idx_financial_health_score ON financial_health_scores(score);
