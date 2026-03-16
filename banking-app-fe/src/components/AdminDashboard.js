import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useWebSocket } from '../contexts/WebSocketContext';
import { api } from '../api/client';
import Notifications from './Notifications';
import PasskeyPrompt from './admin/PasskeyPrompt';

const AdminDashboard = () => {
  const { logout } = useAuth();
  const { notifications } = useWebSocket();
  const [stats, setStats] = useState({});
  const [users, setUsers] = useState([]);
  const [accounts, setAccounts] = useState([]);
  const [transactions, setTransactions] = useState([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchAdminData();
  }, []);

  // Refresh stats when stats_update notification is received
  useEffect(() => {
    const hasStatsUpdate = notifications.some(n => n.message.includes('System statistics updated'));
    if (hasStatsUpdate) {
      fetchStats();
    }
  }, [notifications]);

  const fetchAdminData = async () => {
    try {
      const [statsRes, usersRes, accountsRes, transactionsRes] = await Promise.all([
        api.admin.getStats(),
        api.users.getAll(),
        api.accounts.getAll(),
        api.transactions.getAll(),
      ]);
      setStats(statsRes.data);
      setUsers(usersRes.data.data || []);
      setAccounts(accountsRes.data.data || []);
      setTransactions(transactionsRes.data.data || []);
    } catch (error) {
      console.error('Error fetching admin data:', error);
    } finally {
      setLoading(false);
    }
  };

  const fetchStats = async () => {
    try {
      const statsRes = await api.admin.getStats();
      setStats(statsRes.data);
    } catch (error) {
      console.error('Error fetching stats:', error);
    }
  };

  const handleLogout = async () => {
    await logout();
  };

  if (loading) return <div>Loading...</div>;

  return (
    <div className="admin-dashboard">
      <PasskeyPrompt />
      <Notifications />
      <header>
        <h1>Admin Dashboard</h1>
        <button onClick={handleLogout}>Logout</button>
      </header>
      <div className="admin-content">
        <section className="stats">
          <h2>System Statistics</h2>
          <p>Total Users: {stats.total_users}</p>
          <p>Total Accounts: {stats.total_accounts}</p>
          <p>Total Transactions: {stats.total_transactions}</p>
        </section>
        <section className="users">
          <h2>Users</h2>
          <ul>
            {users.slice(0, 10).map((user) => (
              <li key={user.id}>
                {user.first_name} {user.last_name} - {user.email} - {user.role}
              </li>
            ))}
          </ul>
        </section>
        <section className="accounts">
          <h2>Accounts</h2>
          <ul>
            {accounts.slice(0, 10).map((account) => (
              <li key={account.id}>
                {account.account_type} - {account.currency} - Balance: {account.balance}
              </li>
            ))}
          </ul>
        </section>
        <section className="transactions">
          <h2>Transactions</h2>
          <ul>
            {transactions.slice(0, 10).map((transaction) => (
              <li key={transaction.id}>
                {transaction.transaction_type} - {transaction.amount} {transaction.currency}
              </li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
};

export default AdminDashboard;
