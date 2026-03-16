import React, { createContext, useContext, useEffect, useRef, useState, useCallback } from 'react';
import { useAuth } from './AuthContext';

const WebSocketContext = createContext();

export const useWebSocket = () => useContext(WebSocketContext);

export const WebSocketProvider = ({ children }) => {
  const { isAuthenticated } = useAuth();
  const [isConnected, setIsConnected] = useState(false);
  const [isReconnecting, setIsReconnecting] = useState(false);
  const [messages, setMessages] = useState([]);
  const [notifications, setNotifications] = useState([]);
  const [stats, setStats] = useState({
    messagesSent: 0,
    messagesReceived: 0,
    connectionTime: null,
    lastActivity: null,
    pingCount: 0,
    pongCount: 0,
    averageLatency: null,
  });
  const ws = useRef(null);
  const reconnectTimeoutRef = useRef(null);
  const reconnectAttemptsRef = useRef(0);
  const maxReconnectAttempts = 10;
  const connectionStatusTimeoutRef = useRef(null);
  const lastConnectionNotificationRef = useRef(null);
  const heartbeatIntervalRef = useRef(null);
  const lastPongRef = useRef(Date.now());
  const pingTimesRef = useRef([]);

  const addNotification = useCallback((message, level = 'info', debounceKey = null) => {
    // Debounce connection status notifications
    if (debounceKey) {
      const now = Date.now();
      if (lastConnectionNotificationRef.current &&
          lastConnectionNotificationRef.current.key === debounceKey &&
          now - lastConnectionNotificationRef.current.time < 5000) { // 5 second debounce
        return;
      }
      lastConnectionNotificationRef.current = { key: debounceKey, time: now };
    }

    const notification = {
      id: Date.now(),
      message,
      level,
      timestamp: new Date(),
    };
    setNotifications(prev => [notification, ...prev.slice(0, 9)]); // Keep last 10 notifications
  }, []);

  const handleMessage = useCallback((data) => {
    setMessages(prev => [...prev, data]);

    switch (data.type) {
      case 'connected':
        console.log('WebSocket connected:', data.message);
        break;
      case 'echo':
        console.log('Echo response:', data.message);
        break;
      case 'notification':
        addNotification(data.message, data.level || 'info');
        break;
      case 'transaction_update':
        addNotification(`New transaction: ${data.description}`, 'info');
        break;
      case 'account_update':
        addNotification(`Account updated: ${data.account_type}`, 'info');
        break;
      case 'stats_update':
        addNotification('System statistics updated', 'info');
        break;
      case 'stock_update':
        // Stock updates are handled by the StockMarket component
        console.log('Stock update:', data.symbol, data.price);
        break;
      default:
        console.log('Unknown message type:', data.type, data);
    }
  }, [addNotification]);

  const connectWebSocket = useCallback(() => {
    console.log('[WebSocket] connectWebSocket called, isAuthenticated:', isAuthenticated);

    // Don't attempt to connect if not authenticated
    if (!isAuthenticated) {
      console.log('[WebSocket] Not authenticated, skipping connection');
      return;
    }

    // WebSocket endpoint is now implemented in backend
    // Use the ingress path /ws which routes to backend /api/v1/ws
    try {
      const token = localStorage.getItem('access_token');
      if (!token) {
        console.warn('[WebSocket] No access token found for WebSocket connection');
        return;
      }

      const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
      const host = window.location.host;
      const baseWsUrl = process.env.REACT_APP_WS_URL || `${protocol}//${host}/api/v1/ws`;
      const wsUrl = `${baseWsUrl}?token=${encodeURIComponent(token)}`;
      console.log('[WebSocket] Connecting to WebSocket:', baseWsUrl);
      console.log('[WebSocket] Full WebSocket URL:', wsUrl.substring(0, wsUrl.indexOf('?token=')) + '?token=***');
      ws.current = new WebSocket(wsUrl);

      ws.current.onopen = () => {
        console.log('[WebSocket] ✓ WebSocket connection established successfully');
        const now = Date.now();
        setIsConnected(true);
        setIsReconnecting(false);
        const attempts = reconnectAttemptsRef.current;
        reconnectAttemptsRef.current = 0;
        lastPongRef.current = now;
        setStats(prev => ({
          ...prev,
          connectionTime: now,
          lastActivity: now,
        }));
        startHeartbeat();
        // Only show connection success after a disconnection
        if (attempts > 0) {
          addNotification('Reconnected to real-time updates', 'success', 'connection_success');
        }
      };

      ws.current.onmessage = (event) => {
        try {
          const data = JSON.parse(event.data);
          const now = Date.now();

          // Handle pong responses for heartbeat
          if (data.type === 'pong') {
            const latency = now - lastPongRef.current;
            lastPongRef.current = now;
            pingTimesRef.current.push(latency);
            if (pingTimesRef.current.length > 10) {
              pingTimesRef.current.shift();
            }
            const avgLatency = pingTimesRef.current.reduce((a, b) => a + b, 0) / pingTimesRef.current.length;
            setStats(prev => ({
              ...prev,
              pongCount: prev.pongCount + 1,
              lastActivity: now,
              averageLatency: Math.round(avgLatency),
            }));
            return; // Don't process pong as a regular message
          }

          // Update stats for received messages
          setStats(prev => ({
            ...prev,
            messagesReceived: prev.messagesReceived + 1,
            lastActivity: now,
          }));

          handleMessage(data);
        } catch (error) {
          console.error('Error parsing WebSocket message:', error);
        }
      };

      ws.current.onclose = (event) => {
        console.log('[WebSocket] ✗ WebSocket disconnected. Code:', event.code, 'Reason:', event.reason, 'Was clean:', event.wasClean);
        setIsConnected(false);
        // Check if still authenticated before attempting reconnect
        const token = localStorage.getItem('access_token');
        if (!event.wasClean && token) {
          // Debounce disconnection notifications
          addNotification('Disconnected from real-time updates, attempting to reconnect...', 'warning', 'connection_disconnect');
          reconnectWebSocket();
        } else if (!token) {
          // Clear any pending notifications when logging out
          if (connectionStatusTimeoutRef.current) {
            clearTimeout(connectionStatusTimeoutRef.current);
          }
        }
      };

      ws.current.onerror = (error) => {
        console.error('[WebSocket] ✗ WebSocket error occurred:', error);
        console.error('[WebSocket] Error details:', {
          type: error.type,
          target: error.target?.url,
          readyState: error.target?.readyState
        });
        setIsConnected(false);
        // Check if still authenticated before attempting reconnect
        const token = localStorage.getItem('access_token');
        if (token) {
          // Debounce error notifications
          addNotification('Connection issue detected, attempting to reconnect...', 'warning', 'connection_error');
          reconnectWebSocket();
        }
      };
    } catch (error) {
      console.error('[WebSocket] Failed to connect WebSocket:', error);
      const token = localStorage.getItem('access_token');
      if (token) {
        reconnectWebSocket();
      }
    }
  }, [isAuthenticated, handleMessage, addNotification]); 

  const reconnectWebSocket = useCallback(() => {
    if (reconnectAttemptsRef.current >= maxReconnectAttempts) {
      console.log('Max reconnection attempts reached');
      setIsReconnecting(false);
      addNotification('Failed to reconnect to real-time updates', 'error');
      return;
    }

    setIsReconnecting(true);
    reconnectAttemptsRef.current += 1;

    const delay = Math.min(1000 * Math.pow(2, reconnectAttemptsRef.current - 1), 30000); // Exponential backoff, max 30s

    reconnectTimeoutRef.current = setTimeout(() => {
      console.log(`Attempting to reconnect WebSocket (attempt ${reconnectAttemptsRef.current})`);
      connectWebSocket();
    }, delay);
  }, [connectWebSocket, addNotification]);

  const startHeartbeat = useCallback(() => {
    if (heartbeatIntervalRef.current) {
      clearInterval(heartbeatIntervalRef.current);
    }

    heartbeatIntervalRef.current = setInterval(() => {
      if (ws.current && ws.current.readyState === WebSocket.OPEN) {
        // Send ping
        ws.current.send(JSON.stringify({ type: 'ping' }));
        lastPongRef.current = Date.now();
        setStats(prev => ({
          ...prev,
          pingCount: prev.pingCount + 1,
          lastActivity: Date.now(),
        }));

        // Check for pong response after 20 seconds
        setTimeout(() => {
          if (Date.now() - lastPongRef.current > 20000) {
            console.log('Heartbeat timeout - connection may be stale');
            if (ws.current) {
              ws.current.close();
            }
          }
        }, 20000);
      }
    }, 60000); // Ping every 60 seconds
  }, []);

  const stopHeartbeat = () => {
    if (heartbeatIntervalRef.current) {
      clearInterval(heartbeatIntervalRef.current);
      heartbeatIntervalRef.current = null;
    }
  };

  const disconnectWebSocket = () => {
    stopHeartbeat();
    if (reconnectTimeoutRef.current) {
      clearTimeout(reconnectTimeoutRef.current);
      reconnectTimeoutRef.current = null;
    }
    if (connectionStatusTimeoutRef.current) {
      clearTimeout(connectionStatusTimeoutRef.current);
      connectionStatusTimeoutRef.current = null;
    }
    if (ws.current) {
      ws.current.close();
      ws.current = null;
    }
    setIsConnected(false);
    setIsReconnecting(false);
    reconnectAttemptsRef.current = 0;
    lastConnectionNotificationRef.current = null;
  };

  useEffect(() => {
    if (isAuthenticated) {
      reconnectAttemptsRef.current = 0;
      connectWebSocket();
    } else {
      disconnectWebSocket();
    }

    return () => {
      disconnectWebSocket();
    };
  }, [isAuthenticated, connectWebSocket]);

  const sendMessage = (message) => {
    if (ws.current && ws.current.readyState === WebSocket.OPEN) {
      ws.current.send(JSON.stringify(message));
      setStats(prev => ({
        ...prev,
        messagesSent: prev.messagesSent + 1,
        lastActivity: Date.now(),
      }));
    } else {
      console.warn('WebSocket is not connected');
    }
  };

  const clearNotifications = () => {
    setNotifications([]);
  };

  const value = {
    isConnected,
    isReconnecting,
    messages,
    notifications,
    stats,
    sendMessage,
    clearNotifications,
  };

  return (
    <WebSocketContext.Provider value={value}>
      {children}
    </WebSocketContext.Provider>
  );
};
