-- Create expense_categories table for transaction categorization
CREATE TABLE expense_categories (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    parent_category_id BIGINT REFERENCES expense_categories(id) ON DELETE SET NULL,
    icon VARCHAR(50),
    color VARCHAR(7), -- Hex color code
    is_system BOOLEAN DEFAULT FALSE NOT NULL, -- System categories cannot be deleted
    is_income BOOLEAN DEFAULT FALSE NOT NULL, -- Income vs expense category
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE(user_id, name)
);

-- Create indexes
CREATE INDEX idx_expense_categories_user_id ON expense_categories(user_id);
CREATE INDEX idx_expense_categories_parent ON expense_categories(parent_category_id);
CREATE INDEX idx_expense_categories_is_system ON expense_categories(is_system);

-- Insert default system categories (user_id = NULL means global)
INSERT INTO expense_categories (user_id, name, icon, color, is_system, is_income) VALUES
-- Income categories
(NULL, 'Salary', 'briefcase', '#4CAF50', TRUE, TRUE),
(NULL, 'Freelance', 'laptop', '#8BC34A', TRUE, TRUE),
(NULL, 'Investment Income', 'trending-up', '#00BCD4', TRUE, TRUE),
(NULL, 'Rental Income', 'home', '#009688', TRUE, TRUE),
(NULL, 'Other Income', 'plus-circle', '#607D8B', TRUE, TRUE),
-- Expense categories
(NULL, 'Housing', 'home', '#E91E63', TRUE, FALSE),
(NULL, 'Transportation', 'car', '#9C27B0', TRUE, FALSE),
(NULL, 'Food & Dining', 'utensils', '#FF5722', TRUE, FALSE),
(NULL, 'Utilities', 'zap', '#FF9800', TRUE, FALSE),
(NULL, 'Healthcare', 'heart', '#F44336', TRUE, FALSE),
(NULL, 'Insurance', 'shield', '#3F51B5', TRUE, FALSE),
(NULL, 'Entertainment', 'film', '#673AB7', TRUE, FALSE),
(NULL, 'Shopping', 'shopping-bag', '#2196F3', TRUE, FALSE),
(NULL, 'Personal Care', 'user', '#00BCD4', TRUE, FALSE),
(NULL, 'Education', 'book', '#4CAF50', TRUE, FALSE),
(NULL, 'Travel', 'plane', '#FF5722', TRUE, FALSE),
(NULL, 'Subscriptions', 'credit-card', '#795548', TRUE, FALSE),
(NULL, 'Gifts & Donations', 'gift', '#E91E63', TRUE, FALSE),
(NULL, 'Taxes', 'file-text', '#607D8B', TRUE, FALSE),
(NULL, 'Fees & Charges', 'alert-circle', '#9E9E9E', TRUE, FALSE),
(NULL, 'Other Expenses', 'more-horizontal', '#757575', TRUE, FALSE);
