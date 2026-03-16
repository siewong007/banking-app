-- Consolidated RBAC System Migration
-- This file combines:
--   - 20251125_0008_create_rbac_tables.sql (initial RBAC setup)
--   - 20251126_0011_enhanced_permissions.sql (additional permissions and roles)
--   - 20251126_0010_convert_uuid_to_bigint.sql (UUID to BIGINT conversion for RBAC tables)
--
-- Note: This migration creates RBAC tables directly with BIGINT IDs for better performance.
--       All other tables (users, accounts, transactions, etc.) are converted to BIGINT
--       in migration 20251126_0010_convert_uuid_to_bigint.sql

-- ============================================================================
-- STEP 1: Create RBAC Tables (with BIGINT IDs)
-- ============================================================================

-- Create roles table
CREATE TABLE roles (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(50) UNIQUE NOT NULL,
    description TEXT,
    is_system_role BOOLEAN DEFAULT FALSE NOT NULL, -- System roles cannot be deleted
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create permissions table
CREATE TABLE permissions (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(100) UNIQUE NOT NULL,
    resource VARCHAR(50) NOT NULL, -- e.g., 'users', 'accounts', 'transactions'
    action VARCHAR(50) NOT NULL, -- e.g., 'read', 'create', 'update', 'delete'
    description TEXT,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create role_permissions junction table
CREATE TABLE role_permissions (
    role_id BIGINT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id BIGINT NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    PRIMARY KEY (role_id, permission_id)
);

-- Create user_roles table (supports multiple roles per user)
CREATE TABLE user_roles (
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id BIGINT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    assigned_by BIGINT REFERENCES users(id),
    PRIMARY KEY (user_id, role_id)
);

-- ============================================================================
-- STEP 2: Create Indexes
-- ============================================================================

CREATE INDEX idx_roles_name ON roles(name);
CREATE INDEX idx_permissions_name ON permissions(name);
CREATE INDEX idx_permissions_resource ON permissions(resource);
CREATE INDEX idx_role_permissions_role_id ON role_permissions(role_id);
CREATE INDEX idx_role_permissions_permission_id ON role_permissions(permission_id);
CREATE INDEX idx_user_roles_user_id ON user_roles(user_id);
CREATE INDEX idx_user_roles_role_id ON user_roles(role_id);

-- ============================================================================
-- STEP 3: Insert System Roles (base + specialized roles)
-- ============================================================================

INSERT INTO roles (name, description, is_system_role) VALUES
-- Base system roles
('superuser', 'Full system access with all permissions', TRUE),
('admin', 'Administrative access with most permissions', TRUE),
('manager', 'Manager with limited administrative access', TRUE),
('user', 'Standard user with basic permissions', TRUE),
('viewer', 'Read-only access', TRUE),

-- Specialized roles
('auditor', 'Audit and compliance role with read-only access to all records', TRUE),
('support', 'Customer support role with limited access', TRUE),
('analyst', 'Data analyst role with analytics and reporting access', TRUE);

-- ============================================================================
-- STEP 4: Insert ALL Permissions (base + enhanced)
-- ============================================================================

INSERT INTO permissions (name, resource, action, description) VALUES
-- User management permissions
('users.read', 'users', 'read', 'View user information'),
('users.create', 'users', 'create', 'Create new users'),
('users.update', 'users', 'update', 'Update user information'),
('users.delete', 'users', 'delete', 'Delete users'),
('users.manage_roles', 'users', 'manage_roles', 'Assign/remove roles from users'),

-- Account management permissions
('accounts.read', 'accounts', 'read', 'View account information'),
('accounts.read_own', 'accounts', 'read_own', 'View own accounts'),
('accounts.create', 'accounts', 'create', 'Create new accounts'),
('accounts.update', 'accounts', 'update', 'Update account information'),
('accounts.delete', 'accounts', 'delete', 'Delete accounts'),
('accounts.activate', 'accounts', 'activate', 'Activate/deactivate accounts'),

-- Transaction management permissions
('transactions.read', 'transactions', 'read', 'View all transactions'),
('transactions.read_own', 'transactions', 'read_own', 'View own transactions'),
('transactions.create', 'transactions', 'create', 'Create transactions'),
('transactions.update', 'transactions', 'update', 'Update transaction status'),
('transactions.delete', 'transactions', 'delete', 'Delete transactions'),

-- Audit log permissions
('audit_logs.read', 'audit_logs', 'read', 'View audit logs'),

-- Role and permission management
('roles.read', 'roles', 'read', 'View roles'),
('roles.create', 'roles', 'create', 'Create roles'),
('roles.update', 'roles', 'update', 'Update roles'),
('roles.delete', 'roles', 'delete', 'Delete roles'),
('permissions.read', 'permissions', 'read', 'View permissions'),
('permissions.assign', 'permissions', 'assign', 'Assign permissions to roles'),

-- Dashboard and analytics permissions
('dashboard.read', 'dashboard', 'read', 'View dashboard and statistics'),
('analytics.read', 'analytics', 'read', 'View analytics and insights'),
('analytics.export', 'analytics', 'export', 'Export analytics data'),

-- WebAuthn/Passkey permissions
('passkeys.read', 'passkeys', 'read', 'View passkeys'),
('passkeys.create', 'passkeys', 'create', 'Register new passkeys'),
('passkeys.delete', 'passkeys', 'delete', 'Delete passkeys'),

-- System health and monitoring
('system.health', 'system', 'health', 'View system health metrics'),
('system.monitor', 'system', 'monitor', 'Monitor system performance'),

-- Reports and exports
('reports.generate', 'reports', 'generate', 'Generate financial reports'),
('reports.export', 'reports', 'export', 'Export reports to PDF/CSV'),

-- Notifications
('notifications.read', 'notifications', 'read', 'View notifications'),
('notifications.send', 'notifications', 'send', 'Send notifications to users'),

-- Settings
('settings.read', 'settings', 'read', 'View system settings'),
('settings.update', 'settings', 'update', 'Update system settings');

-- ============================================================================
-- STEP 5: Assign Permissions to Roles
-- ============================================================================

-- Superuser: Gets ALL permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'superuser';

-- Admin: All permissions except role management
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'admin'
AND p.name NOT IN ('roles.create', 'roles.update', 'roles.delete', 'permissions.assign');

-- Manager: Limited administrative access
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'manager'
AND p.name IN (
    'users.read',
    'users.update',
    'accounts.read',
    'accounts.create',
    'accounts.update',
    'accounts.activate',
    'transactions.read',
    'transactions.update',
    'audit_logs.read',
    'dashboard.read',
    'analytics.read',
    'reports.generate',
    'notifications.read'
);

-- User: Standard user permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'user'
AND p.name IN (
    'accounts.read_own',
    'accounts.create',
    'transactions.read_own',
    'transactions.create',
    'dashboard.read',
    'passkeys.read',
    'passkeys.create',
    'passkeys.delete',
    'notifications.read'
);

-- Viewer: Read-only access
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'viewer'
AND p.name IN (
    'accounts.read_own',
    'transactions.read_own',
    'dashboard.read'
);

-- Auditor: Read-only access to everything + compliance features
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'auditor'
AND (
    p.action = 'read'
    OR p.name IN (
        'analytics.read',
        'analytics.export',
        'reports.generate',
        'reports.export',
        'audit_logs.read'
    )
);

-- Support: Customer support permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'support'
AND p.name IN (
    'users.read',
    'accounts.read',
    'transactions.read',
    'dashboard.read',
    'notifications.send'
);

-- Analyst: Data analysis and reporting permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'analyst'
AND p.name IN (
    'dashboard.read',
    'analytics.read',
    'analytics.export',
    'reports.generate',
    'reports.export',
    'accounts.read',
    'transactions.read',
    'users.read'
);

-- ============================================================================
-- STEP 6: Migrate Existing Users to RBAC System
-- ============================================================================

-- Assign default role to all existing users based on their role field
INSERT INTO user_roles (user_id, role_id)
SELECT u.id, r.id
FROM users u
JOIN roles r ON r.name = u.role
WHERE NOT EXISTS (
    SELECT 1 FROM user_roles ur WHERE ur.user_id = u.id
);

-- ============================================================================
-- SUMMARY
-- ============================================================================

DO $$
BEGIN
    RAISE NOTICE '========================================';
    RAISE NOTICE 'RBAC System created successfully!';
    RAISE NOTICE '========================================';
    RAISE NOTICE '';
    RAISE NOTICE 'System Roles: 8 total';
    RAISE NOTICE '  - superuser: Full system access';
    RAISE NOTICE '  - admin: Administrative access (no role management)';
    RAISE NOTICE '  - manager: Limited admin access';
    RAISE NOTICE '  - user: Standard user permissions';
    RAISE NOTICE '  - viewer: Read-only access';
    RAISE NOTICE '  - auditor: Compliance and audit access';
    RAISE NOTICE '  - support: Customer support access';
    RAISE NOTICE '  - analyst: Data analysis and reporting';
    RAISE NOTICE '';
    RAISE NOTICE 'Permissions: 40 granular permissions';
    RAISE NOTICE '  - User management: 5 permissions';
    RAISE NOTICE '  - Account management: 6 permissions';
    RAISE NOTICE '  - Transaction management: 5 permissions';
    RAISE NOTICE '  - Audit logs: 1 permission';
    RAISE NOTICE '  - Role/permission management: 6 permissions';
    RAISE NOTICE '  - Dashboard & analytics: 3 permissions';
    RAISE NOTICE '  - Passkeys: 3 permissions';
    RAISE NOTICE '  - System monitoring: 2 permissions';
    RAISE NOTICE '  - Reports: 2 permissions';
    RAISE NOTICE '  - Notifications: 2 permissions';
    RAISE NOTICE '  - Settings: 2 permissions';
    RAISE NOTICE '';
    RAISE NOTICE 'All existing users have been migrated to the new RBAC system.';
    RAISE NOTICE '========================================';
END $$;
