import React, { useState, useEffect } from 'react';
import { api } from '../../api/client';
import './AuditLogs.css';

const AuditLogs = () => {
  const [logs, setLogs] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [filters, setFilters] = useState({
    action: '',
    entity_type: '',
    user_id: '',
    date_from: '',
    date_to: ''
  });
  const [pagination, setPagination] = useState({
    page: 1,
    pageSize: 50,
    total: 0
  });

  useEffect(() => {
    fetchAuditLogs();
  }, [pagination.page, filters]);

  const fetchAuditLogs = async () => {
    try {
      setLoading(true);
      setError('');

      // Build query parameters for enhanced audit logs
      const params = {
        page: pagination.page,
        page_size: pagination.pageSize,
        ...(filters.action && { action: filters.action }),
        ...(filters.entity_type && { entity_type: filters.entity_type }),
        ...(filters.user_id && { user_id: filters.user_id }),
        ...(filters.date_from && { start_date: filters.date_from }),
        ...(filters.date_to && { end_date: filters.date_to })
      };

      // Use enhanced audit logs endpoint
      const response = await api.admin.getEnhancedAuditLogs(params);

      if (response.data) {
        const data = response.data;

        // Enhanced audit logs response format
        const auditEntries = data.logs.map(log => ({
          id: log.id,
          timestamp: log.timestamp,
          user_id: log.user_id || 'system',
          user_email: log.user?.email || 'N/A',
          user_name: log.user?.full_name || 'N/A',
          action: log.action,
          action_category: log.action_category || 'other',
          entity_type: log.entity_type,
          entity_id: log.entity_id,
          details: log.details || {},
          ip_address: log.ip_address || 'N/A',
          user_agent: log.user_agent || 'N/A',
          changes: log.changes || null
        }));

        setLogs(auditEntries);
        setPagination(prev => ({
          ...prev,
          total: data.total || auditEntries.length
        }));
      }
    } catch (err) {
      console.error('Error fetching audit logs:', err);
      setError(err.message || 'Failed to load audit logs');
    } finally {
      setLoading(false);
    }
  };

  const handleFilterChange = (field, value) => {
    setFilters(prev => ({
      ...prev,
      [field]: value
    }));
    setPagination(prev => ({ ...prev, page: 1 }));
  };

  const handleClearFilters = () => {
    setFilters({
      action: '',
      entity_type: '',
      user_id: '',
      date_from: '',
      date_to: ''
    });
    setPagination(prev => ({ ...prev, page: 1 }));
  };

  const formatDate = (dateString) => {
    return new Date(dateString).toLocaleString('en-US', {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit'
    });
  };

  const getActionIcon = (action) => {
    const icons = {
      'deposit': '⬇️',
      'withdrawal': '⬆️',
      'transfer': '🔄',
      'create': '➕',
      'update': '✏️',
      'delete': '🗑️',
      'login': '🔐',
      'logout': '🚪'
    };
    return icons[action] || '📝';
  };

  const getActionColor = (action) => {
    const colors = {
      'deposit': '#10b981',
      'withdrawal': '#ef4444',
      'transfer': '#3b82f6',
      'create': '#8b5cf6',
      'update': '#f59e0b',
      'delete': '#dc2626',
      'login': '#059669',
      'logout': '#6b7280'
    };
    return colors[action] || '#6b7280';
  };

  if (loading && logs.length === 0) {
    return (
      <div className="audit-logs-container">
        <div className="loading-state">
          <div className="spinner"></div>
          <p>Loading audit logs...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="audit-logs-container">
      <div className="header">
        <div>
          <h2>Audit Logs</h2>
          <p className="subtitle">Track all system activity and user actions</p>
        </div>
        <button onClick={fetchAuditLogs} className="refresh-button">
          🔄 Refresh
        </button>
      </div>

      {error && (
        <div className="error-alert">
          <span className="error-icon">⚠️</span>
          {error}
        </div>
      )}

      {/* Filters */}
      <div className="filters-section">
        <div className="filters-grid">
          <div className="filter-group">
            <label>Action</label>
            <select
              value={filters.action}
              onChange={(e) => handleFilterChange('action', e.target.value)}
            >
              <option value="">All Actions</option>
              <option value="deposit">Deposit</option>
              <option value="withdrawal">Withdrawal</option>
              <option value="transfer">Transfer</option>
              <option value="create">Create</option>
              <option value="update">Update</option>
              <option value="delete">Delete</option>
              <option value="login">Login</option>
              <option value="logout">Logout</option>
            </select>
          </div>

          <div className="filter-group">
            <label>Entity Type</label>
            <select
              value={filters.entity_type}
              onChange={(e) => handleFilterChange('entity_type', e.target.value)}
            >
              <option value="">All Types</option>
              <option value="user">User</option>
              <option value="account">Account</option>
              <option value="transaction">Transaction</option>
              <option value="role">Role</option>
              <option value="permission">Permission</option>
            </select>
          </div>

          <div className="filter-group">
            <label>Date From</label>
            <input
              type="date"
              value={filters.date_from}
              onChange={(e) => handleFilterChange('date_from', e.target.value)}
            />
          </div>

          <div className="filter-group">
            <label>Date To</label>
            <input
              type="date"
              value={filters.date_to}
              onChange={(e) => handleFilterChange('date_to', e.target.value)}
            />
          </div>
        </div>

        {(filters.action || filters.entity_type || filters.date_from || filters.date_to) && (
          <button onClick={handleClearFilters} className="clear-filters-btn">
            Clear Filters
          </button>
        )}
      </div>

      {/* Logs Table */}
      <div className="logs-section">
        <div className="logs-header">
          <span>Showing {logs.length} of {pagination.total} logs</span>
        </div>

        <div className="logs-list">
          {logs.map((log) => (
            <div key={log.id} className="log-item">
              <div className="log-icon" style={{ background: getActionColor(log.action) }}>
                {getActionIcon(log.action)}
              </div>

              <div className="log-content">
                <div className="log-header-row">
                  <div className="log-action">
                    <span
                      className="action-badge"
                      style={{ background: getActionColor(log.action) }}
                    >
                      {log.action.toUpperCase()}
                    </span>
                    <span className="entity-type">{log.entity_type}</span>
                  </div>
                  <div className="log-timestamp">{formatDate(log.timestamp)}</div>
                </div>

                <div className="log-details">
                  {log.details.description && (
                    <div className="detail-item">
                      <strong>Description:</strong> {log.details.description}
                    </div>
                  )}
                  {log.details.amount && (
                    <div className="detail-item">
                      <strong>Amount:</strong> {log.details.currency} {log.details.amount}
                    </div>
                  )}
                  {log.details.status && (
                    <div className="detail-item">
                      <strong>Status:</strong>
                      <span className={`status-badge status-${log.details.status}`}>
                        {log.details.status}
                      </span>
                    </div>
                  )}
                </div>

                <div className="log-meta">
                  {log.user_name !== 'N/A' && (
                    <span className="meta-item">
                      <strong>User:</strong> {log.user_name} ({log.user_email})
                    </span>
                  )}
                  {log.user_name === 'N/A' && (
                    <span className="meta-item">
                      <strong>User ID:</strong> {log.user_id}
                    </span>
                  )}
                  <span className="meta-item">
                    <strong>Entity ID:</strong> {log.entity_id}
                  </span>
                  {log.ip_address !== 'N/A' && (
                    <span className="meta-item">
                      <strong>IP:</strong> {log.ip_address}
                    </span>
                  )}
                  {log.action_category && (
                    <span className="meta-item">
                      <strong>Category:</strong> {log.action_category}
                    </span>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>

        {/* Pagination */}
        {pagination.total > pagination.pageSize && (
          <div className="pagination">
            <button
              onClick={() => setPagination(prev => ({ ...prev, page: Math.max(1, prev.page - 1) }))}
              disabled={pagination.page === 1}
              className="page-button"
            >
              ← Previous
            </button>
            <span className="page-info">
              Page {pagination.page} of {Math.ceil(pagination.total / pagination.pageSize)}
            </span>
            <button
              onClick={() => setPagination(prev => ({ ...prev, page: prev.page + 1 }))}
              disabled={pagination.page >= Math.ceil(pagination.total / pagination.pageSize)}
              className="page-button"
            >
              Next →
            </button>
          </div>
        )}
      </div>
    </div>
  );
};

export default AuditLogs;
