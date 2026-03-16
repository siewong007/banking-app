-- Create documents table for document management
CREATE TABLE documents (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    document_type VARCHAR(50) NOT NULL CHECK (document_type IN ('receipt', 'statement', 'tax_form', 'contract', 'insurance', 'invoice', 'pay_stub', 'other')),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    file_path VARCHAR(500) NOT NULL, -- S3 key or file path
    file_size BIGINT NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    checksum VARCHAR(64), -- SHA-256 hash for integrity verification
    transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
    tax_year INTEGER,
    tags TEXT[], -- Array of tags for organization
    is_archived BOOLEAN DEFAULT FALSE NOT NULL,
    s3_bucket VARCHAR(255),
    s3_region VARCHAR(50),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_documents_user ON documents(user_id);
CREATE INDEX idx_documents_type ON documents(document_type);
CREATE INDEX idx_documents_transaction ON documents(transaction_id);
CREATE INDEX idx_documents_tax_year ON documents(tax_year);
CREATE INDEX idx_documents_tags ON documents USING GIN(tags);
CREATE INDEX idx_documents_archived ON documents(is_archived);
