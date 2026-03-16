// Banking System Frontend API
// Complete TypeScript client for backend integration

// ============================================================================
// Main Exports
// ============================================================================

// API Client
export { BankingApiClient, apiClient } from './api-client';
export {
  auth,
  users,
  roles,
  permissions,
  accounts,
  transactions,
  stats,
  auditLogs,
} from './api-client';

// WebSocket Client
export {
  BankingWebSocketClient,
  wsClient,
  connectWebSocket,
  createWebSocketClient,
} from './websocket-client';

// React Hooks
export {
  useAuth,
  useUsers,
  useUser,
  useRoles,
  usePermissions,
  useAccounts,
  useTransactions,
  useStatistics,
  useAuditLogs,
  useWebSocket,
  useWebSocketMessages,
} from './react-hooks';

// Types
export type * from './types';
export type { ApiClientConfig } from './api-client';
export type {
  WebSocketClientConfig,
  MessageHandler,
  ErrorHandler,
  ConnectionHandler,
  WebSocketEventHandlers,
} from './websocket-client';
export type { AuthState, WebSocketState } from './react-hooks';
