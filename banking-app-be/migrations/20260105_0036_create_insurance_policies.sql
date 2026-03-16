-- Create insurance_policies table for insurance tracking
CREATE TABLE insurance_policies (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    policy_type VARCHAR(30) NOT NULL CHECK (policy_type IN ('health', 'auto', 'home', 'life', 'renters', 'umbrella', 'disability', 'dental', 'vision', 'pet', 'travel', 'other')),
    provider_name VARCHAR(255) NOT NULL,
    policy_number VARCHAR(100),
    premium_amount NUMERIC(19, 4) NOT NULL,
    premium_frequency VARCHAR(20) NOT NULL CHECK (premium_frequency IN ('monthly', 'quarterly', 'semi_annual', 'annual')),
    coverage_amount NUMERIC(19, 4),
    deductible_amount NUMERIC(19, 4),
    start_date DATE NOT NULL,
    end_date DATE,
    next_payment_date DATE,
    auto_pay_enabled BOOLEAN DEFAULT FALSE NOT NULL,
    agent_name VARCHAR(255),
    agent_phone VARCHAR(20),
    agent_email VARCHAR(255),
    notes TEXT,
    is_active BOOLEAN DEFAULT TRUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_insurance_policies_user ON insurance_policies(user_id);
CREATE INDEX idx_insurance_policies_type ON insurance_policies(policy_type);
CREATE INDEX idx_insurance_policies_active ON insurance_policies(is_active);
CREATE INDEX idx_insurance_policies_next_payment ON insurance_policies(next_payment_date);
