-- Create passkeys table for WebAuthn authentication
CREATE TABLE passkeys (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    credential_id TEXT UNIQUE NOT NULL,
    public_key TEXT NOT NULL,
    counter BIGINT NOT NULL,
    credential_type TEXT NOT NULL,
    user_handle TEXT,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_used_at TIMESTAMPTZ
);

-- Create index on user_id
CREATE INDEX idx_passkeys_user_id ON passkeys(user_id);

-- Create index on credential_id
CREATE INDEX idx_passkeys_credential_id ON passkeys(credential_id);
