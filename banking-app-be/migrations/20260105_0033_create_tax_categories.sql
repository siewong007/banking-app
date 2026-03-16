-- Create tax_categories table for tax categorization
CREATE TABLE tax_categories (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    tax_form VARCHAR(50), -- e.g., 'Schedule A', 'Schedule C', '1099', 'W-2'
    line_number VARCHAR(20),
    is_deductible BOOLEAN DEFAULT FALSE NOT NULL,
    is_income BOOLEAN DEFAULT FALSE NOT NULL,
    description TEXT,
    is_system BOOLEAN DEFAULT FALSE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_tax_categories_user ON tax_categories(user_id);
CREATE INDEX idx_tax_categories_system ON tax_categories(is_system);
CREATE INDEX idx_tax_categories_deductible ON tax_categories(is_deductible);

-- Insert default system tax categories
INSERT INTO tax_categories (user_id, name, tax_form, is_deductible, is_income, description, is_system) VALUES
-- Income categories
(NULL, 'W-2 Wages', 'W-2', FALSE, TRUE, 'Wages from employment', TRUE),
(NULL, '1099-MISC Income', '1099-MISC', FALSE, TRUE, 'Miscellaneous income', TRUE),
(NULL, '1099-NEC Income', '1099-NEC', FALSE, TRUE, 'Non-employee compensation', TRUE),
(NULL, 'Interest Income', '1099-INT', FALSE, TRUE, 'Interest from bank accounts', TRUE),
(NULL, 'Dividend Income', '1099-DIV', FALSE, TRUE, 'Dividends from investments', TRUE),
(NULL, 'Capital Gains', '1099-B', FALSE, TRUE, 'Gains from selling assets', TRUE),
-- Deduction categories
(NULL, 'Medical Expenses', 'Schedule A', TRUE, FALSE, 'Qualified medical expenses', TRUE),
(NULL, 'State & Local Taxes', 'Schedule A', TRUE, FALSE, 'SALT deduction', TRUE),
(NULL, 'Mortgage Interest', 'Schedule A', TRUE, FALSE, 'Home mortgage interest', TRUE),
(NULL, 'Charitable Donations', 'Schedule A', TRUE, FALSE, 'Charitable contributions', TRUE),
(NULL, 'Business Expenses', 'Schedule C', TRUE, FALSE, 'Self-employment expenses', TRUE),
(NULL, 'Home Office', 'Schedule C', TRUE, FALSE, 'Home office deduction', TRUE),
(NULL, 'Vehicle Expenses', 'Schedule C', TRUE, FALSE, 'Business use of vehicle', TRUE),
(NULL, 'Education Expenses', '1098-T', TRUE, FALSE, 'Tuition and fees', TRUE),
(NULL, 'Student Loan Interest', '1098-E', TRUE, FALSE, 'Student loan interest deduction', TRUE),
(NULL, 'IRA Contribution', 'Form 5498', TRUE, FALSE, 'Traditional IRA contributions', TRUE),
(NULL, 'HSA Contribution', 'Form 5498-SA', TRUE, FALSE, 'Health Savings Account', TRUE);
