import ky from 'ky';

// Helper function to generate correlation ID for request tracking
function generateCorrelationId() {
  return `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

// Helper function to categorize errors
function getErrorType(status) {
  if (status >= 400 && status < 500) {
    return 'client_error';
  } else if (status >= 500) {
    return 'server_error';
  }
  return 'unknown_error';
}

// Base URL for API
const BASE_URL = process.env.REACT_APP_API_URL || '/api/v1';

// Create ky instance with default configuration
const apiClient = ky.create({
  timeout: 10000, // 10 seconds
  credentials: 'include', // Send cookies with requests
  headers: {
    'Content-Type': 'application/json',
  },
  retry: {
    limit: 3,
    methods: ['get', 'put', 'head', 'delete', 'options', 'trace'],
    statusCodes: [408, 413, 429, 500, 502, 503, 504],
    backoffLimit: 8000,
  },
  hooks: {
    beforeRequest: [
      (request) => {
        // Add JWT token to headers if available
        const token = localStorage.getItem('access_token');
        if (token) {
          request.headers.set('Authorization', `Bearer ${token}`);
        }

        // Add correlation ID for request tracking
        request.headers.set('X-Correlation-ID', generateCorrelationId());
      }
    ],
    afterResponse: [
      async (request, options, response) => {
        // Handle 401 Unauthorized - Token expired or invalid
        if (response.status === 401) {
          // Clear tokens and redirect to login
          console.warn('Authentication token expired or invalid. Logging out...');
          localStorage.removeItem('access_token');
          localStorage.removeItem('refresh_token');

          // Only redirect if not already on login page
          if (!window.location.pathname.includes('/login') && !window.location.pathname.includes('/register')) {
            window.location.href = '/login';
          }
        }

        return response;
      }
    ],
    beforeError: [
      async (error) => {
        const { response } = error;

        // Handle network errors
        if (!response) {
          return new Error(JSON.stringify({
            message: 'Network error. Please check your connection.',
            type: 'network_error',
          }));
        }

        // Handle 429 Too Many Requests - Rate limiting
        if (response.status === 429) {
          const retryAfter = response.headers.get('retry-after') || '60';
          return new Error(JSON.stringify({
            message: `Rate limit exceeded. Please try again in ${retryAfter} seconds.`,
            type: 'rate_limit_exceeded',
            retryAfter: parseInt(retryAfter),
            status: 429,
          }));
        }

        // Try to parse error response body
        let errorData = {};
        try {
          errorData = await response.json();
        } catch (e) {
          // If response is not JSON, use response text
          try {
            const text = await response.text();
            errorData = { message: text };
          } catch (e2) {
            errorData = { message: 'An error occurred' };
          }
        }

        // Standardize error format
        const standardizedError = {
          message: errorData.message || errorData.error || 'An error occurred',
          status: response.status,
          type: getErrorType(response.status),
          details: errorData,
        };

        return new Error(JSON.stringify(standardizedError));
      }
    ]
  }
});

// Helper to construct full URL
const getFullUrl = (path) => {
  // If path already starts with http:// or https://, return as is
  if (path.startsWith('http://') || path.startsWith('https://')) {
    return path;
  }
  // If path starts with /, remove it since BASE_URL ends with /v1
  const cleanPath = path.startsWith('/') ? path.substring(1) : path;
  return `${BASE_URL}/${cleanPath}`;
};

// Wrapper functions to maintain axios-like API and handle response/error parsing
const wrapRequest = async (requestPromise) => {
  try {
    const response = await requestPromise;
    // Ky returns the Response object, we need to parse it
    const data = await response.json().catch(() => ({}));
    // Return axios-like response structure
    return { data, status: response.status, headers: response.headers };
  } catch (error) {
    // Parse error message (it's stringified in beforeError hook)
    try {
      const errorData = JSON.parse(error.message);
      throw errorData;
    } catch (e) {
      // If not JSON, throw original error
      throw {
        message: error.message,
        type: 'unknown_error',
      };
    }
  }
};

// Special wrapper for blob responses
const wrapBlobRequest = async (requestPromise) => {
  try {
    const response = await requestPromise;
    const data = await response.blob();
    return { data, status: response.status, headers: response.headers };
  } catch (error) {
    try {
      const errorData = JSON.parse(error.message);
      throw errorData;
    } catch (e) {
      throw {
        message: error.message,
        type: 'unknown_error',
      };
    }
  }
};

// Extended apiClient with methods that handle full URLs
const extendedApiClient = {
  get: (url, options) => apiClient.get(getFullUrl(url), options),
  post: (url, options) => apiClient.post(getFullUrl(url), options),
  put: (url, options) => apiClient.put(getFullUrl(url), options),
  delete: (url, options) => apiClient.delete(getFullUrl(url), options),
  patch: (url, options) => apiClient.patch(getFullUrl(url), options),
};

// API client methods with axios-compatible interface
const api = {
  // Auth endpoints
  auth: {
    login: (credentials) => wrapRequest(extendedApiClient.post('auth/login', { json: credentials })),
    register: (userData) => wrapRequest(extendedApiClient.post('auth/register', { json: userData })),
    logout: () => wrapRequest(extendedApiClient.post('auth/logout', { json: {} })),
  },

  // WebAuthn endpoints
  webauthn: {
    registerStart: () => wrapRequest(extendedApiClient.post('webauthn/register/start', { json: {} })),
    registerFinish: (data) => wrapRequest(extendedApiClient.post('webauthn/register/finish', { json: data })),
    authenticateStart: (email) => wrapRequest(extendedApiClient.post('webauthn/authenticate/start', { json: { email } })),
    authenticateFinish: (data) => wrapRequest(extendedApiClient.post('webauthn/authenticate/finish', { json: data })),
    getPasskeys: () => wrapRequest(extendedApiClient.get('webauthn/passkeys')),
    getPasskeyStatus: () => wrapRequest(extendedApiClient.get('webauthn/passkeys/status')),
    deletePasskey: (id) => wrapRequest(extendedApiClient.delete(`webauthn/passkeys/${id}`)),
    renamePasskey: (id, name) => wrapRequest(extendedApiClient.put(`webauthn/passkeys/${id}`, { json: { name } })),
  },

  // User endpoints
  users: {
    getAll: () => wrapRequest(extendedApiClient.get('admin/users')),
    getById: (id) => wrapRequest(extendedApiClient.get(`admin/users/${id}`)),
    update: (id, data) => wrapRequest(extendedApiClient.put(`admin/users/${id}`, { json: data })),
    updateProfile: (data) => wrapRequest(extendedApiClient.put('users/profile', { json: data })),
    delete: (id) => wrapRequest(extendedApiClient.delete(`admin/users/${id}`)),
  },

  // Account endpoints
  accounts: {
    getAll: () => wrapRequest(extendedApiClient.get('accounts')),
    getById: (id) => wrapRequest(extendedApiClient.get(`accounts/${id}`)),
    create: (data) => wrapRequest(extendedApiClient.post('accounts', { json: data })),
    update: (id, data) => wrapRequest(extendedApiClient.put(`accounts/${id}`, { json: data })),
    delete: (id) => wrapRequest(extendedApiClient.delete(`accounts/${id}`)),
  },

  // Transaction endpoints
  transactions: {
    getAll: () => wrapRequest(extendedApiClient.get('transactions')),
    getById: (id) => wrapRequest(extendedApiClient.get(`transactions/${id}`)),
    create: (data) => wrapRequest(extendedApiClient.post('transactions', { json: data })),
    update: (id, data) => wrapRequest(extendedApiClient.put(`transactions/${id}`, { json: data })),
    delete: (id) => wrapRequest(extendedApiClient.delete(`transactions/${id}`)),
  },

  // Admin endpoints
  admin: {
    getRoles: () => wrapRequest(extendedApiClient.get('admin/roles')),
    getPermissions: () => wrapRequest(extendedApiClient.get('admin/permissions')),
    assignRole: (data) => wrapRequest(extendedApiClient.post('admin/roles/assign', { json: data })),
    removeRole: (data) => wrapRequest(extendedApiClient.post('admin/roles/remove', { json: data })),
    getStats: () => wrapRequest(extendedApiClient.get('admin/stats')),

    // Enhanced audit logs endpoints
    getAuditLogs: (params) => wrapRequest(extendedApiClient.get('admin/audit-logs', { searchParams: params })),
    getEnhancedAuditLogs: (params) => wrapRequest(extendedApiClient.get('admin/audit-logs', { searchParams: params })),
    getAuditAnalytics: () => wrapRequest(extendedApiClient.get('admin/audit/analytics')),

    // Enhanced system health endpoints
    getSystemHealth: () => wrapRequest(extendedApiClient.get('admin/health')),
    getEnhancedSystemHealth: () => wrapRequest(extendedApiClient.get('admin/health')),

    // Legacy compatibility
    health: () => wrapRequest(extendedApiClient.get('admin/health')),
  },

  // Invoice endpoints
  invoices: {
    getHtml: (transactionId) => wrapRequest(extendedApiClient.get(`invoices/${transactionId}/html`)),
    getPdf: (transactionId) => wrapBlobRequest(extendedApiClient.get(`invoices/${transactionId}/pdf`)),
    getData: (transactionId) => wrapRequest(extendedApiClient.get(`invoices/${transactionId}/data`)),
  },

  // Stock endpoints
  stocks: {
    getQuote: (symbol) => wrapRequest(extendedApiClient.get(`stocks/quote/${symbol}`)),
    getQuotes: (symbols) => wrapRequest(extendedApiClient.get('stocks/quotes', { searchParams: { symbols: symbols.join(',') } })),
    searchStocks: (query) => wrapRequest(extendedApiClient.get('stocks/search', { searchParams: { query } })),
    getMarketOverview: () => wrapRequest(extendedApiClient.get('stocks/market-overview')),
  },

  // Health check
  health: () => wrapRequest(extendedApiClient.get('health')),
};

// Export extendedApiClient as apiClient for direct usage
export { extendedApiClient as apiClient, api };
export default api;
