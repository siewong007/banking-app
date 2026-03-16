# Banking System Frontend API Client

Complete TypeScript client for integrating with the Banking System backend API.

## Features

✅ **Full TypeScript Support** - Complete type definitions for all API responses
✅ **React Hooks** - Easy-to-use hooks for React applications
✅ **WebSocket Client** - Real-time updates with automatic reconnection
✅ **Authentication** - Built-in JWT token management
✅ **Error Handling** - Consistent error handling across all endpoints
✅ **Pagination** - Built-in pagination support

## Installation

Copy the `frontend-api` folder into your frontend project:

```bash
cp -r frontend-api /path/to/your/frontend/src/
```

## Quick Start

### 1. Basic API Usage (Vanilla JS/TS)

```typescript
import { apiClient } from './frontend-api';

// Login
const user = await apiClient.auth.login({
  email: 'admin@banking.test',
  password: 'password123'
});

// Get users
const users = await apiClient.users.list({ page: 1, page_size: 10 });

// Get statistics
const stats = await apiClient.stats.get();
```

### 2. React Hooks Usage

```typescript
import { useAuth, useUsers, useStatistics } from './frontend-api';

function LoginPage() {
  const { login, isLoading, error } = useAuth();

  const handleLogin = async (email: string, password: string) => {
    try {
      await login(email, password);
      // Redirect to dashboard
    } catch (err) {
      console.error('Login failed', err);
    }
  };

  return (
    <form onSubmit={handleSubmit}>
      {/* Login form */}
    </form>
  );
}

function UsersPage() {
  const { data, isLoading, error, refresh } = useUsers({ page: 1, page_size: 10 });

  if (isLoading) return <div>Loading...</div>;
  if (error) return <div>Error: {error}</div>;

  return (
    <div>
      {data?.data.map(user => (
        <div key={user.id}>{user.email}</div>
      ))}
    </div>
  );
}

function Dashboard() {
  const { stats, isLoading, refresh } = useStatistics();

  useEffect(() => {
    // Refresh every 30 seconds
    const interval = setInterval(refresh, 30000);
    return () => clearInterval(interval);
  }, [refresh]);

  return (
    <div>
      <h1>Total Users: {stats?.totalUsers}</h1>
      <h1>Total Balance: ${stats?.totalBalance}</h1>
    </div>
  );
}
```

### 3. WebSocket Usage

```typescript
import { useWebSocket } from './frontend-api';

function RealTimeUpdates() {
  const { isConnected, messages, subscribe } = useWebSocket(
    ['stats', 'transactions', 'notifications'],
    { autoConnect: true }
  );

  useEffect(() => {
    messages.forEach(msg => {
      if (msg.type === 'notification') {
        toast(msg.message);
      }
    });
  }, [messages]);

  return (
    <div>
      Status: {isConnected ? 'Connected' : 'Disconnected'}
    </div>
  );
}
```

## API Reference

### Authentication

#### `auth.login(credentials)`

Login with email and password.

```typescript
const user = await apiClient.auth.login({
  email: 'user@example.com',
  password: 'password123'
});
```

#### `auth.register(userData)`

Register a new user.

```typescript
const user = await apiClient.auth.register({
  email: 'user@example.com',
  password: 'password123',
  first_name: 'John',
  last_name: 'Doe',
  phone: '+1234567890'
});
```

#### `auth.logout()`

Logout and invalidate tokens.

```typescript
await apiClient.auth.logout();
```

### User Management

#### `users.list(params)`

Get paginated list of users (admin only).

```typescript
const response = await apiClient.users.list({
  page: 1,
  page_size: 10,
  search: 'john'
});

console.log(response.data); // Array of users
console.log(response.total); // Total count
console.log(response.total_pages); // Total pages
```

#### `users.get(userId)`

Get user by ID with roles.

```typescript
const user = await apiClient.users.get('user-id-123');
console.log(user.roles); // Array of roles with permissions
```

#### `users.update(userId, updates)`

Update user (admin only).

```typescript
const updatedUser = await apiClient.users.update('user-id-123', {
  first_name: 'Jane',
  is_active: true
});
```

#### `users.delete(userId)`

Delete user (admin only).

```typescript
await apiClient.users.delete('user-id-123');
```

#### `users.updateProfile(updates)`

Update current user's profile.

```typescript
const user = await apiClient.users.updateProfile({
  phone: '+1234567890',
  address: '123 Main St'
});
```

### Roles & Permissions

#### `roles.list()`

Get all roles with permissions.

```typescript
const roles = await apiClient.roles.list();
// [{ id, name, description, permissions: [...] }]
```

#### `roles.assign(request)`

Assign role to user.

```typescript
await apiClient.roles.assign({
  user_id: 'user-id-123',
  role_id: 'role-id-456'
});
```

#### `roles.remove(request)`

Remove role from user.

```typescript
await apiClient.roles.remove({
  user_id: 'user-id-123',
  role_id: 'role-id-456'
});
```

#### `permissions.list()`

Get all permissions grouped by resource.

```typescript
const permissions = await apiClient.permissions.list();
// { users: [...], accounts: [...], ... }
```

### Accounts

#### `accounts.list()`

Get all accounts for current user.

```typescript
const accounts = await apiClient.accounts.list();
```

#### `accounts.create(data)`

Create new account.

```typescript
const account = await apiClient.accounts.create({
  account_type: 'checking',
  currency: 'USD',
  initial_balance: '1000.00'
});
```

### Transactions

#### `transactions.list()`

Get all transactions for current user.

```typescript
const transactions = await apiClient.transactions.list();
```

#### `transactions.create(data)`

Create new transaction.

```typescript
const transaction = await apiClient.transactions.create({
  from_account_id: 'account-123',
  to_account_id: 'account-456',
  amount: '100.00',
  currency: 'USD',
  transaction_type: 'transfer',
  description: 'Payment'
});
```

### Statistics

#### `stats.get()`

Get system statistics (admin only).

```typescript
const stats = await apiClient.stats.get();
console.log(stats.totalUsers);
console.log(stats.totalBalance);
```

#### `stats.health()`

Get system health metrics (admin only).

```typescript
const health = await apiClient.stats.health();
console.log(health.database); // "healthy" or "unhealthy"
console.log(health.version);
```

### Audit Logs

#### `auditLogs.list(params)`

Get paginated audit logs (admin only).

```typescript
const logs = await apiClient.auditLogs.list({
  page: 1,
  page_size: 50,
  search: 'user_update'
});

logs.data.forEach(log => {
  console.log(log.action, log.resource_type, log.created_at);
  console.log(log.old_values, log.new_values);
});
```

## WebSocket Reference

### Topics

Available topics for subscription:

- `notifications` - System notifications
- `transactions` - Transaction updates
- `accounts` - Account updates
- `stats` - Statistics updates
- `stocks` - Stock price updates
- `stocks:AAPL` - Specific stock updates

### Basic WebSocket Usage

```typescript
import { wsClient } from './frontend-api';

// Connect
wsClient.connect();

// Subscribe to topics
wsClient.subscribe(['stats', 'transactions']);

// Listen to messages
wsClient.on({
  onMessage: (msg) => {
    console.log('Received:', msg);
  },
  onNotification: (msg) => {
    alert(msg.message);
  },
  onStatsUpdate: (msg) => {
    updateDashboard(msg.data);
  },
  onConnectionChange: (connected) => {
    console.log(connected ? 'Connected' : 'Disconnected');
  }
});

// Disconnect
wsClient.disconnect();
```

### Advanced WebSocket with Reconnection

```typescript
import { createWebSocketClient } from './frontend-api';

const ws = createWebSocketClient(
  {
    onMessage: (msg) => console.log(msg),
    onError: (err) => console.error(err),
  },
  {
    reconnect: true,
    reconnectDelay: 1000,
    maxReconnectDelay: 30000,
    reconnectAttempts: -1, // Infinite
    debug: true
  }
);
```

## React Hooks Reference

### `useAuth()`

Authentication hook.

```typescript
const {
  user,
  isAuthenticated,
  isLoading,
  error,
  login,
  register,
  logout
} = useAuth();
```

### `useUsers(params)`

Users list hook.

```typescript
const { data, isLoading, error, refresh } = useUsers({
  page: 1,
  page_size: 10,
  search: 'john'
});
```

### `useUser(userId)`

Single user hook.

```typescript
const {
  user,
  isLoading,
  error,
  refresh,
  updateUser,
  deleteUser
} = useUser('user-id-123');

// Update user
await updateUser({ first_name: 'Jane' });

// Delete user
await deleteUser();
```

### `useRoles()`

Roles hook.

```typescript
const {
  roles,
  isLoading,
  error,
  refresh,
  assignRole,
  removeRole
} = useRoles();

// Assign role
await assignRole('user-id', 'role-id');
```

### `useStatistics()`

Statistics hook with auto-refresh.

```typescript
const { stats, isLoading, error, refresh } = useStatistics();

// Auto-refresh every 30 seconds
useEffect(() => {
  const interval = setInterval(refresh, 30000);
  return () => clearInterval(interval);
}, [refresh]);
```

### `useWebSocket(topics, options)`

WebSocket hook.

```typescript
const {
  isConnected,
  messages,
  error,
  connect,
  disconnect,
  subscribe,
  unsubscribe,
  clearMessages
} = useWebSocket(['stats', 'transactions'], {
  autoConnect: true,
  maxMessages: 100
});
```

## Configuration

### API Client Configuration

```typescript
import { BankingApiClient } from './frontend-api';

const client = new BankingApiClient({
  baseUrl: 'https://api.mybank.com/api/v1',
  wsUrl: 'wss://api.mybank.com/api/v1',
  tokenKey: 'my_custom_token_key',
  onTokenExpired: () => {
    // Redirect to login
    window.location.href = '/login';
  },
  onUnauthorized: () => {
    // Show unauthorized modal
    showUnauthorizedModal();
  }
});
```

### WebSocket Configuration

```typescript
import { BankingWebSocketClient } from './frontend-api';

const ws = new BankingWebSocketClient({
  url: 'wss://api.mybank.com/api/v1/ws',
  tokenKey: 'my_custom_token_key',
  reconnect: true,
  reconnectDelay: 1000,
  maxReconnectDelay: 30000,
  reconnectAttempts: -1,
  debug: process.env.NODE_ENV === 'development'
});
```

## Error Handling

All API methods throw errors that can be caught:

```typescript
try {
  const user = await apiClient.auth.login({ email, password });
} catch (error) {
  if (error.message.includes('Unauthorized')) {
    // Handle unauthorized
  } else if (error.message.includes('Network')) {
    // Handle network error
  } else {
    // Handle other errors
  }
}
```

With hooks, errors are returned in state:

```typescript
const { data, error } = useUsers();

if (error) {
  return <ErrorMessage message={error} />;
}
```

## Complete Example Application

```typescript
import React, { useEffect } from 'react';
import {
  useAuth,
  useUsers,
  useStatistics,
  useWebSocket
} from './frontend-api';

function App() {
  const { isAuthenticated, login, logout } = useAuth();

  if (!isAuthenticated) {
    return <LoginPage onLogin={login} />;
  }

  return (
    <Dashboard onLogout={logout} />
  );
}

function Dashboard({ onLogout }) {
  const { stats, refresh } = useStatistics();
  const { isConnected } = useWebSocket(['stats'], {
    autoConnect: true
  });

  // Auto-refresh stats every 30 seconds
  useEffect(() => {
    const interval = setInterval(refresh, 30000);
    return () => clearInterval(interval);
  }, [refresh]);

  return (
    <div>
      <header>
        <h1>Banking Dashboard</h1>
        <button onClick={onLogout}>Logout</button>
        <span>WebSocket: {isConnected ? '🟢' : '🔴'}</span>
      </header>

      <div className="stats">
        <StatCard label="Total Users" value={stats?.totalUsers} />
        <StatCard label="Active Users" value={stats?.activeUsers} />
        <StatCard label="Total Balance" value={`$${stats?.totalBalance}`} />
        <StatCard label="Transactions" value={stats?.totalTransactions} />
      </div>

      <UsersTable />
    </div>
  );
}

function UsersTable() {
  const { data, isLoading, error } = useUsers({ page: 1, page_size: 10 });

  if (isLoading) return <div>Loading...</div>;
  if (error) return <div>Error: {error}</div>;

  return (
    <table>
      <thead>
        <tr>
          <th>Email</th>
          <th>Name</th>
          <th>Status</th>
        </tr>
      </thead>
      <tbody>
        {data?.data.map(user => (
          <tr key={user.id}>
            <td>{user.email}</td>
            <td>{user.first_name} {user.last_name}</td>
            <td>{user.is_active ? 'Active' : 'Inactive'}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
```

## License

This API client is part of the Banking System project.
