-- Create merchant_mappings table for automatic transaction categorization
CREATE TABLE merchant_mappings (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
    merchant_name VARCHAR(255) NOT NULL,
    merchant_pattern VARCHAR(255), -- Regex pattern for matching transaction descriptions
    category_id BIGINT NOT NULL REFERENCES expense_categories(id) ON DELETE CASCADE,
    is_global BOOLEAN DEFAULT FALSE NOT NULL, -- Global mappings apply to all users
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(user_id, merchant_name)
);

-- Create indexes
CREATE INDEX idx_merchant_mappings_user ON merchant_mappings(user_id);
CREATE INDEX idx_merchant_mappings_merchant ON merchant_mappings(merchant_name);
CREATE INDEX idx_merchant_mappings_category ON merchant_mappings(category_id);
CREATE INDEX idx_merchant_mappings_global ON merchant_mappings(is_global) WHERE is_global = TRUE;

-- Insert some default global merchant mappings
INSERT INTO merchant_mappings (user_id, merchant_name, merchant_pattern, category_id, is_global) VALUES
-- Food & Dining
(NULL, 'McDonald''s', '(?i)mcdonald', (SELECT id FROM expense_categories WHERE name = 'Food & Dining' AND is_system = TRUE), TRUE),
(NULL, 'Starbucks', '(?i)starbucks', (SELECT id FROM expense_categories WHERE name = 'Food & Dining' AND is_system = TRUE), TRUE),
(NULL, 'Uber Eats', '(?i)uber.*eats', (SELECT id FROM expense_categories WHERE name = 'Food & Dining' AND is_system = TRUE), TRUE),
(NULL, 'DoorDash', '(?i)doordash', (SELECT id FROM expense_categories WHERE name = 'Food & Dining' AND is_system = TRUE), TRUE),
-- Transportation
(NULL, 'Uber', '(?i)^uber(?!.*eats)', (SELECT id FROM expense_categories WHERE name = 'Transportation' AND is_system = TRUE), TRUE),
(NULL, 'Lyft', '(?i)lyft', (SELECT id FROM expense_categories WHERE name = 'Transportation' AND is_system = TRUE), TRUE),
(NULL, 'Shell', '(?i)shell', (SELECT id FROM expense_categories WHERE name = 'Transportation' AND is_system = TRUE), TRUE),
(NULL, 'Chevron', '(?i)chevron', (SELECT id FROM expense_categories WHERE name = 'Transportation' AND is_system = TRUE), TRUE),
-- Shopping
(NULL, 'Amazon', '(?i)amazon(?!.*prime)', (SELECT id FROM expense_categories WHERE name = 'Shopping' AND is_system = TRUE), TRUE),
(NULL, 'Walmart', '(?i)walmart', (SELECT id FROM expense_categories WHERE name = 'Shopping' AND is_system = TRUE), TRUE),
(NULL, 'Target', '(?i)target', (SELECT id FROM expense_categories WHERE name = 'Shopping' AND is_system = TRUE), TRUE),
-- Subscriptions
(NULL, 'Netflix', '(?i)netflix', (SELECT id FROM expense_categories WHERE name = 'Subscriptions' AND is_system = TRUE), TRUE),
(NULL, 'Spotify', '(?i)spotify', (SELECT id FROM expense_categories WHERE name = 'Subscriptions' AND is_system = TRUE), TRUE),
(NULL, 'Amazon Prime', '(?i)amazon.*prime', (SELECT id FROM expense_categories WHERE name = 'Subscriptions' AND is_system = TRUE), TRUE),
(NULL, 'Apple', '(?i)apple\\.com|itunes', (SELECT id FROM expense_categories WHERE name = 'Subscriptions' AND is_system = TRUE), TRUE),
-- Utilities
(NULL, 'Electric Company', '(?i)electric|power|energy', (SELECT id FROM expense_categories WHERE name = 'Utilities' AND is_system = TRUE), TRUE),
(NULL, 'Water', '(?i)water.*utility|water.*dept', (SELECT id FROM expense_categories WHERE name = 'Utilities' AND is_system = TRUE), TRUE),
(NULL, 'Internet', '(?i)comcast|xfinity|att|verizon.*fios|spectrum', (SELECT id FROM expense_categories WHERE name = 'Utilities' AND is_system = TRUE), TRUE);
