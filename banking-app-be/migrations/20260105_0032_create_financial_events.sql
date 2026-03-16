-- Create financial_events table for financial calendar
CREATE TABLE financial_events (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    event_type VARCHAR(30) NOT NULL CHECK (event_type IN ('bill_due', 'income', 'goal_milestone', 'subscription', 'tax_deadline', 'investment', 'debt_payment', 'custom')),
    title VARCHAR(255) NOT NULL,
    description TEXT,
    event_date DATE NOT NULL,
    event_time TIME,
    amount NUMERIC(19, 4),
    currency VARCHAR(3),
    related_id BIGINT, -- ID of related entity (bill_id, goal_id, etc.)
    related_type VARCHAR(30), -- Type of related entity
    is_recurring BOOLEAN DEFAULT FALSE NOT NULL,
    recurrence_rule VARCHAR(100), -- iCal RRULE format
    reminder_enabled BOOLEAN DEFAULT TRUE NOT NULL,
    reminder_minutes_before INTEGER DEFAULT 1440 NOT NULL, -- 24 hours default
    color VARCHAR(7),
    is_completed BOOLEAN DEFAULT FALSE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create indexes
CREATE INDEX idx_financial_events_user ON financial_events(user_id);
CREATE INDEX idx_financial_events_date ON financial_events(event_date);
CREATE INDEX idx_financial_events_type ON financial_events(event_type);
CREATE INDEX idx_financial_events_related ON financial_events(related_type, related_id);
