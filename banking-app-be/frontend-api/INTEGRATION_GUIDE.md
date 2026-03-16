# Frontend-Backend Integration Guide

Complete guide for integrating the Banking System frontend with the backend API.

## 🎯 Overview

This integration connects your frontend application to the Banking System backend, providing:

- **User Management** - Complete CRUD operations with roles & permissions
- **Authentication** - JWT-based login/logout with automatic token management
- **Real-Time Updates** - WebSocket connection with automatic reconnection
- **Audit Logging** - Complete activity tracking for compliance
- **Statistics** - System-wide metrics and health monitoring

## 📦 What's Included

### Core Files

```
frontend-api/
├── types.ts              # TypeScript type definitions
├── api-client.ts         # HTTP API client
├── websocket-client.ts   # WebSocket client with reconnection
├── react-hooks.ts        # React hooks for easy integration
├── index.ts              # Main export file
├── package.json          # Dependencies
├── README.md             # Documentation
└── examples/
    ├── vanilla-js-example.ts   # Vanilla JS/TS examples
    └── react-example.tsx       # React component examples
```

## 🚀 Quick Start

### Step 1: Copy Files to Your Project

```bash
# Copy the entire frontend-api folder to your project
cp -r frontend-api /path/to/your/frontend/src/
```

### Step 2: Install Dependencies

```bash
# If using React
npm install react
# or
yarn add react
```

### Step 3: Basic Usage

```typescript
import { apiClient, wsClient } from './frontend-api';

// Login
const user = await apiClient.auth.login({
  email: 'admin@banking.test',
  password: 'password123'
});

// Connect WebSocket
wsClient.connect();
wsClient.subscribe(['stats', 'transactions']);
```

### Step 4: React Usage

```typescript
import { useAuth, useUsers, useWebSocket } from './frontend-api';

function App() {
  const { user, isAuthenticated, login, logout } = useAuth();
  const { data: users } = useUsers({ page: 1, page_size: 10 });
  const { isConnected } = useWebSocket(['stats'], { autoConnect: true });

  // Your app logic here
}
```

## 🔐 Authentication Flow

### 1. Login

```typescript
// Method 1: Direct API call
import { apiClient } from './frontend-api';

const user = await apiClient.auth.login({
  email: 'admin@banking.test',
  password: 'password123'
});
// Token is automatically stored in localStorage

// Method 2: Using React hook
import { useAuth } from './frontend-api';

function LoginPage() {
  const { login, isLoading, error } = useAuth();

  const handleLogin = async () => {
    await login('admin@banking.test', 'password123');
  };
}
```

### 2. Check Authentication Status

```typescript
// Direct check
if (apiClient.auth.isAuthenticated()) {
  // User is logged in
}

// React hook
const { isAuthenticated, user } = useAuth();
```

### 3. Logout

```typescript
// Direct API call
await apiClient.auth.logout();

// React hook
const { logout } = useAuth();
await logout();
```

## 👥 User Management

### List Users (Admin)

```typescript
// Get paginated users
const response = await apiClient.users.list({
  page: 1,
  page_size: 10,
  search: 'john'
});

console.log(response.data);     // Array of users
console.log(response.total);    // Total count
console.log(response.total_pages); // Total pages

// React hook
const { data, isLoading, error, refresh } = useUsers({
  page: 1,
  page_size: 10
});
```

### Get User Details with Roles

```typescript
// Get user with roles and permissions
const user = await apiClient.users.get('user-id-123');

console.log(user.roles);  // Array of roles
user.roles.forEach(role => {
  console.log(role.name);
  console.log(role.permissions);
});

// React hook
const { user, updateUser, deleteUser } = useUser('user-id-123');
```

### Update User

```typescript
// Update user fields
const updatedUser = await apiClient.users.update('user-id-123', {
  first_name: 'Jane',
  is_active: true,
  is_verified: true
});

// React hook
const { updateUser } = useUser('user-id-123');
await updateUser({ first_name: 'Jane' });
```

## 🔒 Roles & Permissions

### Get All Roles

```typescript
// Get roles with permissions
const roles = await apiClient.roles.list();

roles.forEach(role => {
  console.log(role.name);
  console.log(role.permissions.map(p => p.name));
});

// React hook
const { roles, assignRole, removeRole } = useRoles();
```

### Assign/Remove Roles

```typescript
// Assign role to user
await apiClient.roles.assign({
  user_id: 'user-id-123',
  role_id: 'admin-role-id'
});

// Remove role from user
await apiClient.roles.remove({
  user_id: 'user-id-123',
  role_id: 'admin-role-id'
});

// React hook
const { assignRole, removeRole } = useRoles();
await assignRole('user-id', 'role-id');
await removeRole('user-id', 'role-id');
```

### Get Permissions

```typescript
// Get permissions grouped by resource
const permissions = await apiClient.permissions.list();

// { users: [...], accounts: [...], transactions: [...] }
Object.entries(permissions).forEach(([resource, perms]) => {
  console.log(resource, perms);
});
```

## 📊 Statistics & Monitoring

### Get System Statistics

```typescript
// Get statistics
const stats = await apiClient.stats.get();

console.log(stats.totalUsers);
console.log(stats.activeUsers);
console.log(stats.totalBalance);
console.log(stats.totalTransactions);

// React hook with auto-refresh
const { stats, refresh } = useStatistics();

useEffect(() => {
  const interval = setInterval(refresh, 30000); // Refresh every 30s
  return () => clearInterval(interval);
}, [refresh]);
```

### Get System Health

```typescript
// Get health metrics
const health = await apiClient.stats.health();

console.log(health.database);      // "healthy" or "unhealthy"
console.log(health.version);       // "1.0.0"
console.log(health.totalConnections);
```

## 📝 Audit Logs

### Get Audit Logs

```typescript
// Get paginated audit logs
const logs = await apiClient.auditLogs.list({
  page: 1,
  page_size: 50,
  search: 'update'
});

logs.data.forEach(log => {
  console.log(log.action);        // create, update, delete, etc.
  console.log(log.resource_type); // user, account, transaction
  console.log(log.old_values);    // Previous state
  console.log(log.new_values);    // New state
  console.log(log.created_at);    // Timestamp
});

// React hook
const { data, isLoading } = useAuditLogs({ page: 1, page_size: 50 });
```

## 🌐 WebSocket Real-Time Updates

### Basic WebSocket Usage

```typescript
import { wsClient } from './frontend-api';

// Connect
wsClient.connect();

// Subscribe to topics
wsClient.subscribe(['stats', 'transactions', 'notifications']);

// Listen to messages
wsClient.on({
  onConnectionChange: (connected) => {
    console.log(connected ? 'Connected' : 'Disconnected');
  },

  onNotification: (msg) => {
    alert(msg.message); // Show notification
  },

  onTransactionUpdate: (msg) => {
    console.log('Transaction:', msg.description, msg.amount);
  },

  onStatsUpdate: (msg) => {
    console.log('Stats updated:', msg.data);
  }
});

// Disconnect
wsClient.disconnect();
```

### React WebSocket Hook

```typescript
import { useWebSocket } from './frontend-api';

function Dashboard() {
  const { isConnected, messages, subscribe, unsubscribe } = useWebSocket(
    ['stats', 'transactions'],
    { autoConnect: true }
  );

  // Listen for specific message types
  useEffect(() => {
    const statsMessages = messages.filter(m => m.type === 'stats_update');
    if (statsMessages.length > 0) {
      const latest = statsMessages[statsMessages.length - 1];
      if (latest.type === 'stats_update') {
        updateDashboard(latest.data);
      }
    }
  }, [messages]);

  return (
    <div>
      Status: {isConnected ? '🟢 Connected' : '🔴 Disconnected'}
    </div>
  );
}
```

### Available Topics

- `notifications` - System notifications
- `transactions` - Transaction updates
- `accounts` - Account updates
- `stats` - Statistics updates
- `stocks` - Stock price updates
- `stocks:AAPL` - Specific stock symbol

## 🎨 Complete React Example

```typescript
import React, { useEffect } from 'react';
import {
  useAuth,
  useUsers,
  useStatistics,
  useWebSocket,
  useAuditLogs
} from './frontend-api';

function App() {
  const { isAuthenticated, user, logout } = useAuth();

  if (!isAuthenticated) {
    return <LoginPage />;
  }

  return (
    <div className="app">
      <Header user={user} onLogout={logout} />
      <Dashboard />
    </div>
  );
}

function Dashboard() {
  const { stats, refresh } = useStatistics();
  const { data: users } = useUsers({ page: 1, page_size: 5 });
  const { data: auditLogs } = useAuditLogs({ page: 1, page_size: 10 });
  const { isConnected, messages } = useWebSocket(['stats', 'notifications']);

  // Auto-refresh stats every 30 seconds
  useEffect(() => {
    const interval = setInterval(refresh, 30000);
    return () => clearInterval(interval);
  }, [refresh]);

  // Show notifications
  useEffect(() => {
    messages
      .filter(m => m.type === 'notification')
      .forEach(notification => {
        if (notification.type === 'notification') {
          alert(notification.message);
        }
      });
  }, [messages]);

  return (
    <div className="dashboard">
      <div className="stats">
        <StatCard label="Total Users" value={stats?.totalUsers} />
        <StatCard label="Total Balance" value={`$${stats?.totalBalance}`} />
        <StatCard label="Transactions" value={stats?.totalTransactions} />
        <StatCard label="WebSocket" value={isConnected ? '🟢' : '🔴'} />
      </div>

      <div className="recent-users">
        <h2>Recent Users</h2>
        {users?.data.map(user => (
          <div key={user.id}>{user.email}</div>
        ))}
      </div>

      <div className="recent-activity">
        <h2>Recent Activity</h2>
        {auditLogs?.data.map(log => (
          <div key={log.id}>
            {log.action} on {log.resource_type}
          </div>
        ))}
      </div>
    </div>
  );
}

function StatCard({ label, value }: { label: string; value: any }) {
  return (
    <div className="stat-card">
      <h3>{label}</h3>
      <div>{value ?? '-'}</div>
    </div>
  );
}
```

## ⚙️ Configuration

### API Client Configuration

```typescript
import { BankingApiClient } from './frontend-api';

const client = new BankingApiClient({
  baseUrl: 'https://api.mybank.com/api/v1',
  wsUrl: 'wss://api.mybank.com/api/v1',
  tokenKey: 'custom_token_key',
  onTokenExpired: () => {
    window.location.href = '/login';
  },
  onUnauthorized: () => {
    alert('Unauthorized access');
  }
});
```

### WebSocket Configuration

```typescript
import { BankingWebSocketClient } from './frontend-api';

const ws = new BankingWebSocketClient({
  url: 'wss://api.mybank.com/api/v1/ws',
  reconnect: true,
  reconnectDelay: 1000,
  maxReconnectDelay: 30000,
  reconnectAttempts: -1, // Infinite
  debug: true
});
```

## 🔍 Error Handling

### API Errors

```typescript
try {
  const user = await apiClient.auth.login({ email, password });
} catch (error) {
  if (error.message.includes('Unauthorized')) {
    // Invalid credentials
  } else if (error.message.includes('Network')) {
    // Network error
  } else {
    // Other errors
  }
}
```

### Hook Errors

```typescript
const { data, error, isLoading } = useUsers();

if (isLoading) return <div>Loading...</div>;
if (error) return <div>Error: {error}</div>;
```

## 🧪 Testing Credentials

Use these credentials for testing (from backend migrations):

```
Email: admin@banking.test
Password: password123
Role: Admin (full access)

Email: manager@banking.test
Password: password123
Role: Manager (limited admin)

Email: john.doe@banking.test
Password: password123
Role: User (standard user)
```

## 📚 Additional Resources

- [API Client Documentation](./README.md)
- [Vanilla JS Examples](./examples/vanilla-js-example.ts)
- [React Examples](./examples/react-example.tsx)
- [Backend API Documentation](../README.md)

## 🎯 Best Practices

1. **Always use hooks in React** - They handle state and cleanup automatically
2. **Enable WebSocket for real-time updates** - Improves user experience
3. **Handle errors gracefully** - Show user-friendly error messages
4. **Implement loading states** - Show spinners during API calls
5. **Auto-refresh data periodically** - Keep dashboard data fresh
6. **Use TypeScript** - Get full type safety and autocomplete
7. **Store tokens securely** - Consider httpOnly cookies in production
8. **Implement logout on 401** - Redirect to login on unauthorized

## 🚀 Deployment Checklist

- [ ] Update `baseUrl` and `wsUrl` to production endpoints
- [ ] Use HTTPS and WSS in production
- [ ] Implement proper error boundaries
- [ ] Add loading skeletons
- [ ] Implement token refresh
- [ ] Add rate limiting
- [ ] Test WebSocket reconnection
- [ ] Audit security (CSRF, XSS, etc.)
- [ ] Add analytics/monitoring
- [ ] Test with production data

## 🆘 Troubleshooting

### WebSocket not connecting

```typescript
// Check if token is valid
console.log(apiClient.auth.getToken());

// Enable debug mode
const ws = new BankingWebSocketClient({ debug: true });
```

### 401 Unauthorized errors

```typescript
// Check if token exists and is valid
if (!apiClient.auth.isAuthenticated()) {
  // Redirect to login
  window.location.href = '/login';
}
```

### CORS errors

Make sure your backend CORS configuration includes your frontend URL:
```rust
// Backend should have:
"http://localhost:3000" // or your frontend URL
```

## 📞 Support

For issues or questions:
1. Check the [README.md](./README.md)
2. Review [examples](./examples/)
3. Check backend logs for API errors
4. Enable WebSocket debug mode

---

**You're all set!** Start building your banking frontend with full backend integration.
