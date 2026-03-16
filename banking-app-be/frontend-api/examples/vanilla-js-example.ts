// Vanilla JavaScript/TypeScript Example
// How to use the Banking API client without React

import { apiClient, wsClient } from '../index';

// ============================================================================
// Authentication Example
// ============================================================================

async function loginExample() {
  try {
    const user = await apiClient.auth.login({
      email: 'admin@banking.test',
      password: 'password123'
    });

    console.log('Logged in as:', user.email);
    console.log('User ID:', user.id);
    console.log('Authenticated:', apiClient.auth.isAuthenticated());
  } catch (error) {
    console.error('Login failed:', error);
  }
}

async function registerExample() {
  try {
    const user = await apiClient.auth.register({
      email: 'newuser@example.com',
      password: 'securepassword',
      first_name: 'John',
      last_name: 'Doe',
      phone: '+1234567890'
    });

    console.log('Registered user:', user);
  } catch (error) {
    console.error('Registration failed:', error);
  }
}

async function logoutExample() {
  try {
    await apiClient.auth.logout();
    console.log('Logged out successfully');
  } catch (error) {
    console.error('Logout failed:', error);
  }
}

// ============================================================================
// User Management Example
// ============================================================================

async function getUsersExample() {
  try {
    const response = await apiClient.users.list({
      page: 1,
      page_size: 10,
      search: 'john'
    });

    console.log('Total users:', response.total);
    console.log('Total pages:', response.total_pages);
    console.log('Users:', response.data);
  } catch (error) {
    console.error('Failed to fetch users:', error);
  }
}

async function getUserDetailsExample() {
  try {
    const user = await apiClient.users.get('user-id-123');

    console.log('User:', user);
    console.log('Roles:', user.roles);
    user.roles.forEach(role => {
      console.log(`Role: ${role.name}`);
      console.log('Permissions:', role.permissions.map(p => p.name));
    });
  } catch (error) {
    console.error('Failed to fetch user:', error);
  }
}

async function updateUserExample() {
  try {
    const updatedUser = await apiClient.users.update('user-id-123', {
      first_name: 'Jane',
      last_name: 'Smith',
      is_active: true
    });

    console.log('Updated user:', updatedUser);
  } catch (error) {
    console.error('Failed to update user:', error);
  }
}

// ============================================================================
// Roles & Permissions Example
// ============================================================================

async function getRolesExample() {
  try {
    const roles = await apiClient.roles.list();

    roles.forEach(role => {
      console.log(`\nRole: ${role.name}`);
      console.log(`Description: ${role.description}`);
      console.log(`System Role: ${role.is_system_role}`);
      console.log('Permissions:', role.permissions.map(p => p.name).join(', '));
    });
  } catch (error) {
    console.error('Failed to fetch roles:', error);
  }
}

async function assignRoleExample() {
  try {
    await apiClient.roles.assign({
      user_id: 'user-id-123',
      role_id: 'admin-role-id'
    });

    console.log('Role assigned successfully');
  } catch (error) {
    console.error('Failed to assign role:', error);
  }
}

async function getPermissionsExample() {
  try {
    const permissions = await apiClient.permissions.list();

    // Permissions are grouped by resource
    Object.entries(permissions).forEach(([resource, perms]) => {
      console.log(`\n${resource.toUpperCase()}:`);
      perms.forEach(p => {
        console.log(`  - ${p.name}: ${p.description}`);
      });
    });
  } catch (error) {
    console.error('Failed to fetch permissions:', error);
  }
}

// ============================================================================
// Statistics Example
// ============================================================================

async function getStatisticsExample() {
  try {
    const stats = await apiClient.stats.get();

    console.log('System Statistics:');
    console.log('Total Users:', stats.totalUsers);
    console.log('Active Users:', stats.activeUsers);
    console.log('Verified Users:', stats.verifiedUsers);
    console.log('Total Accounts:', stats.totalAccounts);
    console.log('Total Transactions:', stats.totalTransactions);
    console.log('Total Balance: $', stats.totalBalance);
  } catch (error) {
    console.error('Failed to fetch statistics:', error);
  }
}

async function getSystemHealthExample() {
  try {
    const health = await apiClient.stats.health();

    console.log('System Health:');
    console.log('Database:', health.database);
    console.log('Version:', health.version);
    console.log('Total Connections:', health.totalConnections);
    console.log('Active Connections:', health.activeConnections);
  } catch (error) {
    console.error('Failed to fetch health:', error);
  }
}

// ============================================================================
// Audit Logs Example
// ============================================================================

async function getAuditLogsExample() {
  try {
    const logs = await apiClient.auditLogs.list({
      page: 1,
      page_size: 50,
      search: 'update'
    });

    console.log(`Total audit logs: ${logs.total}`);

    logs.data.forEach(log => {
      console.log('\n---');
      console.log('Action:', log.action);
      console.log('Resource:', log.resource_type);
      console.log('User ID:', log.user_id);
      console.log('Timestamp:', log.created_at);

      if (log.old_values) {
        console.log('Old Values:', log.old_values);
      }
      if (log.new_values) {
        console.log('New Values:', log.new_values);
      }
    });
  } catch (error) {
    console.error('Failed to fetch audit logs:', error);
  }
}

// ============================================================================
// Accounts & Transactions Example
// ============================================================================

async function getAccountsExample() {
  try {
    const accounts = await apiClient.accounts.list();

    accounts.forEach(account => {
      console.log(`\nAccount: ${account.account_number}`);
      console.log('Type:', account.account_type);
      console.log('Balance:', account.balance, account.currency);
      console.log('Active:', account.is_active);
    });
  } catch (error) {
    console.error('Failed to fetch accounts:', error);
  }
}

async function createAccountExample() {
  try {
    const account = await apiClient.accounts.create({
      account_type: 'checking',
      currency: 'USD',
      initial_balance: '1000.00'
    });

    console.log('Created account:', account);
  } catch (error) {
    console.error('Failed to create account:', error);
  }
}

async function getTransactionsExample() {
  try {
    const transactions = await apiClient.transactions.list();

    transactions.forEach(tx => {
      console.log(`\nTransaction: ${tx.reference_number}`);
      console.log('Type:', tx.transaction_type);
      console.log('Amount:', tx.amount, tx.currency);
      console.log('Status:', tx.status);
      console.log('Date:', tx.created_at);
    });
  } catch (error) {
    console.error('Failed to fetch transactions:', error);
  }
}

// ============================================================================
// WebSocket Example
// ============================================================================

function webSocketExample() {
  // Connect to WebSocket
  wsClient.connect();

  // Subscribe to topics
  wsClient.subscribe(['stats', 'transactions', 'notifications']);

  // Set up event handlers
  wsClient.on({
    onConnectionChange: (connected) => {
      console.log('WebSocket:', connected ? 'Connected' : 'Disconnected');
    },

    onNotification: (msg) => {
      console.log('📢 Notification:', msg.message);
      console.log('Level:', msg.level);
    },

    onTransactionUpdate: (msg) => {
      console.log('💰 Transaction Update:');
      console.log('Description:', msg.description);
      console.log('Amount:', msg.amount);
    },

    onAccountUpdate: (msg) => {
      console.log('🏦 Account Update:');
      console.log('Account Type:', msg.account_type);
    },

    onStatsUpdate: (msg) => {
      console.log('📊 Stats Update:');
      console.log('Data:', msg.data);
    },

    onStockUpdate: (msg) => {
      console.log('📈 Stock Update:');
      console.log(`${msg.symbol}: $${msg.price} (${msg.change_percent}%)`);
    },

    onError: (error) => {
      console.error('WebSocket Error:', error);
    }
  });

  // Send ping every 30 seconds to keep connection alive
  setInterval(() => {
    if (wsClient.isConnected()) {
      wsClient.ping();
    }
  }, 30000);

  // Disconnect after 5 minutes (example)
  setTimeout(() => {
    wsClient.disconnect();
    console.log('WebSocket disconnected');
  }, 5 * 60 * 1000);
}

// ============================================================================
// Complete Dashboard Example
// ============================================================================

async function dashboardExample() {
  try {
    // 1. Login
    await loginExample();

    // 2. Get statistics
    const stats = await apiClient.stats.get();
    console.log('Dashboard Stats:', stats);

    // 3. Get recent users
    const users = await apiClient.users.list({ page: 1, page_size: 5 });
    console.log('Recent Users:', users.data);

    // 4. Get audit logs
    const logs = await apiClient.auditLogs.list({ page: 1, page_size: 10 });
    console.log('Recent Activity:', logs.data);

    // 5. Connect to real-time updates
    webSocketExample();

    // 6. Auto-refresh stats every 30 seconds
    setInterval(async () => {
      const newStats = await apiClient.stats.get();
      console.log('Updated Stats:', newStats);
    }, 30000);

  } catch (error) {
    console.error('Dashboard error:', error);
  }
}

// ============================================================================
// Run Examples
// ============================================================================

// Uncomment to run specific examples:

// loginExample();
// getUsersExample();
// getStatisticsExample();
// webSocketExample();
// dashboardExample();
