// Banking System WebSocket Client
// Real-time updates with automatic reconnection

import type {
  WsIncomingMessage,
  WsOutgoingMessage,
  WsNotificationMessage,
  WsTransactionUpdateMessage,
  WsAccountUpdateMessage,
  WsStatsUpdateMessage,
  WsStockUpdateMessage,
} from './types';

// ============================================================================
// WebSocket Client Configuration
// ============================================================================

export interface WebSocketClientConfig {
  url?: string;
  tokenKey?: string;
  reconnect?: boolean;
  reconnectDelay?: number;
  maxReconnectDelay?: number;
  reconnectAttempts?: number;
  debug?: boolean;
}

const DEFAULT_WS_CONFIG: Required<WebSocketClientConfig> = {
  url: 'ws://localhost:8080/api/v1/ws',
  tokenKey: 'banking_auth_token',
  reconnect: true,
  reconnectDelay: 1000,
  maxReconnectDelay: 30000,
  reconnectAttempts: -1, // -1 = infinite
  debug: false,
};

// ============================================================================
// Event Handler Types
// ============================================================================

export type MessageHandler = (message: WsIncomingMessage) => void;
export type ErrorHandler = (error: Event | Error) => void;
export type ConnectionHandler = (connected: boolean) => void;

export interface WebSocketEventHandlers {
  onMessage?: MessageHandler;
  onNotification?: (msg: WsNotificationMessage) => void;
  onTransactionUpdate?: (msg: WsTransactionUpdateMessage) => void;
  onAccountUpdate?: (msg: WsAccountUpdateMessage) => void;
  onStatsUpdate?: (msg: WsStatsUpdateMessage) => void;
  onStockUpdate?: (msg: WsStockUpdateMessage) => void;
  onError?: ErrorHandler;
  onConnectionChange?: ConnectionHandler;
}

// ============================================================================
// WebSocket Client Class
// ============================================================================

export class BankingWebSocketClient {
  private config: Required<WebSocketClientConfig>;
  private ws: WebSocket | null = null;
  private reconnectTimeout: NodeJS.Timeout | null = null;
  private reconnectCount = 0;
  private currentReconnectDelay: number;
  private subscribedTopics: Set<string> = new Set();
  private handlers: WebSocketEventHandlers = {};
  private isIntentionallyClosed = false;

  constructor(config?: WebSocketClientConfig) {
    this.config = { ...DEFAULT_WS_CONFIG, ...config };
    this.currentReconnectDelay = this.config.reconnectDelay;
  }

  // ========================================================================
  // Connection Management
  // ========================================================================

  /**
   * Connect to WebSocket server
   */
  connect(): void {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.log('Already connected');
      return;
    }

    this.isIntentionallyClosed = false;

    // Get authentication token
    const token = localStorage.getItem(this.config.tokenKey);
    if (!token) {
      this.logError('No authentication token found');
      return;
    }

    // Build WebSocket URL with token
    const url = `${this.config.url}?token=${encodeURIComponent(token)}`;

    try {
      this.log('Connecting to WebSocket...');
      this.ws = new WebSocket(url);

      this.ws.onopen = this.handleOpen.bind(this);
      this.ws.onmessage = this.handleMessage.bind(this);
      this.ws.onerror = this.handleError.bind(this);
      this.ws.onclose = this.handleClose.bind(this);
    } catch (error) {
      this.logError('Failed to create WebSocket', error);
      this.scheduleReconnect();
    }
  }

  /**
   * Disconnect from WebSocket server
   */
  disconnect(): void {
    this.isIntentionallyClosed = true;
    this.clearReconnectTimeout();

    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }

    this.subscribedTopics.clear();
    this.handlers.onConnectionChange?.(false);
  }

  /**
   * Check if connected
   */
  isConnected(): boolean {
    return this.ws !== null && this.ws.readyState === WebSocket.OPEN;
  }

  // ========================================================================
  // Event Handlers
  // ========================================================================

  /**
   * Register event handlers
   */
  on(handlers: WebSocketEventHandlers): void {
    this.handlers = { ...this.handlers, ...handlers };
  }

  /**
   * Remove event handlers
   */
  off(): void {
    this.handlers = {};
  }

  // ========================================================================
  // Topic Subscription
  // ========================================================================

  /**
   * Subscribe to topics
   */
  subscribe(topics: string | string[]): void {
    const topicArray = Array.isArray(topics) ? topics : [topics];

    topicArray.forEach((topic) => this.subscribedTopics.add(topic));

    if (this.isConnected()) {
      this.send({
        type: 'subscribe',
        topics: topicArray,
      });
    }
  }

  /**
   * Unsubscribe from topics
   */
  unsubscribe(topics: string | string[]): void {
    const topicArray = Array.isArray(topics) ? topics : [topics];

    topicArray.forEach((topic) => this.subscribedTopics.delete(topic));

    if (this.isConnected()) {
      this.send({
        type: 'unsubscribe',
        topics: topicArray,
      });
    }
  }

  /**
   * Get currently subscribed topics
   */
  getSubscriptions(): string[] {
    return Array.from(this.subscribedTopics);
  }

  // ========================================================================
  // Message Sending
  // ========================================================================

  /**
   * Send message to server
   */
  send(message: WsOutgoingMessage): void {
    if (!this.isConnected()) {
      this.logError('Cannot send message: not connected');
      return;
    }

    try {
      this.ws!.send(JSON.stringify(message));
      this.log('Sent message:', message);
    } catch (error) {
      this.logError('Failed to send message', error);
    }
  }

  /**
   * Send ping to keep connection alive
   */
  ping(): void {
    this.send({ type: 'ping' });
  }

  // ========================================================================
  // Private Methods - Event Handlers
  // ========================================================================

  private handleOpen(event: Event): void {
    this.log('WebSocket connected');
    this.reconnectCount = 0;
    this.currentReconnectDelay = this.config.reconnectDelay;
    this.handlers.onConnectionChange?.(true);

    // Resubscribe to topics
    if (this.subscribedTopics.size > 0) {
      this.send({
        type: 'subscribe',
        topics: Array.from(this.subscribedTopics),
      });
    }
  }

  private handleMessage(event: MessageEvent): void {
    try {
      const message: WsIncomingMessage = JSON.parse(event.data);
      this.log('Received message:', message);

      // Call general message handler
      this.handlers.onMessage?.(message);

      // Call specific handlers based on message type
      switch (message.type) {
        case 'notification':
          this.handlers.onNotification?.(message);
          break;
        case 'transaction_update':
          this.handlers.onTransactionUpdate?.(message);
          break;
        case 'account_update':
          this.handlers.onAccountUpdate?.(message);
          break;
        case 'stats_update':
          this.handlers.onStatsUpdate?.(message);
          break;
        case 'stock_update':
          this.handlers.onStockUpdate?.(message);
          break;
        case 'error':
          this.logError('Server error:', message.message);
          break;
      }
    } catch (error) {
      this.logError('Failed to parse message', error);
    }
  }

  private handleError(event: Event): void {
    this.logError('WebSocket error', event);
    this.handlers.onError?.(event);
  }

  private handleClose(event: CloseEvent): void {
    this.log('WebSocket closed', event.code, event.reason);
    this.ws = null;
    this.handlers.onConnectionChange?.(false);

    if (!this.isIntentionallyClosed && this.config.reconnect) {
      this.scheduleReconnect();
    }
  }

  // ========================================================================
  // Private Methods - Reconnection
  // ========================================================================

  private scheduleReconnect(): void {
    if (
      this.config.reconnectAttempts !== -1 &&
      this.reconnectCount >= this.config.reconnectAttempts
    ) {
      this.logError('Max reconnect attempts reached');
      return;
    }

    this.clearReconnectTimeout();

    this.log(`Reconnecting in ${this.currentReconnectDelay}ms...`);

    this.reconnectTimeout = setTimeout(() => {
      this.reconnectCount++;
      this.log(`Reconnect attempt ${this.reconnectCount}`);
      this.connect();

      // Exponential backoff
      this.currentReconnectDelay = Math.min(
        this.currentReconnectDelay * 2,
        this.config.maxReconnectDelay
      );
    }, this.currentReconnectDelay);
  }

  private clearReconnectTimeout(): void {
    if (this.reconnectTimeout) {
      clearTimeout(this.reconnectTimeout);
      this.reconnectTimeout = null;
    }
  }

  // ========================================================================
  // Private Methods - Logging
  // ========================================================================

  private log(...args: any[]): void {
    if (this.config.debug) {
      console.log('[WebSocket]', ...args);
    }
  }

  private logError(...args: any[]): void {
    console.error('[WebSocket]', ...args);
  }
}

// ============================================================================
// Default Export - Singleton Instance
// ============================================================================

export const wsClient = new BankingWebSocketClient();

// ============================================================================
// Convenience Functions
// ============================================================================

/**
 * Initialize WebSocket connection with default configuration
 */
export function connectWebSocket(
  config?: WebSocketClientConfig
): BankingWebSocketClient {
  const client = new BankingWebSocketClient(config);
  client.connect();
  return client;
}

/**
 * Create a WebSocket client with event handlers
 */
export function createWebSocketClient(
  handlers: WebSocketEventHandlers,
  config?: WebSocketClientConfig
): BankingWebSocketClient {
  const client = new BankingWebSocketClient(config);
  client.on(handlers);
  client.connect();
  return client;
}
