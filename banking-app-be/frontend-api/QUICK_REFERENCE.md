# Quick Reference Card

## 🚀 Installation

```bash
# Copy to your project
cp -r frontend-api /path/to/your/frontend/src/
```

## 🔐 Authentication

```typescript
import { apiClient, useAuth } from './frontend-api';

// Login
const user = await apiClient.auth.login({ email, password });

// Logout
await apiClient.auth.logout();

// React Hook
const { user, isAuthenticated, login, logout } = useAuth();
```

## 👥 User Management

```typescript
import { apiClient, useUsers, useUser } from './frontend-api';

// List users (paginated)
const response = await apiClient.users.list({ page: 1, page_size: 10 });

// Get user with roles
const user = await apiClient.users.get(userId);

// Update user
const updated = await apiClient.users.update(userId, { first_name: 'Jane' });

// Delete user
await apiClient.users.delete(userId);

// React Hooks
const { data, isLoading, error, refresh } = useUsers({ page: 1, page_size: 10 });
const { user, updateUser, deleteUser } = useUser(userId);
```

## 🔒 Roles & Permissions

```typescript
import { apiClient, useRoles } from './frontend-api';

// Get all roles
const roles = await apiClient.roles.list();

// Assign role
await apiClient.roles.assign({ user_id: userId, role_id: roleId });

// Remove role
await apiClient.roles.remove({ user_id: userId, role_id: roleId });

// Get permissions
const permissions = await apiClient.permissions.list();

// React Hook
const { roles, assignRole, removeRole } = useRoles();
await assignRole(userId, roleId);
```

## 📊 Statistics

```typescript
import { apiClient, useStatistics } from './frontend-api';

// Get stats
const stats = await apiClient.stats.get();
// { totalUsers, activeUsers, totalBalance, totalTransactions, ... }

// Get health
const health = await apiClient.stats.health();
// { database: "healthy", version: "1.0.0", ... }

// React Hook (with auto-refresh)
const { stats, isLoading, refresh } = useStatistics();
useEffect(() => {
  const interval = setInterval(refresh, 30000);
  return () => clearInterval(interval);
}, [refresh]);
```

## 📝 Audit Logs

```typescript
import { apiClient, useAuditLogs } from './frontend-api';

// Get logs
const logs = await apiClient.auditLogs.list({
  page: 1,
  page_size: 50,
  search: 'update'
});

// React Hook
const { data, isLoading, error } = useAuditLogs({ page: 1, page_size: 50 });
```

## 🌐 WebSocket

```typescript
import { wsClient, useWebSocket } from './frontend-api';

// Basic usage
wsClient.connect();
wsClient.subscribe(['stats', 'transactions', 'notifications']);

wsClient.on({
  onNotification: (msg) => alert(msg.message),
  onTransactionUpdate: (msg) => console.log(msg),
  onStatsUpdate: (msg) => updateDashboard(msg.data),
  onConnectionChange: (connected) => console.log(connected)
});

wsClient.disconnect();

// React Hook
const { isConnected, messages, subscribe } = useWebSocket(
  ['stats', 'notifications'],
  { autoConnect: true }
);

// Listen for specific messages
useEffect(() => {
  messages
    .filter(m => m.type === 'notification')
    .forEach(n => toast(n.message));
}, [messages]);
```

## 📋 Available Topics

- `notifications` - System notifications
- `transactions` - Transaction updates
- `accounts` - Account updates
- `stats` - Statistics updates
- `stocks` - Stock updates
- `stocks:AAPL` - Specific stock symbol

## 🎨 Complete React Example

```typescript
import React, { useEffect } from 'react';
import { useAuth, useStatistics, useWebSocket } from './frontend-api';

function App() {
  const { isAuthenticated, user, login, logout } = useAuth();

  if (!isAuthenticated) {
    return <LoginPage onLogin={login} />;
  }

  return <Dashboard user={user} onLogout={logout} />;
}

function Dashboard({ user, onLogout }) {
  const { stats, refresh } = useStatistics();
  const { isConnected } = useWebSocket(['stats', 'notifications']);

  useEffect(() => {
    const interval = setInterval(refresh, 30000);
    return () => clearInterval(interval);
  }, [refresh]);

  return (
    <div>
      <h1>Welcome, {user.first_name}</h1>
      <div>WS: {isConnected ? '🟢' : '🔴'}</div>
      <div>Users: {stats?.totalUsers}</div>
      <div>Balance: ${stats?.totalBalance}</div>
      <button onClick={onLogout}>Logout</button>
    </div>
  );
}
```

## ⚙️ Configuration

```typescript
import { BankingApiClient, BankingWebSocketClient } from './frontend-api';

// Custom API client
const client = new BankingApiClient({
  baseUrl: 'https://api.mybank.com/api/v1',
  wsUrl: 'wss://api.mybank.com/api/v1',
  tokenKey: 'my_token_key',
  onTokenExpired: () => window.location.href = '/login'
});

// Custom WebSocket client
const ws = new BankingWebSocketClient({
  url: 'wss://api.mybank.com/api/v1/ws',
  reconnect: true,
  reconnectDelay: 1000,
  maxReconnectDelay: 30000,
  debug: true
});
```

## 🧪 Test Credentials

```
admin@banking.test / password123       (admin)
manager@banking.test / password123     (manager)
john.doe@banking.test / password123    (user)
```

## 🔍 Error Handling

```typescript
// API calls
try {
  const user = await apiClient.auth.login({ email, password });
} catch (error) {
  console.error('Login failed:', error.message);
}

// React hooks
const { data, error, isLoading } = useUsers();

if (isLoading) return <div>Loading...</div>;
if (error) return <div>Error: {error}</div>;
return <div>{data.data.map(...)}</div>;
```

## 📚 Documentation

- [Full Documentation](./README.md)
- [Integration Guide](./INTEGRATION_GUIDE.md)
- [Vanilla JS Examples](./examples/vanilla-js-example.ts)
- [React Examples](./examples/react-example.tsx)

## 🎯 Common Patterns

### Auto-refresh data
```typescript
const { refresh } = useStatistics();
useEffect(() => {
  const interval = setInterval(refresh, 30000);
  return () => clearInterval(interval);
}, [refresh]);
```

### Show notifications
```typescript
const { messages } = useWebSocket(['notifications']);
useEffect(() => {
  messages.forEach(msg => {
    if (msg.type === 'notification') {
      toast(msg.message);
    }
  });
}, [messages]);
```

### Update on WebSocket message
```typescript
const { refresh } = useStatistics();
const { messages } = useWebSocket(['stats']);
useEffect(() => {
  const statsMsg = messages.find(m => m.type === 'stats_update');
  if (statsMsg) refresh();
}, [messages, refresh]);
```

## 🚀 Quick Start Checklist

- [ ] Copy `frontend-api/` to your project
- [ ] Import what you need
- [ ] Configure API URLs (if needed)
- [ ] Use `apiClient` for API calls or hooks for React
- [ ] Connect WebSocket for real-time updates
- [ ] Handle errors and loading states
- [ ] Test with provided credentials

---

**You're ready to build! 🎉**
