-- Create audit_logs table
CREATE TABLE audit_logs (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(50) NOT NULL,
    resource_type VARCHAR(50) NOT NULL,
    resource_id BIGINT,
    old_values JSONB,
    new_values JSONB,
    ip_address TEXT,
    user_agent TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create index on user_id
CREATE INDEX idx_audit_logs_user_id ON audit_logs(user_id);

-- Create composite index on resource_type and resource_id
CREATE INDEX idx_audit_logs_resource ON audit_logs(resource_type, resource_id);

-- Create index on created_at (descending for recent first)
CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at DESC);
