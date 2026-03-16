-- Create transaction_categories table for linking transactions to categories
-- Supports split transactions (one transaction can have multiple categories)
CREATE TABLE transaction_categories (
    id BIGSERIAL PRIMARY KEY,
    transaction_id BIGINT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    category_id BIGINT NOT NULL REFERENCES expense_categories(id) ON DELETE CASCADE,
    amount NUMERIC(19, 4) NOT NULL, -- For split transactions, portion allocated to this category
    is_auto_categorized BOOLEAN DEFAULT FALSE NOT NULL,
    confidence_score NUMERIC(5, 4), -- ML confidence score (0.0000 to 1.0000)
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(transaction_id, category_id)
);

-- Create indexes
CREATE INDEX idx_transaction_categories_transaction ON transaction_categories(transaction_id);
CREATE INDEX idx_transaction_categories_category ON transaction_categories(category_id);
CREATE INDEX idx_transaction_categories_auto ON transaction_categories(is_auto_categorized);
