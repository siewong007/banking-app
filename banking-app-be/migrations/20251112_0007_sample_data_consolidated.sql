-- Consolidated Sample Data Migration
-- This file combines sample data from:
--   - 20251112_0007_sample_data.sql (original users and test data)
--   - 20251125_0009_update_sample_data_rbac.sql (RBAC test users)
-- Note: Audit logs are NOT included here as they're created by the enhanced_audit_logs migration

-- ============================================================================
-- USERS: Insert all test users (original + RBAC users)
-- ============================================================================
-- Password for all users: password123 (bcrypt hash with cost 12)
-- Hash: $2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa (Rust-compatible $2y$ format)

INSERT INTO users (id, email, password_hash, first_name, last_name, phone, is_active, is_verified, role, created_at, updated_at)
VALUES
    -- Original test users
    (1, 'admin@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Admin', 'User', '+1234567890', true, true, 'admin', NOW(), NOW()),
    (2, 'john.doe@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'John', 'Doe', '+1234567891', true, true, 'user', NOW(), NOW()),
    (3, 'jane.smith@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Jane', 'Smith', '+1234567892', true, true, 'user', NOW(), NOW()),
    (4, 'bob.wilson@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Bob', 'Wilson', '+1234567893', true, true, 'user', NOW(), NOW()),
    (5, 'alice.brown@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Alice', 'Brown', '+1234567894', true, true, 'user', NOW(), NOW()),

    -- RBAC test users
    (10, 'superuser@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Super', 'Admin', '+1234567899', true, true, 'superuser', NOW(), NOW()),
    (11, 'manager@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Manager', 'User', '+1234567898', true, true, 'manager', NOW(), NOW()),
    (12, 'viewer@banking.test', '$2y$12$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'View', 'Only', '+1234567897', true, true, 'viewer', NOW(), NOW())
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    first_name = EXCLUDED.first_name,
    last_name = EXCLUDED.last_name,
    role = EXCLUDED.role;

-- ============================================================================
-- USER ROLES: Assign roles to users
-- ============================================================================
INSERT INTO user_roles (user_id, role_id)
SELECT u.id, r.id
FROM users u
JOIN roles r ON r.name = u.role
WHERE u.email IN (
    'admin@banking.test',
    'john.doe@banking.test',
    'jane.smith@banking.test',
    'bob.wilson@banking.test',
    'alice.brown@banking.test',
    'superuser@banking.test',
    'manager@banking.test',
    'viewer@banking.test'
)
AND NOT EXISTS (
    SELECT 1 FROM user_roles ur WHERE ur.user_id = u.id AND ur.role_id = r.id
);

-- ============================================================================
-- ACCOUNTS: Insert sample accounts for all users
-- ============================================================================
INSERT INTO accounts (id, user_id, account_number, account_type, currency, balance, is_active, created_at, updated_at)
VALUES
    -- John Doe's accounts
    (1, 2, 'ACC0010001', 'checking', 'USD', 5000.00, true, NOW(), NOW()),
    (2, 2, 'ACC0010002', 'savings', 'USD', 15000.00, true, NOW(), NOW()),

    -- Jane Smith's accounts
    (3, 3, 'ACC0020001', 'checking', 'USD', 3200.50, true, NOW(), NOW()),
    (4, 3, 'ACC0020002', 'savings', 'USD', 8750.25, true, NOW(), NOW()),

    -- Bob Wilson's account
    (5, 4, 'ACC0030001', 'checking', 'EUR', 2500.00, true, NOW(), NOW()),

    -- Alice Brown's accounts
    (6, 5, 'ACC0040001', 'checking', 'GBP', 1800.75, true, NOW(), NOW()),
    (7, 5, 'ACC0040002', 'savings', 'GBP', 5200.00, true, NOW(), NOW()),

    -- Superuser's account
    (10, 10, 'ACC0100001', 'checking', 'USD', 100000.00, true, NOW(), NOW()),

    -- Manager's account
    (11, 11, 'ACC0110001', 'checking', 'USD', 50000.00, true, NOW(), NOW()),

    -- Viewer's account
    (12, 12, 'ACC0120001', 'checking', 'USD', 1000.00, true, NOW(), NOW())
ON CONFLICT (id) DO NOTHING;

-- ============================================================================
-- TRANSACTIONS: Insert sample transactions
-- ============================================================================
INSERT INTO transactions (id, from_account_id, to_account_id, amount, currency, transaction_type, description, status, reference_number, created_at, updated_at)
VALUES
    (1, 1, 3, 500.00, 'USD', 'transfer', 'Sample transfer to Jane', 'completed', 'TXN001', NOW(), NOW()),
    (2, NULL, 1, 1000.00, 'USD', 'deposit', 'Initial deposit', 'completed', 'TXN002', NOW() - INTERVAL '30 days', NOW() - INTERVAL '30 days'),
    (3, 3, 1, 200.00, 'USD', 'transfer', 'Payment for services', 'completed', 'TXN003', NOW() - INTERVAL '15 days', NOW() - INTERVAL '15 days'),
    (4, 5, NULL, 50.00, 'EUR', 'withdrawal', 'ATM withdrawal', 'completed', 'TXN004', NOW() - INTERVAL '7 days', NOW() - INTERVAL '7 days'),
    (5, NULL, 7, 100.00, 'GBP', 'deposit', 'Salary deposit', 'completed', 'TXN005', NOW() - INTERVAL '1 day', NOW() - INTERVAL '1 day')
ON CONFLICT (id) DO NOTHING;

-- ============================================================================
-- PASSKEYS: WebAuthn passkeys (empty - must be registered through the app)
-- ============================================================================
-- Note: Passkeys CANNOT be pre-populated with mock data because:
--   1. The public_key field must contain valid WebAuthn Passkey objects
--   2. Mock JSON data will fail parsing in the webauthn-rs library
--   3. Real passkeys are created through the WebAuthn registration process
--
-- To test passkeys:
--   1. Log in with password (e.g., john.doe@banking.test / password123)
--   2. Navigate to Account Settings
--   3. Click "Add Passkey" and follow the WebAuthn flow
--   4. Use Touch ID, Face ID, or security key to create a real passkey

-- ============================================================================
-- REFRESH TOKENS: Insert sample refresh tokens
-- ============================================================================
INSERT INTO refresh_tokens (id, user_id, token_hash, family_id, expires_at, created_at, last_used_at, is_revoked)
VALUES
    (1, 2, 'mock_token_hash_1', 'bb0e8400-e29b-41d4-a716-446655440000', NOW() + INTERVAL '30 days', NOW(), NOW(), false),
    (2, 3, 'mock_token_hash_2', 'bb0e8400-e29b-41d4-a716-446655440001', NOW() + INTERVAL '30 days', NOW(), NOW(), false)
ON CONFLICT (id) DO NOTHING;

-- ============================================================================
-- SUMMARY: Display test credentials and system info
-- ============================================================================
DO $$
BEGIN
    RAISE NOTICE '========================================';
    RAISE NOTICE 'Sample data loaded successfully!';
    RAISE NOTICE '========================================';
    RAISE NOTICE '';
    RAISE NOTICE 'Users created: 8 total';
    RAISE NOTICE '  - 1 superuser, 1 admin, 1 manager, 4 regular users, 1 viewer';
    RAISE NOTICE 'Accounts created: 10';
    RAISE NOTICE 'Transactions created: 5';
    RAISE NOTICE 'Passkeys: 0 (register via WebAuthn flow in the app)';
    RAISE NOTICE 'Refresh tokens created: 2';
    RAISE NOTICE '';
    RAISE NOTICE 'Test Credentials (all use password: password123):';
    RAISE NOTICE '========================================';
    RAISE NOTICE '';
    RAISE NOTICE 'Superuser: superuser@banking.test';
    RAISE NOTICE '  - Full system access, all permissions';
    RAISE NOTICE '  - Can manage roles and permissions';
    RAISE NOTICE '';
    RAISE NOTICE 'Admin: admin@banking.test';
    RAISE NOTICE '  - Administrative access';
    RAISE NOTICE '  - Can manage users, accounts, transactions';
    RAISE NOTICE '  - Cannot manage roles/permissions';
    RAISE NOTICE '';
    RAISE NOTICE 'Manager: manager@banking.test';
    RAISE NOTICE '  - Limited administrative access';
    RAISE NOTICE '  - Can view/update users and accounts';
    RAISE NOTICE '';
    RAISE NOTICE 'Standard Users:';
    RAISE NOTICE '  - john.doe@banking.test';
    RAISE NOTICE '  - jane.smith@banking.test';
    RAISE NOTICE '  - bob.wilson@banking.test';
    RAISE NOTICE '  - alice.brown@banking.test';
    RAISE NOTICE '  - Can manage own accounts and transactions';
    RAISE NOTICE '';
    RAISE NOTICE 'Viewer: viewer@banking.test';
    RAISE NOTICE '  - Read-only access';
    RAISE NOTICE '  - Can only view own data';
    RAISE NOTICE '';
    RAISE NOTICE 'Password for all accounts: password123';
    RAISE NOTICE '========================================';
END $$;
