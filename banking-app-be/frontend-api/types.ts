// TypeScript types for Banking System API

// ============================================================================
// Authentication Types
// ============================================================================

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  phone?: string;
}

export interface AuthResponse {
  success: boolean;
  data: {
    token: string;
    user: User;
  } | null;
  message: string;
}

// ============================================================================
// User Types
// ============================================================================

export interface User {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  phone?: string;
  date_of_birth?: string;
  address?: string;
  is_active: boolean;
  is_verified: boolean;
  role: string;
  created_at: string;
  updated_at: string;
}

export interface UserWithRoles extends User {
  roles: RoleWithPermissions[];
}

export interface UpdateUserRequest {
  first_name?: string;
  last_name?: string;
  phone?: string;
  address?: string;
  is_active?: boolean;
  is_verified?: boolean;
}

// ============================================================================
// Pagination Types
// ============================================================================

export interface PaginationParams {
  page?: number;
  page_size?: number;
  search?: string;
}

export interface PaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  page_size: number;
  total_pages: number;
}

// ============================================================================
// Role & Permission Types
// ============================================================================

export interface Role {
  id: string;
  name: string;
  description?: string;
  is_system_role: boolean;
  created_at: string;
  updated_at: string;
}

export interface Permission {
  id: string;
  name: string;
  resource: string;
  action: string;
  description?: string;
  created_at: string;
}

export interface RoleWithPermissions {
  id: string;
  name: string;
  description?: string;
  is_system_role: boolean;
  permissions: Permission[];
}

export interface AssignRoleRequest {
  user_id: string;
  role_id: string;
}

export interface RemoveRoleRequest {
  user_id: string;
  role_id: string;
}

// ============================================================================
// Account Types
// ============================================================================

export interface Account {
  id: string;
  user_id: string;
  account_number: string;
  account_type: string;
  currency: string;
  balance: string;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface CreateAccountRequest {
  account_type: string;
  currency: string;
  initial_balance?: string;
}

export interface UpdateAccountRequest {
  account_type?: string;
  is_active?: boolean;
}

// ============================================================================
// Transaction Types
// ============================================================================

export interface Transaction {
  id: string;
  from_account_id?: string;
  to_account_id?: string;
  amount: string;
  currency: string;
  transaction_type: string;
  description?: string;
  status: string;
  reference_number?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateTransactionRequest {
  from_account_id?: string;
  to_account_id?: string;
  amount: string;
  currency: string;
  transaction_type: string;
  description?: string;
}

// ============================================================================
// Audit Log Types
// ============================================================================

export interface AuditLog {
  id: string;
  user_id?: string;
  action: string;
  resource_type: string;
  resource_id?: string;
  old_values?: Record<string, any>;
  new_values?: Record<string, any>;
  ip_address?: string;
  user_agent?: string;
  created_at: string;
}

// ============================================================================
// Statistics Types
// ============================================================================

export interface SystemStatistics {
  totalUsers: number;
  activeUsers: number;
  verifiedUsers: number;
  totalAccounts: number;
  activeAccounts: number;
  totalTransactions: number;
  todaysTransactions: number;
  totalBalance: string;
}

export interface SystemHealth {
  database: string;
  totalConnections: number;
  activeConnections: number;
  systemUptime: number;
  version: string;
  timestamp: number;
}

// ============================================================================
// WebSocket Types
// ============================================================================

export type WsMessageType =
  | 'ping'
  | 'pong'
  | 'subscribe'
  | 'unsubscribe'
  | 'connected'
  | 'error'
  | 'notification'
  | 'transaction_update'
  | 'account_update'
  | 'stats_update'
  | 'stock_update';

export interface WsMessage {
  type: WsMessageType;
}

export interface WsPingMessage extends WsMessage {
  type: 'ping';
}

export interface WsPongMessage extends WsMessage {
  type: 'pong';
}

export interface WsSubscribeMessage extends WsMessage {
  type: 'subscribe';
  topics: string[];
}

export interface WsUnsubscribeMessage extends WsMessage {
  type: 'unsubscribe';
  topics: string[];
}

export interface WsConnectedMessage extends WsMessage {
  type: 'connected';
  message: string;
}

export interface WsErrorMessage extends WsMessage {
  type: 'error';
  message: string;
}

export interface WsNotificationMessage extends WsMessage {
  type: 'notification';
  message: string;
  level: string;
  topic?: string;
  user_id?: string;
}

export interface WsTransactionUpdateMessage extends WsMessage {
  type: 'transaction_update';
  description: string;
  amount: string;
  topic?: string;
  user_id?: string;
}

export interface WsAccountUpdateMessage extends WsMessage {
  type: 'account_update';
  account_type: string;
  topic?: string;
  user_id?: string;
}

export interface WsStatsUpdateMessage extends WsMessage {
  type: 'stats_update';
  data: SystemStatistics;
  topic?: string;
}

export interface WsStockUpdateMessage extends WsMessage {
  type: 'stock_update';
  symbol: string;
  price: number;
  change: number;
  change_percent: number;
  volume: number;
  timestamp: number;
  topic?: string;
}

export type WsIncomingMessage =
  | WsPongMessage
  | WsConnectedMessage
  | WsErrorMessage
  | WsNotificationMessage
  | WsTransactionUpdateMessage
  | WsAccountUpdateMessage
  | WsStatsUpdateMessage
  | WsStockUpdateMessage;

export type WsOutgoingMessage =
  | WsPingMessage
  | WsSubscribeMessage
  | WsUnsubscribeMessage;

// ============================================================================
// API Error Types
// ============================================================================

export interface ApiError {
  success: false;
  message: string;
  status?: number;
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  message?: string;
}
