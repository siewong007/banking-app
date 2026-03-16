-- Create insurance_claims table for tracking insurance claims
CREATE TABLE insurance_claims (
    id BIGSERIAL PRIMARY KEY,
    policy_id BIGINT NOT NULL REFERENCES insurance_policies(id) ON DELETE CASCADE,
    claim_number VARCHAR(100),
    claim_date DATE NOT NULL,
    incident_date DATE,
    description TEXT,
    amount_claimed NUMERIC(19, 4) NOT NULL,
    amount_approved NUMERIC(19, 4),
    amount_paid NUMERIC(19, 4),
    status VARCHAR(20) DEFAULT 'submitted' NOT NULL CHECK (status IN ('submitted', 'under_review', 'approved', 'denied', 'paid', 'closed', 'appealed')),
    adjuster_name VARCHAR(255),
    adjuster_phone VARCHAR(20),
    adjuster_email VARCHAR(255),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_insurance_claims_policy ON insurance_claims(policy_id);
CREATE INDEX idx_insurance_claims_status ON insurance_claims(status);
CREATE INDEX idx_insurance_claims_date ON insurance_claims(claim_date);
