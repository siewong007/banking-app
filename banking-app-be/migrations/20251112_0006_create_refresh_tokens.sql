-- Create refresh tokens table for secure token rotation
CREATE TABLE refresh_tokens (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL,
    family_id TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    last_used_at TIMESTAMPTZ,
    is_revoked BOOLEAN DEFAULT FALSE NOT NULL
);

-- Create index on user_id
CREATE INDEX idx_refresh_tokens_user_id ON refresh_tokens(user_id);

-- Create index on token_hash
CREATE INDEX idx_refresh_tokens_token_hash ON refresh_tokens(token_hash);

-- Create index on family_id
CREATE INDEX idx_refresh_tokens_family_id ON refresh_tokens(family_id);
