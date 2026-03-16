import React, { createContext, useState, useContext, useEffect, useCallback } from 'react';
import { apiClient } from '../api/client';

// Helper function to convert ArrayBuffer to base64url
const arrayBufferToBase64Url = (buffer) => {
  const bytes = new Uint8Array(buffer);
  let binary = '';
  for (let i = 0; i < bytes.byteLength; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
};

// Helper function to convert base64url to ArrayBuffer
const base64UrlToArrayBuffer = (base64Url) => {
  if (!base64Url) {
    console.error('base64UrlToArrayBuffer received undefined or null value');
    throw new Error('Invalid base64url string: value is undefined or null');
  }
  if (typeof base64Url !== 'string') {
    console.error('base64UrlToArrayBuffer received non-string value:', typeof base64Url, base64Url);
    throw new Error(`Invalid base64url string: expected string but got ${typeof base64Url}`);
  }
  const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
  const binary = atob(base64);
  const buffer = new ArrayBuffer(binary.length);
  const bytes = new Uint8Array(buffer);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return buffer;
};

const AuthContext = createContext();

export const useAuth = () => useContext(AuthContext);

export const AuthProvider = ({ children }) => {
  const [user, setUser] = useState(null);
  const [isAuthenticated, setIsAuthenticated] = useState(false);

  const checkSession = useCallback(async () => {
    try {
      const token = localStorage.getItem('access_token');
      console.log('checkSession - token exists:', !!token);

      if (!token) {
        console.log('checkSession - no token, setting user to null');
        setUser(null);
        setIsAuthenticated(false);
        return;
      }

      // Decode JWT to get user ID and check expiration
      const payload = JSON.parse(atob(token.split('.')[1]));
      const userId = payload.sub;
      const expirationTime = payload.exp * 1000; // Convert to milliseconds
      const currentTime = Date.now();

      console.log('checkSession - decoded userId:', userId);
      console.log('checkSession - token expires at:', new Date(expirationTime));
      console.log('checkSession - current time:', new Date(currentTime));

      // Check if token is expired
      if (expirationTime < currentTime) {
        console.warn('checkSession - token expired, logging out');
        setUser(null);
        setIsAuthenticated(false);
        localStorage.removeItem('access_token');
        localStorage.removeItem('refresh_token');
        return;
      }

      // Fetch the current user's details
      const response = await apiClient.get(`/users/${userId}`, {
        withCredentials: true
      });

      const data = await response.json();
      console.log('checkSession - user fetch response:', data);

      if (data && data.success && data.data) {
        setUser(data.data);
        setIsAuthenticated(true);
        console.log('checkSession - user set successfully');
      } else {
        setUser(null);
        setIsAuthenticated(false);
        console.log('checkSession - invalid response format');
      }
    } catch (error) {
      console.error('checkSession - error:', error);
      setUser(null);
      setIsAuthenticated(false);
      // Clear any stored tokens on error
      localStorage.removeItem('access_token');
      localStorage.removeItem('refresh_token');
      // Don't throw the error - just log it
    }
  }, []);

  // Check session on mount
  useEffect(() => {
    checkSession();
  }, [checkSession]);

  const login = async (email, password) => {
    try {
      const response = await apiClient.post('/auth/login', {
        json: {
          email,
          password,
        },
        withCredentials: true // Important: send cookies with request
      });

      // Parse JSON response from ky
      const data = await response.json();

      // The backend returns { success: true, data: { token, user }, message }
      // Store user data and token from response
      console.log('Login response:', data);
      if (data && data.success && data.data) {
        console.log('Setting user:', data.data.user);
        console.log('Setting token:', data.data.token);
        setUser(data.data.user);
        setIsAuthenticated(true);
        // Store token in localStorage
        localStorage.setItem('access_token', data.data.token);
      } else {
        console.log('Login response did not match expected format, checking session');
        // Fallback to check session
        await checkSession();
      }
      console.log('Login completed successfully');
      return { success: true };
    } catch (error) {
      console.error('Login error:', error);
      return { success: false, error: error.message || 'Login failed' };
    }
  };

  const register = async (userData) => {
    try {
      const response = await apiClient.post('/auth/register', { json: userData });
      const data = await response.json();
      return { success: true, data: data };
    } catch (error) {
      return { success: false, error: error.message || 'Registration failed' };
    }
  };

  /**
   * Authenticate with Passkey
   * Follows WebAuthn flow:
   * 1. Call /authenticate/start with email -> get challenge_id and options
   * 2. Call navigator.credentials.get() -> user proves presence with biometrics
   * 3. Call /authenticate/finish with challenge_id and credential -> get JWT token
   */
  const passkeyLogin = async (email, conditional = false) => {
    try {
      // Step 1: Start authentication - send email (not user_id)
      const startResponse = await apiClient.post('/webauthn/authenticate/start', {
        json: {
          email: email
        },
        headers: {
          'Content-Type': 'application/json',
        },
        withCredentials: true
      });

      const startData = await startResponse.json();

      if (!startData.success) {
        throw new Error(startData.message || 'Failed to start authentication');
      }

      // Extract challenge_id and options from new API structure
      const { challenge_id, options } = startData.data;

      if (!options) {
        throw new Error('No options received from server');
      }

      // Backend returns { publicKey: {...} } format
      // Extract the publicKey object which contains challenge, allowCredentials, etc.
      const publicKeyOptions = options.publicKey || options;

      console.log('Authenticate - publicKeyOptions:', publicKeyOptions);
      console.log('Authenticate - challenge:', publicKeyOptions?.challenge);
      console.log('Authenticate - allowCredentials:', publicKeyOptions?.allowCredentials);

      if (!publicKeyOptions.challenge) {
        throw new Error('No challenge in authentication options');
      }

      // Step 2: Convert challenge and allowCredentials from base64url to Uint8Array
      publicKeyOptions.challenge = base64UrlToArrayBuffer(publicKeyOptions.challenge);
      publicKeyOptions.allowCredentials = (publicKeyOptions.allowCredentials || []).map(cred => {
        console.log('Converting credential ID:', cred.id, 'Type:', typeof cred.id);
        return {
          ...cred,
          id: base64UrlToArrayBuffer(cred.id),
        };
      });

      // Ensure user verification is required for biometric authentication
      publicKeyOptions.userVerification = 'required';

      const getOptions = { publicKey: publicKeyOptions };
      if (conditional) {
        getOptions.mediation = 'conditional';
      }

      // Step 3: Get credential from authenticator (user proves presence)
      const assertion = await navigator.credentials.get(getOptions);

      // Step 4: Finish authentication - send challenge_id and credential
      const finishResponse = await apiClient.post('/webauthn/authenticate/finish', {
        json: {
          challenge_id: challenge_id, // Use challenge_id, not challenge
          credential: {
            id: assertion.id,
            rawId: arrayBufferToBase64Url(assertion.rawId),
            response: {
              authenticatorData: arrayBufferToBase64Url(assertion.response.authenticatorData),
              clientDataJSON: arrayBufferToBase64Url(assertion.response.clientDataJSON),
              signature: arrayBufferToBase64Url(assertion.response.signature),
              userHandle: assertion.response.userHandle ? arrayBufferToBase64Url(assertion.response.userHandle) : null,
            },
            type: assertion.type,
          },
        },
        headers: {
          'Content-Type': 'application/json',
        },
        withCredentials: true
      });

      const finishData = await finishResponse.json();

      if (!finishData.success) {
        throw new Error(finishData.message || 'Authentication failed');
      }

      // Step 5: Store JWT token and user data from response
      const authData = finishData.data;
      setUser(authData.user);
      setIsAuthenticated(true);

      // Store JWT token
      if (authData.token) {
        localStorage.setItem('access_token', authData.token);
      }

      return { success: true, user: authData.user };
    } catch (error) {
      if (conditional && error.name === 'NotAllowedError') {
        // User dismissed the prompt or no passkey available, ignore for conditional
        return { success: false, error: null };
      }
      return {
        success: false,
        error: error.message || 'Passkey authentication failed'
      };
    }
  };

  /**
   * Register a Passkey
   * Follows WebAuthn flow:
   * 1. Call /register/start with user_id -> get challenge_id and options
   * 2. Call navigator.credentials.create() -> device creates key pair (private key never leaves device)
   * 3. Call /register/finish with challenge_id and credential -> server stores public key
   */
  const registerPasskey = async (name = null) => {
    try {
      if (!user?.id) {
        return { success: false, error: 'User must be logged in to register a passkey' };
      }

      // Step 1: Start registration
      const startResponse = await apiClient.post('/webauthn/register/start', {
        json: {},
        headers: {
          'Content-Type': 'application/json',
        },
        withCredentials: true
      });

      const startData = await startResponse.json();

      if (!startData.success) {
        throw new Error(startData.message || 'Failed to start registration');
      }

      // Extract challenge_id and options from new API structure
      const { challenge_id, options } = startData.data;

      if (!options) {
        throw new Error('No options received from server');
      }

      // Backend returns { publicKey: {...} } format
      // Extract the publicKey object which contains challenge, user, etc.
      const publicKeyOptions = options.publicKey || options;

      console.log('Register - publicKeyOptions:', publicKeyOptions);
      console.log('Register - challenge:', publicKeyOptions?.challenge);
      console.log('Register - user:', publicKeyOptions?.user);
      console.log('Register - user.id:', publicKeyOptions?.user?.id);

      // Validate required fields
      if (!publicKeyOptions.challenge || !publicKeyOptions.user || !publicKeyOptions.user.id) {
        console.error('Invalid options structure from backend:', {
          hasChallenge: !!publicKeyOptions?.challenge,
          hasUser: !!publicKeyOptions?.user,
          hasUserId: !!publicKeyOptions?.user?.id,
          fullResponse: startData
        });
        throw new Error('Backend returned invalid options structure. Check console for details.');
      }

      // Step 2: Convert challenge and user.id from base64url to Uint8Array
      publicKeyOptions.challenge = base64UrlToArrayBuffer(publicKeyOptions.challenge);
      publicKeyOptions.user.id = base64UrlToArrayBuffer(publicKeyOptions.user.id);

      // Step 3: Create credential (device creates key pair)
      const credential = await navigator.credentials.create({ publicKey: publicKeyOptions });

      // Step 4: Finish registration - send challenge_id and credential
      const finishData = {
        challenge_id: challenge_id, // Use challenge_id, not challenge
        credential: {
          id: credential.id,
          rawId: arrayBufferToBase64Url(credential.rawId),
          response: {
            attestationObject: arrayBufferToBase64Url(credential.response.attestationObject),
            clientDataJSON: arrayBufferToBase64Url(credential.response.clientDataJSON),
          },
          type: credential.type,
        },
      };

      if (name) {
        finishData.name = name;
      }

      const finishResponse = await apiClient.post('/webauthn/register/finish', {
        json: finishData,
        headers: {
          'Content-Type': 'application/json',
        },
        withCredentials: true
      });

      const responseData = await finishResponse.json();

      if (!responseData.success) {
        throw new Error(responseData.message || 'Registration failed');
      }

      return { success: true, message: responseData.message };
    } catch (error) {
      return {
        success: false,
        error: error.message || 'Failed to register passkey'
      };
    }
  };

  const logout = async () => {
    try {
      await apiClient.post('/auth/logout', { json: {} });
    } catch (error) {
      console.error('Logout error:', error);
    } finally {
      setUser(null);
      setIsAuthenticated(false);
      // Clear tokens from localStorage
      localStorage.removeItem('access_token');
      localStorage.removeItem('refresh_token');
    }
  };

  const value = {
    user,
    isAuthenticated,
    login,
    register,
    logout,
    passkeyLogin,
    registerPasskey,
    checkSession,
  };

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
};
