-- Create credit_scores table for credit score tracking
CREATE TABLE credit_scores (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    score INTEGER NOT NULL CHECK (score >= 300 AND score <= 850),
    score_provider VARCHAR(50) NOT NULL, -- 'Experian', 'TransUnion', 'Equifax', 'FICO', 'VantageScore'
    score_type VARCHAR(50) DEFAULT 'FICO' NOT NULL, -- 'FICO', 'VantageScore 3.0', etc.
    score_date DATE NOT NULL,
    factors JSONB, -- Factors affecting score
    previous_score INTEGER,
    change_from_previous INTEGER,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_credit_scores_user ON credit_scores(user_id);
CREATE INDEX idx_credit_scores_date ON credit_scores(score_date DESC);
CREATE INDEX idx_credit_scores_provider ON credit_scores(score_provider);
