-- Create tax_deductions table for tracking tax deductions
CREATE TABLE tax_deductions (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tax_year INTEGER NOT NULL,
    tax_category_id BIGINT NOT NULL REFERENCES tax_categories(id) ON DELETE CASCADE,
    transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
    amount NUMERIC(19, 4) NOT NULL,
    description TEXT,
    receipt_document_id BIGINT, -- Will reference documents table
    is_verified BOOLEAN DEFAULT FALSE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_tax_deductions_user_year ON tax_deductions(user_id, tax_year);
CREATE INDEX idx_tax_deductions_category ON tax_deductions(tax_category_id);
CREATE INDEX idx_tax_deductions_transaction ON tax_deductions(transaction_id);
CREATE INDEX idx_tax_deductions_verified ON tax_deductions(is_verified);
