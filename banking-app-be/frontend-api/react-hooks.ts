// React Hooks for Banking System API
// Easy-to-use hooks for React applications

import { useState, useEffect, useCallback, useRef } from 'react';
import { apiClient } from './api-client';
import { wsClient, BankingWebSocketClient } from './websocket-client';
import type {
  User,
  UserWithRoles,
  UpdateUserRequest,
  PaginationParams,
  PaginatedResponse,
  RoleWithPermissions,
  Permission,
  Account,
  Transaction,
  SystemStatistics,
  AuditLog,
  WsIncomingMessage,
} from './types';

// ============================================================================
// Authentication Hooks
// ============================================================================

export interface AuthState {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
}

/**
 * Hook for authentication state and operations
 */
export function useAuth() {
  const [state, setState] = useState<AuthState>({
    user: null,
    isAuthenticated: apiClient.auth.isAuthenticated(),
    isLoading: false,
    error: null,
  });

  const login = useCallback(async (email: string, password: string) => {
    setState((s) => ({ ...s, isLoading: true, error: null }));
    try {
      const user = await apiClient.auth.login({ email, password });
      setState({
        user,
        isAuthenticated: true,
        isLoading: false,
        error: null,
      });
      return user;
    } catch (error: any) {
      setState((s) => ({
        ...s,
        isLoading: false,
        error: error.message,
      }));
      throw error;
    }
  }, []);

  const register = useCallback(
    async (
      email: string,
      password: string,
      first_name: string,
      last_name: string,
      phone?: string
    ) => {
      setState((s) => ({ ...s, isLoading: true, error: null }));
      try {
        const user = await apiClient.auth.register({
          email,
          password,
          first_name,
          last_name,
          phone,
        });
        setState({
          user,
          isAuthenticated: true,
          isLoading: false,
          error: null,
        });
        return user;
      } catch (error: any) {
        setState((s) => ({
          ...s,
          isLoading: false,
          error: error.message,
        }));
        throw error;
      }
    },
    []
  );

  const logout = useCallback(async () => {
    setState((s) => ({ ...s, isLoading: true, error: null }));
    try {
      await apiClient.auth.logout();
      setState({
        user: null,
        isAuthenticated: false,
        isLoading: false,
        error: null,
      });
    } catch (error: any) {
      // Still clear local state even if API call fails
      setState({
        user: null,
        isAuthenticated: false,
        isLoading: false,
        error: error.message,
      });
    }
  }, []);

  return {
    ...state,
    login,
    register,
    logout,
  };
}

// ============================================================================
// User Management Hooks
// ============================================================================

/**
 * Hook for fetching paginated users list
 */
export function useUsers(params?: PaginationParams) {
  const [data, setData] = useState<PaginatedResponse<User> | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.users.list(params);
      setData(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, [params]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { data, isLoading, error, refresh };
}

/**
 * Hook for fetching a single user
 */
export function useUser(userId: string | null) {
  const [user, setUser] = useState<UserWithRoles | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    if (!userId) {
      setUser(null);
      setIsLoading(false);
      return;
    }

    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.users.get(userId);
      setUser(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, [userId]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const updateUser = useCallback(
    async (updates: UpdateUserRequest) => {
      if (!userId) throw new Error('No user ID');
      const updated = await apiClient.users.update(userId, updates);
      setUser((prev) => (prev ? { ...prev, ...updated } : null));
      return updated;
    },
    [userId]
  );

  const deleteUser = useCallback(async () => {
    if (!userId) throw new Error('No user ID');
    await apiClient.users.delete(userId);
    setUser(null);
  }, [userId]);

  return { user, isLoading, error, refresh, updateUser, deleteUser };
}

// ============================================================================
// Roles & Permissions Hooks
// ============================================================================

/**
 * Hook for fetching roles
 */
export function useRoles() {
  const [roles, setRoles] = useState<RoleWithPermissions[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.roles.list();
      setRoles(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const assignRole = useCallback(
    async (userId: string, roleId: string) => {
      await apiClient.roles.assign({ user_id: userId, role_id: roleId });
      await refresh();
    },
    [refresh]
  );

  const removeRole = useCallback(
    async (userId: string, roleId: string) => {
      await apiClient.roles.remove({ user_id: userId, role_id: roleId });
      await refresh();
    },
    [refresh]
  );

  return { roles, isLoading, error, refresh, assignRole, removeRole };
}

/**
 * Hook for fetching permissions
 */
export function usePermissions() {
  const [permissions, setPermissions] = useState<
    Record<string, Permission[]>
  >({});
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    const fetchPermissions = async () => {
      setIsLoading(true);
      setError(null);
      try {
        const result = await apiClient.permissions.list();
        if (!cancelled) {
          setPermissions(result);
        }
      } catch (err: any) {
        if (!cancelled) {
          setError(err.message);
        }
      } finally {
        if (!cancelled) {
          setIsLoading(false);
        }
      }
    };

    fetchPermissions();

    return () => {
      cancelled = true;
    };
  }, []);

  return { permissions, isLoading, error };
}

// ============================================================================
// Account Hooks
// ============================================================================

/**
 * Hook for fetching accounts
 */
export function useAccounts() {
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.accounts.list();
      setAccounts(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { accounts, isLoading, error, refresh };
}

// ============================================================================
// Transaction Hooks
// ============================================================================

/**
 * Hook for fetching transactions
 */
export function useTransactions() {
  const [transactions, setTransactions] = useState<Transaction[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.transactions.list();
      setTransactions(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { transactions, isLoading, error, refresh };
}

// ============================================================================
// Statistics Hooks
// ============================================================================

/**
 * Hook for fetching system statistics
 */
export function useStatistics() {
  const [stats, setStats] = useState<SystemStatistics | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.stats.get();
      setStats(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { stats, isLoading, error, refresh };
}

// ============================================================================
// Audit Logs Hooks
// ============================================================================

/**
 * Hook for fetching audit logs
 */
export function useAuditLogs(params?: PaginationParams) {
  const [data, setData] = useState<PaginatedResponse<AuditLog> | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await apiClient.auditLogs.list(params);
      setData(result);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setIsLoading(false);
    }
  }, [params]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { data, isLoading, error, refresh };
}

// ============================================================================
// WebSocket Hooks
// ============================================================================

export interface WebSocketState {
  isConnected: boolean;
  messages: WsIncomingMessage[];
  error: Error | null;
}

/**
 * Hook for WebSocket connection and messages
 */
export function useWebSocket(
  topics?: string[],
  options?: {
    autoConnect?: boolean;
    maxMessages?: number;
  }
) {
  const [state, setState] = useState<WebSocketState>({
    isConnected: false,
    messages: [],
    error: null,
  });

  const client = useRef<BankingWebSocketClient>(wsClient);
  const { autoConnect = true, maxMessages = 100 } = options || {};

  useEffect(() => {
    // Set up event handlers
    client.current.on({
      onMessage: (message) => {
        setState((prev) => ({
          ...prev,
          messages: [...prev.messages.slice(-maxMessages + 1), message],
        }));
      },
      onConnectionChange: (connected) => {
        setState((prev) => ({ ...prev, isConnected: connected }));
      },
      onError: (error) => {
        setState((prev) => ({
          ...prev,
          error: error instanceof Error ? error : new Error('WebSocket error'),
        }));
      },
    });

    // Auto-connect if enabled
    if (autoConnect) {
      client.current.connect();
    }

    // Subscribe to topics
    if (topics && topics.length > 0) {
      client.current.subscribe(topics);
    }

    // Cleanup
    return () => {
      if (topics && topics.length > 0) {
        client.current.unsubscribe(topics);
      }
    };
  }, [autoConnect, topics, maxMessages]);

  const connect = useCallback(() => {
    client.current.connect();
  }, []);

  const disconnect = useCallback(() => {
    client.current.disconnect();
  }, []);

  const subscribe = useCallback((newTopics: string[]) => {
    client.current.subscribe(newTopics);
  }, []);

  const unsubscribe = useCallback((topicsToRemove: string[]) => {
    client.current.unsubscribe(topicsToRemove);
  }, []);

  const clearMessages = useCallback(() => {
    setState((prev) => ({ ...prev, messages: [] }));
  }, []);

  return {
    ...state,
    connect,
    disconnect,
    subscribe,
    unsubscribe,
    clearMessages,
  };
}

/**
 * Hook for receiving specific message types from WebSocket
 */
export function useWebSocketMessages<T extends WsIncomingMessage>(
  messageType: T['type'],
  topics?: string[]
) {
  const [messages, setMessages] = useState<T[]>([]);
  const client = useRef<BankingWebSocketClient>(wsClient);

  useEffect(() => {
    client.current.on({
      onMessage: (message) => {
        if (message.type === messageType) {
          setMessages((prev) => [...prev, message as T]);
        }
      },
    });

    client.current.connect();

    if (topics && topics.length > 0) {
      client.current.subscribe(topics);
    }

    return () => {
      if (topics && topics.length > 0) {
        client.current.unsubscribe(topics);
      }
    };
  }, [messageType, topics]);

  const clear = useCallback(() => {
    setMessages([]);
  }, []);

  return { messages, clear };
}
