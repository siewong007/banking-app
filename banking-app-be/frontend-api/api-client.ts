// Banking System API Client
// Complete TypeScript client for all backend endpoints

import type {
  LoginRequest,
  RegisterRequest,
  AuthResponse,
  User,
  UserWithRoles,
  UpdateUserRequest,
  PaginationParams,
  PaginatedResponse,
  Role,
  Permission,
  RoleWithPermissions,
  AssignRoleRequest,
  RemoveRoleRequest,
  Account,
  CreateAccountRequest,
  UpdateAccountRequest,
  Transaction,
  CreateTransactionRequest,
  AuditLog,
  SystemStatistics,
  SystemHealth,
  ApiError,
} from './types';

// ============================================================================
// Configuration
// ============================================================================

export interface ApiClientConfig {
  baseUrl?: string;
  wsUrl?: string;
  tokenKey?: string;
  onTokenExpired?: () => void;
  onUnauthorized?: () => void;
}

const DEFAULT_CONFIG: Required<ApiClientConfig> = {
  baseUrl: 'http://localhost:8080/api/v1',
  wsUrl: 'ws://localhost:8080/api/v1',
  tokenKey: 'banking_auth_token',
  onTokenExpired: () => console.warn('Token expired'),
  onUnauthorized: () => console.warn('Unauthorized'),
};

// ============================================================================
// API Client Class
// ============================================================================

export class BankingApiClient {
  private config: Required<ApiClientConfig>;

  constructor(config?: ApiClientConfig) {
    this.config = { ...DEFAULT_CONFIG, ...config };
  }

  // ========================================================================
  // Private Helper Methods
  // ========================================================================

  private getToken(): string | null {
    return localStorage.getItem(this.config.tokenKey);
  }

  private setToken(token: string): void {
    localStorage.setItem(this.config.tokenKey, token);
  }

  private removeToken(): void {
    localStorage.removeItem(this.config.tokenKey);
  }

  private getHeaders(includeAuth = true): HeadersInit {
    const headers: HeadersInit = {
      'Content-Type': 'application/json',
    };

    if (includeAuth) {
      const token = this.getToken();
      if (token) {
        headers['Authorization'] = `Bearer ${token}`;
      }
    }

    return headers;
  }

  private async handleResponse<T>(response: Response): Promise<T> {
    if (response.status === 401) {
      this.config.onUnauthorized();
      throw new Error('Unauthorized - Please login again');
    }

    if (!response.ok) {
      const error = await response.json().catch(() => ({
        success: false,
        message: `HTTP ${response.status}: ${response.statusText}`,
      }));
      throw new Error(error.message || 'Request failed');
    }

    return response.json();
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {},
    includeAuth = true
  ): Promise<T> {
    const url = `${this.config.baseUrl}${endpoint}`;
    const headers = this.getHeaders(includeAuth);

    const response = await fetch(url, {
      ...options,
      headers: {
        ...headers,
        ...(options.headers || {}),
      },
    });

    return this.handleResponse<T>(response);
  }

  // ========================================================================
  // Authentication Methods
  // ========================================================================

  auth = {
    /**
     * Login with email and password
     */
    login: async (credentials: LoginRequest): Promise<User> => {
      const response = await this.request<AuthResponse>(
        '/auth/login',
        {
          method: 'POST',
          body: JSON.stringify(credentials),
        },
        false
      );

      if (response.success && response.data) {
        this.setToken(response.data.token);
        return response.data.user;
      }

      throw new Error(response.message || 'Login failed');
    },

    /**
     * Register a new user
     */
    register: async (userData: RegisterRequest): Promise<User> => {
      const response = await this.request<AuthResponse>(
        '/auth/register',
        {
          method: 'POST',
          body: JSON.stringify(userData),
        },
        false
      );

      if (response.success && response.data) {
        this.setToken(response.data.token);
        return response.data.user;
      }

      throw new Error(response.message || 'Registration failed');
    },

    /**
     * Logout and invalidate tokens
     */
    logout: async (): Promise<void> => {
      try {
        await this.request<AuthResponse>('/auth/logout', {
          method: 'POST',
        });
      } finally {
        this.removeToken();
      }
    },

    /**
     * Get current authentication status
     */
    isAuthenticated: (): boolean => {
      return this.getToken() !== null;
    },

    /**
     * Get current token
     */
    getToken: (): string | null => {
      return this.getToken();
    },
  };

  // ========================================================================
  // User Management Methods
  // ========================================================================

  users = {
    /**
     * Get paginated list of users (admin)
     */
    list: async (
      params?: PaginationParams
    ): Promise<PaginatedResponse<User>> => {
      const searchParams = new URLSearchParams();
      if (params?.page) searchParams.set('page', params.page.toString());
      if (params?.page_size)
        searchParams.set('page_size', params.page_size.toString());
      if (params?.search) searchParams.set('search', params.search);

      const query = searchParams.toString();
      return this.request<PaginatedResponse<User>>(
        `/admin/users${query ? `?${query}` : ''}`
      );
    },

    /**
     * Get user by ID with roles
     */
    get: async (userId: string): Promise<UserWithRoles> => {
      return this.request<UserWithRoles>(`/admin/users/${userId}`);
    },

    /**
     * Update user
     */
    update: async (
      userId: string,
      updates: UpdateUserRequest
    ): Promise<User> => {
      return this.request<User>(`/admin/users/${userId}`, {
        method: 'PUT',
        body: JSON.stringify(updates),
      });
    },

    /**
     * Delete user
     */
    delete: async (userId: string): Promise<void> => {
      await this.request(`/admin/users/${userId}`, {
        method: 'DELETE',
      });
    },

    /**
     * Update current user's profile
     */
    updateProfile: async (updates: UpdateUserRequest): Promise<User> => {
      return this.request<User>('/users/profile', {
        method: 'PUT',
        body: JSON.stringify(updates),
      });
    },
  };

  // ========================================================================
  // Roles & Permissions Methods
  // ========================================================================

  roles = {
    /**
     * Get all roles with permissions
     */
    list: async (): Promise<RoleWithPermissions[]> => {
      return this.request<RoleWithPermissions[]>('/admin/roles');
    },

    /**
     * Assign role to user
     */
    assign: async (request: AssignRoleRequest): Promise<void> => {
      await this.request('/admin/roles/assign', {
        method: 'POST',
        body: JSON.stringify(request),
      });
    },

    /**
     * Remove role from user
     */
    remove: async (request: RemoveRoleRequest): Promise<void> => {
      await this.request('/admin/roles/remove', {
        method: 'POST',
        body: JSON.stringify(request),
      });
    },
  };

  permissions = {
    /**
     * Get all permissions grouped by resource
     */
    list: async (): Promise<Record<string, Permission[]>> => {
      return this.request<Record<string, Permission[]>>('/admin/permissions');
    },
  };

  // ========================================================================
  // Account Methods
  // ========================================================================

  accounts = {
    /**
     * Get all accounts for current user
     */
    list: async (): Promise<Account[]> => {
      return this.request<Account[]>('/accounts');
    },

    /**
     * Get account by ID
     */
    get: async (accountId: string): Promise<Account> => {
      return this.request<Account>(`/accounts/${accountId}`);
    },

    /**
     * Create new account
     */
    create: async (account: CreateAccountRequest): Promise<Account> => {
      return this.request<Account>('/accounts', {
        method: 'POST',
        body: JSON.stringify(account),
      });
    },

    /**
     * Update account
     */
    update: async (
      accountId: string,
      updates: UpdateAccountRequest
    ): Promise<Account> => {
      return this.request<Account>(`/accounts/${accountId}`, {
        method: 'PUT',
        body: JSON.stringify(updates),
      });
    },

    /**
     * Delete account
     */
    delete: async (accountId: string): Promise<void> => {
      await this.request(`/accounts/${accountId}`, {
        method: 'DELETE',
      });
    },
  };

  // ========================================================================
  // Transaction Methods
  // ========================================================================

  transactions = {
    /**
     * Get all transactions for current user
     */
    list: async (): Promise<Transaction[]> => {
      return this.request<Transaction[]>('/transactions');
    },

    /**
     * Get transaction by ID
     */
    get: async (transactionId: string): Promise<Transaction> => {
      return this.request<Transaction>(`/transactions/${transactionId}`);
    },

    /**
     * Create new transaction
     */
    create: async (
      transaction: CreateTransactionRequest
    ): Promise<Transaction> => {
      return this.request<Transaction>('/transactions', {
        method: 'POST',
        body: JSON.stringify(transaction),
      });
    },

    /**
     * Update transaction
     */
    update: async (
      transactionId: string,
      updates: Partial<CreateTransactionRequest>
    ): Promise<Transaction> => {
      return this.request<Transaction>(`/transactions/${transactionId}`, {
        method: 'PUT',
        body: JSON.stringify(updates),
      });
    },

    /**
     * Delete transaction
     */
    delete: async (transactionId: string): Promise<void> => {
      await this.request(`/transactions/${transactionId}`, {
        method: 'DELETE',
      });
    },
  };

  // ========================================================================
  // Statistics & Monitoring Methods
  // ========================================================================

  stats = {
    /**
     * Get system statistics
     */
    get: async (): Promise<SystemStatistics> => {
      return this.request<SystemStatistics>('/admin/stats');
    },

    /**
     * Get system health
     */
    health: async (): Promise<SystemHealth> => {
      return this.request<SystemHealth>('/admin/health');
    },
  };

  // ========================================================================
  // Audit Logs Methods
  // ========================================================================

  auditLogs = {
    /**
     * Get paginated audit logs
     */
    list: async (
      params?: PaginationParams
    ): Promise<PaginatedResponse<AuditLog>> => {
      const searchParams = new URLSearchParams();
      if (params?.page) searchParams.set('page', params.page.toString());
      if (params?.page_size)
        searchParams.set('page_size', params.page_size.toString());
      if (params?.search) searchParams.set('search', params.search);

      const query = searchParams.toString();
      return this.request<PaginatedResponse<AuditLog>>(
        `/admin/audit-logs${query ? `?${query}` : ''}`
      );
    },
  };
}

// ============================================================================
// Default Export - Singleton Instance
// ============================================================================

export const apiClient = new BankingApiClient();

// Named exports for convenience
export const auth = apiClient.auth;
export const users = apiClient.users;
export const roles = apiClient.roles;
export const permissions = apiClient.permissions;
export const accounts = apiClient.accounts;
export const transactions = apiClient.transactions;
export const stats = apiClient.stats;
export const auditLogs = apiClient.auditLogs;
