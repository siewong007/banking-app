import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useNavigate } from 'react-router-dom';
import { apiClient } from '../api/client';
import Notifications from './Notifications';
import Spinner from './Spinner';
import './Dashboard.css';

const Dashboard = () => {
  const { logout, user } = useAuth();
  const navigate = useNavigate();
  const [accounts, setAccounts] = useState([]);
  const [transactions, setTransactions] = useState([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchData();
  }, []);

  const fetchData = async () => {
    try {
      const [accountsRes, transactionsRes] = await Promise.all([
        apiClient.get('/accounts'),
        apiClient.get('/transactions'),
      ]);

      const accountsResponse = await accountsRes.json();
      const transactionsResponse = await transactionsRes.json();

      const accountsData = accountsResponse.data?.data || accountsResponse.data || [];
      const transactionsData = transactionsResponse.data?.data || transactionsResponse.data || [];

      setAccounts(Array.isArray(accountsData) ? accountsData : []);
      setTransactions(Array.isArray(transactionsData) ? transactionsData : []);
    } catch (error) {
      console.error('Error fetching data:', error);
      setAccounts([]);
      setTransactions([]);
    } finally {
      setLoading(false);
    }
  };

  const handleLogout = async () => {
    await logout();
    navigate('/login');
  };

  const getTotalBalance = () => {
    return accounts.reduce((total, account) => {
      return total + parseFloat(account.balance || 0);
    }, 0);
  };

  if (loading) {
    return <Spinner fullScreen={true} size="large" message="Loading your dashboard..." />;
  }

  return (
    <div className="dashboard-container">
      <Notifications />

      {/* Header */}
      <header className="dashboard-header">
        <div>
          <h1>Welcome back, {user?.first_name || 'User'}</h1>
        </div>
        <div className="dashboard-header-actions">
          <button className="header-button" onClick={() => navigate('/profile')}>
            Profile
          </button>
          <button className="header-button secondary" onClick={handleLogout}>
            Logout
          </button>
        </div>
      </header>

      {/* Main Content */}
      <main className="dashboard-main">
        {/* Stats Grid */}
        <div className="stats-grid">
          <div className="stat-card">
            <div className="stat-label">Total Balance</div>
            <div className="stat-value">${getTotalBalance().toFixed(2)}</div>
            <div className="stat-subtitle">{accounts.length} accounts</div>
          </div>

          <div className="stat-card" style={{ cursor: 'pointer' }} onClick={() => navigate('/create-account')}>
            <div className="stat-label">Accounts</div>
            <div className="stat-value">{accounts.length}</div>
            <div className="stat-subtitle">Create new →</div>
          </div>

          <div className="stat-card">
            <div className="stat-label">Transactions</div>
            <div className="stat-value">{transactions.length}</div>
            <div className="stat-subtitle">This month</div>
          </div>

          <div className="stat-card" style={{ cursor: 'pointer' }} onClick={() => navigate('/stocks')}>
            <div className="stat-label">Markets</div>
            <div className="stat-value">📈</div>
            <div className="stat-subtitle">View markets →</div>
          </div>
        </div>

        {/* Accounts Section */}
        <div className="dashboard-section">
          <div className="section-header">
            <h2 className="section-title">Accounts</h2>
            <button className="header-button" onClick={() => navigate('/create-account')}>
              New Account
            </button>
          </div>

          {accounts.length === 0 ? (
            <div className="empty-state">
              <div className="empty-state-icon">💳</div>
              <h3 className="empty-state-title">No accounts yet</h3>
              <p className="empty-state-description">Create your first account to get started</p>
              <button className="header-button" onClick={() => navigate('/create-account')}>
                Create Account
              </button>
            </div>
          ) : (
            <div className="accounts-grid">
              {accounts.map((account) => (
                <div
                  key={account.id}
                  className="account-card"
                  onClick={() => navigate('/account')}
                >
                  <div className="account-type">{account.account_type}</div>
                  <div className="account-balance">
                    ${parseFloat(account.balance || 0).toFixed(2)}
                  </div>
                  <div className="account-number">
                    {account.account_number || `ID: ${account.id}`}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Transactions Section */}
        <div className="dashboard-section">
          <div className="section-header">
            <h2 className="section-title">Recent Transactions</h2>
            <button className="header-button" onClick={() => navigate('/create-transaction')}>
              New Transaction
            </button>
          </div>

          {transactions.length === 0 ? (
            <div className="empty-state">
              <div className="empty-state-icon">💸</div>
              <h3 className="empty-state-title">No transactions yet</h3>
              <p className="empty-state-description">Start making transactions to see them here</p>
              <button className="header-button" onClick={() => navigate('/create-transaction')}>
                Create Transaction
              </button>
            </div>
          ) : (
            <div className="transactions-list">
              {transactions.slice(0, 10).map((transaction) => {
                const isDebit = transaction.transaction_type === 'debit' || transaction.transaction_type === 'withdrawal';
                return (
                  <div key={transaction.id} className="transaction-item">
                    <div className="transaction-info">
                      <div className="transaction-description">
                        {transaction.description || 'Transaction'}
                      </div>
                      <div className="transaction-date">
                        {new Date(transaction.created_at || transaction.timestamp).toLocaleDateString('en-US', {
                          month: 'short',
                          day: 'numeric',
                          year: 'numeric',
                          hour: '2-digit',
                          minute: '2-digit'
                        })}
                      </div>
                    </div>
                    <div className={`transaction-amount ${isDebit ? 'debit' : 'credit'}`}>
                      {isDebit ? '-' : '+'} ${parseFloat(transaction.amount || 0).toFixed(2)}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </main>
    </div>
  );
};

export default Dashboard;
