// React/TypeScript Example
// Complete examples of using React hooks with the Banking API

import React, { useEffect, useState } from 'react';
import {
  useAuth,
  useUsers,
  useUser,
  useRoles,
  useStatistics,
  useAuditLogs,
  useWebSocket,
  useAccounts,
  useTransactions,
} from '../index';

// ============================================================================
// 1. Login Page Example
// ============================================================================

export function LoginPage() {
  const { login, isLoading, error } = useAuth();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await login(email, password);
      // Redirect will happen automatically if you have routing set up
      window.location.href = '/dashboard';
    } catch (err) {
      console.error('Login failed');
    }
  };

  return (
    <div className="login-page">
      <h1>Banking System Login</h1>
      <form onSubmit={handleSubmit}>
        <input
          type="email"
          placeholder="Email"
          value={email}
          onChange={(e) => setEmail(e.target.value)}
          disabled={isLoading}
        />
        <input
          type="password"
          placeholder="Password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          disabled={isLoading}
        />
        <button type="submit" disabled={isLoading}>
          {isLoading ? 'Logging in...' : 'Login'}
        </button>
        {error && <div className="error">{error}</div>}
      </form>
    </div>
  );
}

// ============================================================================
// 2. Dashboard Example with Real-Time Updates
// ============================================================================

export function Dashboard() {
  const { user, logout } = useAuth();
  const { stats, isLoading, refresh } = useStatistics();
  const { isConnected, messages } = useWebSocket(['stats', 'notifications'], {
    autoConnect: true,
  });

  // Auto-refresh stats every 30 seconds
  useEffect(() => {
    const interval = setInterval(refresh, 30000);
    return () => clearInterval(interval);
  }, [refresh]);

  // Listen for WebSocket stats updates
  useEffect(() => {
    const statsMessage = messages.find((m) => m.type === 'stats_update');
    if (statsMessage && statsMessage.type === 'stats_update') {
      console.log('Stats updated via WebSocket:', statsMessage.data);
      refresh(); // Refresh to get latest stats
    }
  }, [messages, refresh]);

  // Show recent notifications
  useEffect(() => {
    messages
      .filter((m) => m.type === 'notification')
      .forEach((notification) => {
        if (notification.type === 'notification') {
          alert(notification.message);
        }
      });
  }, [messages]);

  if (isLoading) {
    return <div>Loading dashboard...</div>;
  }

  return (
    <div className="dashboard">
      <header>
        <h1>Banking Dashboard</h1>
        <div>
          <span>Welcome, {user?.first_name}</span>
          <span>WebSocket: {isConnected ? '🟢 Connected' : '🔴 Disconnected'}</span>
          <button onClick={logout}>Logout</button>
        </div>
      </header>

      <div className="stats-grid">
        <StatCard label="Total Users" value={stats?.totalUsers} />
        <StatCard label="Active Users" value={stats?.activeUsers} />
        <StatCard label="Verified Users" value={stats?.verifiedUsers} />
        <StatCard label="Total Accounts" value={stats?.totalAccounts} />
        <StatCard label="Total Transactions" value={stats?.totalTransactions} />
        <StatCard label="Total Balance" value={`$${stats?.totalBalance}`} />
      </div>

      <RecentActivity />
    </div>
  );
}

function StatCard({ label, value }: { label: string; value: any }) {
  return (
    <div className="stat-card">
      <h3>{label}</h3>
      <div className="stat-value">{value ?? '-'}</div>
    </div>
  );
}

// ============================================================================
// 3. Users Management Page
// ============================================================================

export function UsersPage() {
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState('');
  const { data, isLoading, error, refresh } = useUsers({
    page,
    page_size: 10,
    search: search || undefined,
  });

  if (error) {
    return <div className="error">Error: {error}</div>;
  }

  return (
    <div className="users-page">
      <header>
        <h1>User Management</h1>
        <div>
          <input
            type="text"
            placeholder="Search users..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <button onClick={refresh}>Refresh</button>
        </div>
      </header>

      {isLoading ? (
        <div>Loading...</div>
      ) : (
        <>
          <table>
            <thead>
              <tr>
                <th>Email</th>
                <th>Name</th>
                <th>Phone</th>
                <th>Status</th>
                <th>Verified</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {data?.data.map((user) => (
                <UserRow key={user.id} user={user} onUpdate={refresh} />
              ))}
            </tbody>
          </table>

          <Pagination
            page={page}
            totalPages={data?.total_pages || 1}
            onPageChange={setPage}
          />
        </>
      )}
    </div>
  );
}

function UserRow({
  user,
  onUpdate,
}: {
  user: any;
  onUpdate: () => void;
}) {
  const [showDetails, setShowDetails] = useState(false);

  return (
    <>
      <tr>
        <td>{user.email}</td>
        <td>
          {user.first_name} {user.last_name}
        </td>
        <td>{user.phone || '-'}</td>
        <td>
          <span className={user.is_active ? 'active' : 'inactive'}>
            {user.is_active ? 'Active' : 'Inactive'}
          </span>
        </td>
        <td>{user.is_verified ? '✓' : '✗'}</td>
        <td>
          <button onClick={() => setShowDetails(!showDetails)}>
            {showDetails ? 'Hide' : 'Details'}
          </button>
        </td>
      </tr>
      {showDetails && <UserDetails userId={user.id} onUpdate={onUpdate} />}
    </>
  );
}

// ============================================================================
// 4. User Details with Role Management
// ============================================================================

function UserDetails({ userId, onUpdate }: { userId: string; onUpdate: () => void }) {
  const { user, isLoading, updateUser, deleteUser } = useUser(userId);
  const { roles, assignRole, removeRole } = useRoles();
  const [editing, setEditing] = useState(false);

  if (isLoading) {
    return (
      <tr>
        <td colSpan={6}>Loading user details...</td>
      </tr>
    );
  }

  if (!user) {
    return null;
  }

  const handleUpdate = async (updates: any) => {
    await updateUser(updates);
    setEditing(false);
    onUpdate();
  };

  const handleDelete = async () => {
    if (confirm('Are you sure you want to delete this user?')) {
      await deleteUser();
      onUpdate();
    }
  };

  const handleAssignRole = async (roleId: string) => {
    await assignRole(userId, roleId);
    onUpdate();
  };

  const handleRemoveRole = async (roleId: string) => {
    await removeRole(userId, roleId);
    onUpdate();
  };

  return (
    <tr>
      <td colSpan={6}>
        <div className="user-details">
          <h3>User Details</h3>

          {editing ? (
            <EditUserForm user={user} onSave={handleUpdate} onCancel={() => setEditing(false)} />
          ) : (
            <>
              <div>
                <strong>Email:</strong> {user.email}
              </div>
              <div>
                <strong>Name:</strong> {user.first_name} {user.last_name}
              </div>
              <div>
                <strong>Phone:</strong> {user.phone || '-'}
              </div>
              <div>
                <strong>Address:</strong> {user.address || '-'}
              </div>
              <div>
                <strong>Active:</strong> {user.is_active ? 'Yes' : 'No'}
              </div>
              <div>
                <strong>Verified:</strong> {user.is_verified ? 'Yes' : 'No'}
              </div>
            </>
          )}

          <div className="roles-section">
            <h4>Roles</h4>
            <div className="current-roles">
              {user.roles.map((role) => (
                <div key={role.id} className="role-badge">
                  {role.name}
                  <button onClick={() => handleRemoveRole(role.id)}>×</button>
                </div>
              ))}
            </div>

            <select onChange={(e) => handleAssignRole(e.target.value)} value="">
              <option value="">Assign Role...</option>
              {roles
                .filter((r) => !user.roles.some((ur) => ur.id === r.id))
                .map((role) => (
                  <option key={role.id} value={role.id}>
                    {role.name}
                  </option>
                ))}
            </select>
          </div>

          <div className="permissions-section">
            <h4>Permissions</h4>
            <ul>
              {user.roles.flatMap((role) =>
                role.permissions.map((perm) => <li key={perm.id}>{perm.name}</li>)
              )}
            </ul>
          </div>

          <div className="actions">
            {!editing && <button onClick={() => setEditing(true)}>Edit</button>}
            <button onClick={handleDelete} className="danger">
              Delete User
            </button>
          </div>
        </div>
      </td>
    </tr>
  );
}

function EditUserForm({
  user,
  onSave,
  onCancel,
}: {
  user: any;
  onSave: (updates: any) => void;
  onCancel: () => void;
}) {
  const [formData, setFormData] = useState({
    first_name: user.first_name,
    last_name: user.last_name,
    phone: user.phone || '',
    address: user.address || '',
    is_active: user.is_active,
    is_verified: user.is_verified,
  });

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onSave(formData);
  };

  return (
    <form onSubmit={handleSubmit}>
      <input
        type="text"
        placeholder="First Name"
        value={formData.first_name}
        onChange={(e) => setFormData({ ...formData, first_name: e.target.value })}
      />
      <input
        type="text"
        placeholder="Last Name"
        value={formData.last_name}
        onChange={(e) => setFormData({ ...formData, last_name: e.target.value })}
      />
      <input
        type="tel"
        placeholder="Phone"
        value={formData.phone}
        onChange={(e) => setFormData({ ...formData, phone: e.target.value })}
      />
      <input
        type="text"
        placeholder="Address"
        value={formData.address}
        onChange={(e) => setFormData({ ...formData, address: e.target.value })}
      />
      <label>
        <input
          type="checkbox"
          checked={formData.is_active}
          onChange={(e) => setFormData({ ...formData, is_active: e.target.checked })}
        />
        Active
      </label>
      <label>
        <input
          type="checkbox"
          checked={formData.is_verified}
          onChange={(e) => setFormData({ ...formData, is_verified: e.target.checked })}
        />
        Verified
      </label>
      <button type="submit">Save</button>
      <button type="button" onClick={onCancel}>
        Cancel
      </button>
    </form>
  );
}

// ============================================================================
// 5. Audit Logs Page
// ============================================================================

export function AuditLogsPage() {
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState('');
  const { data, isLoading, error } = useAuditLogs({
    page,
    page_size: 50,
    search: search || undefined,
  });

  return (
    <div className="audit-logs-page">
      <header>
        <h1>Audit Logs</h1>
        <input
          type="text"
          placeholder="Search logs..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
      </header>

      {isLoading ? (
        <div>Loading logs...</div>
      ) : error ? (
        <div className="error">Error: {error}</div>
      ) : (
        <>
          <table>
            <thead>
              <tr>
                <th>Timestamp</th>
                <th>User</th>
                <th>Action</th>
                <th>Resource</th>
                <th>Changes</th>
              </tr>
            </thead>
            <tbody>
              {data?.data.map((log) => (
                <tr key={log.id}>
                  <td>{new Date(log.created_at).toLocaleString()}</td>
                  <td>{log.user_id || '-'}</td>
                  <td>
                    <span className={`action-${log.action}`}>{log.action}</span>
                  </td>
                  <td>
                    {log.resource_type}
                    {log.resource_id && ` (${log.resource_id})`}
                  </td>
                  <td>
                    {log.old_values && (
                      <details>
                        <summary>Old Values</summary>
                        <pre>{JSON.stringify(log.old_values, null, 2)}</pre>
                      </details>
                    )}
                    {log.new_values && (
                      <details>
                        <summary>New Values</summary>
                        <pre>{JSON.stringify(log.new_values, null, 2)}</pre>
                      </details>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          <Pagination
            page={page}
            totalPages={data?.total_pages || 1}
            onPageChange={setPage}
          />
        </>
      )}
    </div>
  );
}

// ============================================================================
// 6. Accounts Page
// ============================================================================

export function AccountsPage() {
  const { accounts, isLoading, error, refresh } = useAccounts();

  return (
    <div className="accounts-page">
      <header>
        <h1>My Accounts</h1>
        <button onClick={refresh}>Refresh</button>
      </header>

      {isLoading ? (
        <div>Loading accounts...</div>
      ) : error ? (
        <div className="error">Error: {error}</div>
      ) : (
        <div className="accounts-grid">
          {accounts.map((account) => (
            <div key={account.id} className="account-card">
              <h3>{account.account_type}</h3>
              <div className="account-number">{account.account_number}</div>
              <div className="balance">
                {account.balance} {account.currency}
              </div>
              <div className="status">{account.is_active ? 'Active' : 'Inactive'}</div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

// ============================================================================
// 7. Recent Activity Component
// ============================================================================

function RecentActivity() {
  const { data, isLoading } = useAuditLogs({ page: 1, page_size: 10 });

  if (isLoading) {
    return <div>Loading activity...</div>;
  }

  return (
    <div className="recent-activity">
      <h2>Recent Activity</h2>
      <ul>
        {data?.data.map((log) => (
          <li key={log.id}>
            <strong>{log.action}</strong> on {log.resource_type}
            <span className="time">{new Date(log.created_at).toLocaleString()}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

// ============================================================================
// 8. Pagination Component
// ============================================================================

function Pagination({
  page,
  totalPages,
  onPageChange,
}: {
  page: number;
  totalPages: number;
  onPageChange: (page: number) => void;
}) {
  return (
    <div className="pagination">
      <button disabled={page === 1} onClick={() => onPageChange(page - 1)}>
        Previous
      </button>
      <span>
        Page {page} of {totalPages}
      </span>
      <button disabled={page === totalPages} onClick={() => onPageChange(page + 1)}>
        Next
      </button>
    </div>
  );
}

// ============================================================================
// 9. Complete App Example
// ============================================================================

export function App() {
  const { isAuthenticated } = useAuth();
  const [currentPage, setCurrentPage] = useState('dashboard');

  if (!isAuthenticated) {
    return <LoginPage />;
  }

  return (
    <div className="app">
      <nav>
        <button onClick={() => setCurrentPage('dashboard')}>Dashboard</button>
        <button onClick={() => setCurrentPage('users')}>Users</button>
        <button onClick={() => setCurrentPage('accounts')}>Accounts</button>
        <button onClick={() => setCurrentPage('audit')}>Audit Logs</button>
      </nav>

      <main>
        {currentPage === 'dashboard' && <Dashboard />}
        {currentPage === 'users' && <UsersPage />}
        {currentPage === 'accounts' && <AccountsPage />}
        {currentPage === 'audit' && <AuditLogsPage />}
      </main>
    </div>
  );
}
