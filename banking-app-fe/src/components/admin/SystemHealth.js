import React, { useState, useEffect } from 'react';
import { useWebSocket } from '../../contexts/WebSocketContext';
import { api } from '../../api/client';
import './SystemHealth.css';

const SystemHealth = () => {
  const { isConnected, messages } = useWebSocket();
  const [healthData, setHealthData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [wsStats, setWsStats] = useState({
    messagesReceived: 0,
    lastMessage: null,
    connectionUptime: 0
  });
  const [connectionHistory, setConnectionHistory] = useState([]);

  // Track WebSocket stats
  useEffect(() => {
    setWsStats(prev => ({
      ...prev,
      messagesReceived: messages.length,
      lastMessage: messages[messages.length - 1] || null
    }));
  }, [messages]);

  // Track connection uptime
  useEffect(() => {
    let interval;
    let startTime = Date.now();

    if (isConnected) {
      interval = setInterval(() => {
        setWsStats(prev => ({
          ...prev,
          connectionUptime: Math.floor((Date.now() - startTime) / 1000)
        }));
      }, 1000);
    } else {
      startTime = Date.now();
      setWsStats(prev => ({ ...prev, connectionUptime: 0 }));
    }

    return () => {
      if (interval) clearInterval(interval);
    };
  }, [isConnected]);

  // Record connection events
  useEffect(() => {
    const event = {
      timestamp: new Date().toISOString(),
      status: isConnected ? 'connected' : 'disconnected',
      event: isConnected ? 'Connection established' : 'Connection lost'
    };

    setConnectionHistory(prev => [event, ...prev.slice(0, 19)]); // Keep last 20 events
  }, [isConnected]);

  // Fetch system health from enhanced endpoint
  const fetchHealth = async () => {
    try {
      setLoading(true);
      const response = await api.admin.getEnhancedSystemHealth();

      // Enhanced health response format
      const healthInfo = response.data;

      setHealthData({
        status: healthInfo.status,
        uptime: healthInfo.uptime_seconds || 0,
        version: healthInfo.version || 'N/A',
        timestamp: healthInfo.timestamp,

        // Components health
        components: healthInfo.components || [],

        // Metrics
        metrics: healthInfo.metrics || {},

        // Database info
        database: {
          status: healthInfo.database?.status || 'unknown',
          connections: healthInfo.database?.active_connections || 0,
          response_time: healthInfo.database?.response_time_ms || 0,
          pool_size: healthInfo.database?.pool_size || 0,
          idle_connections: healthInfo.database?.idle_connections || 0
        },

        // Services status
        services: healthInfo.components?.reduce((acc, comp) => {
          acc[comp.name] = comp.status;
          return acc;
        }, {}) || {}
      });
    } catch (error) {
      console.error('Error fetching health:', error);
      setHealthData({
        status: 'error',
        error: error.message,
        timestamp: new Date().toISOString(),
        uptime: 0,
        version: 'N/A'
      });
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchHealth();
    const interval = setInterval(fetchHealth, 30000); // Refresh every 30 seconds
    return () => clearInterval(interval);
  }, []);

  const formatUptime = (seconds) => {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    if (hours > 0) {
      return `${hours}h ${minutes}m ${secs}s`;
    } else if (minutes > 0) {
      return `${minutes}m ${secs}s`;
    } else {
      return `${secs}s`;
    }
  };

  const getStatusColor = (status) => {
    switch (status) {
      case 'healthy':
      case 'connected':
        return 'status-healthy';
      case 'degraded':
        return 'status-warning';
      case 'unhealthy':
      case 'disconnected':
      case 'error':
        return 'status-error';
      default:
        return 'status-unknown';
    }
  };

  if (loading && !healthData) {
    return (
      <div className="system-health-container">
        <div className="health-loading">
          <div className="spinner"></div>
          <p>Loading system health...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="system-health-container">
      <div className="health-header">
        <h1>System Health Monitor</h1>
        <button onClick={fetchHealth} className="refresh-button">
          🔄 Refresh
        </button>
      </div>

      {/* Overall System Status */}
      <div className="health-section">
        <h2>Overall System Status</h2>
        <div className="status-cards">
          <div className={`status-card ${getStatusColor(healthData?.status || 'unknown')}`}>
            <div className="status-icon">
              {healthData?.status === 'healthy' ? '✅' : healthData?.status === 'error' ? '❌' : '⚠️'}
            </div>
            <div className="status-info">
              <div className="status-label">System Status</div>
              <div className="status-value">{healthData?.status || 'Unknown'}</div>
            </div>
          </div>

          <div className={`status-card ${getStatusColor(isConnected ? 'connected' : 'disconnected')}`}>
            <div className="status-icon">
              {isConnected ? '🟢' : '🔴'}
            </div>
            <div className="status-info">
              <div className="status-label">WebSocket</div>
              <div className="status-value">{isConnected ? 'Connected' : 'Disconnected'}</div>
            </div>
          </div>

          <div className="status-card">
            <div className="status-icon">⏱️</div>
            <div className="status-info">
              <div className="status-label">Uptime</div>
              <div className="status-value">{formatUptime(healthData?.uptime || 0)}</div>
            </div>
          </div>

          <div className="status-card">
            <div className="status-icon">📊</div>
            <div className="status-info">
              <div className="status-label">Version</div>
              <div className="status-value">{healthData?.version || 'N/A'}</div>
            </div>
          </div>
        </div>
      </div>

      {/* WebSocket Statistics */}
      <div className="health-section">
        <h2>WebSocket Statistics</h2>
        <div className="ws-stats-grid">
          <div className="stat-item">
            <div className="stat-label">Connection Status</div>
            <div className={`stat-value ${isConnected ? 'connected' : 'disconnected'}`}>
              {isConnected ? 'Connected' : 'Disconnected'}
            </div>
          </div>

          <div className="stat-item">
            <div className="stat-label">Connection Uptime</div>
            <div className="stat-value">{formatUptime(wsStats.connectionUptime)}</div>
          </div>

          <div className="stat-item">
            <div className="stat-label">Messages Received</div>
            <div className="stat-value">{wsStats.messagesReceived}</div>
          </div>

          <div className="stat-item">
            <div className="stat-label">Last Message Type</div>
            <div className="stat-value">{wsStats.lastMessage?.type || 'None'}</div>
          </div>
        </div>

        {wsStats.lastMessage && (
          <div className="last-message-preview">
            <h3>Last Message Received</h3>
            <pre>{JSON.stringify(wsStats.lastMessage, null, 2)}</pre>
          </div>
        )}
      </div>

      {/* Connection History */}
      <div className="health-section">
        <h2>Connection History</h2>
        <div className="connection-history">
          <table className="history-table">
            <thead>
              <tr>
                <th>Timestamp</th>
                <th>Status</th>
                <th>Event</th>
              </tr>
            </thead>
            <tbody>
              {connectionHistory.map((event, index) => (
                <tr key={index}>
                  <td>{new Date(event.timestamp).toLocaleString()}</td>
                  <td>
                    <span className={`status-badge ${getStatusColor(event.status)}`}>
                      {event.status}
                    </span>
                  </td>
                  <td>{event.event}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* Service Health */}
      {healthData?.services && (
        <div className="health-section">
          <h2>Service Health</h2>
          <div className="services-grid">
            {Object.entries(healthData.services).map(([service, status]) => (
              <div key={service} className={`service-card ${getStatusColor(status)}`}>
                <div className="service-name">{service}</div>
                <div className="service-status">{status}</div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Database Status */}
      {healthData?.database && (
        <div className="health-section">
          <h2>Database Status</h2>
          <div className="database-info">
            <div className="db-stat">
              <span className="db-label">Status:</span>
              <span className={`db-value ${getStatusColor(healthData.database.status)}`}>
                {healthData.database.status}
              </span>
            </div>
            <div className="db-stat">
              <span className="db-label">Connections:</span>
              <span className="db-value">{healthData.database.connections || 'N/A'}</span>
            </div>
            <div className="db-stat">
              <span className="db-label">Response Time:</span>
              <span className="db-value">{healthData.database.response_time || 'N/A'}ms</span>
            </div>
          </div>
        </div>
      )}

      {/* Recent Messages */}
      <div className="health-section">
        <h2>Recent WebSocket Messages ({messages.length})</h2>
        <div className="recent-messages">
          {messages.slice(-10).reverse().map((msg, index) => (
            <div key={index} className="message-item">
              <span className="message-type">{msg.type}</span>
              <span className="message-time">{new Date().toLocaleTimeString()}</span>
              {msg.message && <span className="message-content">{msg.message}</span>}
            </div>
          ))}
        </div>
      </div>

      {/* System Information */}
      {healthData && (
        <div className="health-section">
          <h2>System Information</h2>
          <div className="system-info">
            <pre>{JSON.stringify(healthData, null, 2)}</pre>
          </div>
        </div>
      )}
    </div>
  );
};

export default SystemHealth;
