-- Create WebAuthn challenges table
CREATE TABLE webauthn_challenges (
    id BIGSERIAL PRIMARY KEY,
    challenge_id TEXT UNIQUE NOT NULL,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    challenge_type TEXT NOT NULL,
    challenge_data TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMPTZ NOT NULL
);

-- Create index on user_id
CREATE INDEX idx_webauthn_challenges_user_id ON webauthn_challenges(user_id);

-- Create index on challenge_id
CREATE INDEX idx_webauthn_challenges_challenge_id ON webauthn_challenges(challenge_id);
