import React, { useState, useEffect } from 'react';
import { api, apiClient } from '../api/client';
import { useAuth } from '../contexts/AuthContext';

// ============================================================================
// WebAuthn Helper Functions
// ============================================================================

const arrayBufferToBase64Url = (buffer) => {
  const bytes = new Uint8Array(buffer);
  let binary = '';
  for (let i = 0; i < bytes.byteLength; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
};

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

// ============================================================================
// PasskeyManager Component
// ============================================================================

const PasskeyManager = () => {
  const { user } = useAuth();

  // State Management
  const [passkeys, setPasskeys] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');

  // Registration States
  const [isRegistering, setIsRegistering] = useState(false);
  const [showNameInput, setShowNameInput] = useState(false);
  const [passkeyName, setPasskeyName] = useState('');

  // Authentication States
  const [isAuthenticating, setIsAuthenticating] = useState(false);

  // WebAuthn Support
  const [isWebAuthnSupported, setIsWebAuthnSupported] = useState(false);

  // ============================================================================
  // Lifecycle Effects
  // ============================================================================

  useEffect(() => {
    // Check WebAuthn support
    setIsWebAuthnSupported(!!window.PublicKeyCredential);

    // Fetch passkeys if user is logged in
    if (user?.id) {
      fetchPasskeys();
    } else {
      setLoading(false);
    }
  }, [user]);

  // ============================================================================
  // API Helper Functions
  // ============================================================================

  const handleApiError = (error, defaultMessage) => {
    console.error('API Error:', error);

    if (error.response?.data?.message) {
      return error.response.data.message;
    }
    if (error.message) {
      return error.message;
    }
    return defaultMessage;
  };

  const clearMessages = () => {
    setError('');
    setSuccess('');
  };

  // ============================================================================
  // Passkey Management Functions
  // ============================================================================

  const fetchPasskeys = async () => {
    if (!user?.id) {
      console.warn('Cannot fetch passkeys: user not logged in');
      setLoading(false);
      return;
    }

    try {
      const response = await api.webauthn.getPasskeys();

      // Backend returns { success, data, message } structure
      if (response.data.data && Array.isArray(response.data.data)) {
        setPasskeys(response.data.data);
      } else {
        setPasskeys([]);
      }
    } catch (err) {
      console.error('Error fetching passkeys:', err);
      // Handle 404 error gracefully - no passkeys registered yet
      if (err.status === 404) {
        setPasskeys([]);
      } else {
        setPasskeys([]);
      }
    } finally {
      setLoading(false);
    }
  };

  // ============================================================================
  // Passkey Registration Flow
  // ============================================================================

  const startRegistration = () => {
    console.log('startRegistration called, user:', user);
    console.log('user?.id:', user?.id);
    if (!user?.id) {
      setError('You must be logged in to register a passkey');
      return;
    }

    if (!isWebAuthnSupported) {
      setError('WebAuthn is not supported on this browser');
      return;
    }

    clearMessages();
    setShowNameInput(true);
  };

  const cancelRegistration = () => {
    setShowNameInput(false);
    setPasskeyName('');
    clearMessages();
  };

  const registerPasskey = async () => {
    if (!passkeyName.trim()) {
      setError('Please enter a name for your passkey');
      return;
    }

    if (!user?.id || !user?.email) {
      setError('Invalid user session. Please log in again.');
      return;
    }

    setIsRegistering(true);
    setShowNameInput(false);
    clearMessages();

    const abortController = new AbortController();

    try {
      // Step 1: Start registration
      setSuccess('🔐 Preparing passkey registration...');

      const startResponse = await apiClient.post('/webauthn/register/start', {
        json: { passkey_name: passkeyName.trim() },
      }).json();

      if (!startResponse.success) {
        throw new Error(startResponse.message || 'Failed to start registration');
      }

      // Extract challenge_id and options from new API structure
      // The backend returns CreationChallengeResponse which IS the publicKey options
      const { challenge_id, options } = startResponse.data;

      console.log('Registration started:', { challenge_id, options });
      console.log('Options structure:', JSON.stringify(options, null, 2));

      // Check if we have the necessary fields
      if (!options) {
        throw new Error('No options received from server');
      }

      // webauthn-rs might use 'publicKey' wrapper or return fields directly
      const publicKeyOptions = options.publicKey || options;

      console.log('PublicKey options:', publicKeyOptions);

      if (!publicKeyOptions.challenge) {
        throw new Error('No challenge in registration options');
      }

      if (!publicKeyOptions.user || !publicKeyOptions.user.id) {
        throw new Error('No user.id in registration options');
      }

      // Step 2: Process WebAuthn options
      // Use publicKeyOptions which is either options.publicKey or options directly

      // Log values before conversion
      console.log('About to convert challenge:', publicKeyOptions.challenge, 'Type:', typeof publicKeyOptions.challenge);
      console.log('About to convert user.id:', publicKeyOptions.user.id, 'Type:', typeof publicKeyOptions.user.id);

      // Convert challenge and user.id from base64url to ArrayBuffer
      publicKeyOptions.challenge = base64UrlToArrayBuffer(publicKeyOptions.challenge);
      publicKeyOptions.user.id = base64UrlToArrayBuffer(publicKeyOptions.user.id);

      // Convert excludeCredentials if present
      if (publicKeyOptions.excludeCredentials) {
        console.log('About to convert excludeCredentials:', publicKeyOptions.excludeCredentials);
        publicKeyOptions.excludeCredentials = publicKeyOptions.excludeCredentials.map(cred => {
          console.log('Converting credential ID:', cred.id, 'Type:', typeof cred.id);
          return {
            ...cred,
            id: base64UrlToArrayBuffer(cred.id),
          };
        });
      }

      // Ensure proper authenticator selection
      publicKeyOptions.authenticatorSelection = {
        ...publicKeyOptions.authenticatorSelection,
        userVerification: 'required',
        residentKey: 'preferred',
      };

      // Step 3: Prompt user for biometric authentication
      setSuccess('👆 Please authenticate using your biometric sensor...');

      const credential = await navigator.credentials.create({
        publicKey: publicKeyOptions,
        signal: abortController.signal,
      });

      console.log('Credential created:', credential);

      // Step 4: Finish registration
      setSuccess('📝 Saving your passkey...');

      const finishResponse = await apiClient.post('/webauthn/register/finish', {
        json: {
          challenge_id: challenge_id, // Use challenge_id from response
          name: passkeyName.trim(),
          credential: {
            id: credential.id,
            rawId: arrayBufferToBase64Url(credential.rawId),
            type: credential.type,
            response: {
              attestationObject: arrayBufferToBase64Url(credential.response.attestationObject),
              clientDataJSON: arrayBufferToBase64Url(credential.response.clientDataJSON),
            },
          },
        },
      }).json();

      if (!finishResponse.success) {
        throw new Error(finishResponse.message || 'Failed to complete registration');
      }

      setSuccess(`✅ Passkey "${passkeyName}" registered successfully!`);
      setPasskeyName('');

      // Refresh passkey list
      await fetchPasskeys();

    } catch (err) {
      console.error('Registration error:', err);

      if (err.name === 'AbortError') {
        setError('Passkey registration was cancelled');
      } else if (err.name === 'NotAllowedError') {
        setError('Biometric authentication was denied or timed out');
      } else if (err.name === 'NotSupportedError') {
        setError('WebAuthn is not supported on this device');
      } else if (err.name === 'SecurityError') {
        setError('Security error. Please ensure you\'re using HTTPS');
      } else {
        setError(handleApiError(err, 'Failed to register passkey'));
      }

      setShowNameInput(true);
    } finally {
      setIsRegistering(false);
      abortController.abort();
    }
  };

  // ============================================================================
  // Passkey Authentication Flow
  // ============================================================================

  const authenticateWithPasskey = async () => {
    if (!user?.email) {
      setError('You must be logged in to test authentication');
      return;
    }

    if (!isWebAuthnSupported) {
      setError('WebAuthn is not supported on this browser');
      return;
    }

    if (passkeys.length === 0) {
      setError('You need to register at least one passkey first');
      return;
    }

    setIsAuthenticating(true);
    clearMessages();

    const abortController = new AbortController();

    try {
      // Step 1: Start authentication
      setSuccess('🔐 Preparing passkey authentication...');

      const startResponse = await apiClient.post('/webauthn/authenticate/start', {
        json: { email: user.email },
      }).json();

      if (!startResponse.success) {
        throw new Error(startResponse.message || 'Failed to start authentication');
      }

      // Extract challenge_id and options from new API structure
      // The backend returns RequestChallengeResponse which IS the publicKey options
      const { challenge_id, options } = startResponse.data;

      console.log('Authentication started:', { challenge_id, options });

      if (!options) {
        throw new Error('No options received from server');
      }

      // webauthn-rs might use 'publicKey' wrapper or return fields directly
      const publicKeyOptions = options.publicKey || options;

      console.log('PublicKey options:', publicKeyOptions);

      if (!publicKeyOptions.challenge) {
        throw new Error('No challenge in authentication options');
      }

      // Step 2: Process WebAuthn options
      // Use publicKeyOptions which is either options.publicKey or options directly

      // Convert challenge and allowCredentials from base64url to ArrayBuffer
      publicKeyOptions.challenge = base64UrlToArrayBuffer(publicKeyOptions.challenge);
      publicKeyOptions.allowCredentials = (publicKeyOptions.allowCredentials || []).map(cred => ({
        ...cred,
        id: base64UrlToArrayBuffer(cred.id),
      }));

      // Ensure user verification is required
      publicKeyOptions.userVerification = 'required';

      // Step 3: Prompt user for biometric authentication
      setSuccess('👆 Please authenticate using your biometric sensor...');

      const assertion = await navigator.credentials.get({
        publicKey: publicKeyOptions,
        signal: abortController.signal,
      });

      console.log('Assertion obtained:', assertion);

      // Step 4: Finish authentication
      setSuccess('🔍 Verifying your credentials...');

      const finishResponse = await apiClient.post('/webauthn/authenticate/finish', {
        json: {
          challenge_id: challenge_id, // Use challenge_id from response
          credential: {
            id: assertion.id,
            rawId: arrayBufferToBase64Url(assertion.rawId),
            type: assertion.type,
            response: {
              authenticatorData: arrayBufferToBase64Url(assertion.response.authenticatorData),
              clientDataJSON: arrayBufferToBase64Url(assertion.response.clientDataJSON),
              signature: arrayBufferToBase64Url(assertion.response.signature),
              userHandle: assertion.response.userHandle
                ? arrayBufferToBase64Url(assertion.response.userHandle)
                : null,
            },
          },
        },
      }).json();

      if (!finishResponse.success) {
        throw new Error(finishResponse.message || 'Failed to complete authentication');
      }

      setSuccess('✅ Authentication successful!');

      // Refresh passkey list to update last used time
      await fetchPasskeys();

    } catch (err) {
      console.error('Authentication error:', err);

      if (err.name === 'AbortError') {
        setError('Passkey authentication was cancelled');
      } else if (err.name === 'NotAllowedError') {
        setError('Biometric authentication was denied or timed out');
      } else if (err.name === 'NotSupportedError') {
        setError('WebAuthn is not supported on this device');
      } else {
        setError(handleApiError(err, 'Failed to authenticate with passkey'));
      }
    } finally {
      setIsAuthenticating(false);
      abortController.abort();
    }
  };

  // ============================================================================
  // Passkey Deletion
  // ============================================================================

  const deletePasskey = async (passkeyId, passkeyName) => {
    if (!user?.id) {
      setError('You must be logged in to delete a passkey');
      return;
    }

    if (!window.confirm(`Are you sure you want to delete "${passkeyName}"?`)) {
      return;
    }

    clearMessages();

    try {
      const response = await apiClient.delete(`/webauthn/passkeys/${passkeyId}`).json();

      if (response.success) {
        setSuccess(`Passkey "${passkeyName}" deleted successfully`);
        await fetchPasskeys();
      } else {
        throw new Error(response.message || 'Failed to delete passkey');
      }
    } catch (err) {
      setError(handleApiError(err, 'Failed to delete passkey'));
    }
  };

  // ============================================================================
  // Utility Functions
  // ============================================================================

  const formatDate = (dateString) => {
    if (!dateString) return 'Never';
    return new Date(dateString).toLocaleDateString('en-US', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    });
  };

  // ============================================================================
  // Render Functions
  // ============================================================================

  if (!user) {
    return (
      <div className="passkey-manager">
        <div className="error-container">
          <div className="icon">🔒</div>
          <h2>Authentication Required</h2>
          <p>Please log in to manage your passkeys</p>
        </div>
      </div>
    );
  }

  if (loading) {
    return (
      <div className="passkey-manager">
        <div className="loading-container">
          <div className="spinner"></div>
          <p>Loading your passkeys...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="passkey-manager">
      {/* Header */}
      <div className="header">
        <div className="icon-badge">
          <span>🔐</span>
        </div>
        <h1>Passkey Security</h1>
        <p>Manage your passwordless authentication methods</p>
      </div>

      {/* WebAuthn Not Supported Warning */}
      {!isWebAuthnSupported && (
        <div className="alert alert-warning">
          <div className="alert-icon">⚠️</div>
          <div className="alert-content">
            <h3>WebAuthn Not Supported</h3>
            <p>Your browser doesn't support WebAuthn passkeys. Please use a modern browser like Chrome, Firefox, Safari, or Edge.</p>
          </div>
        </div>
      )}

      {/* Action Buttons */}
      <div className="action-buttons">
        <button
          onClick={startRegistration}
          disabled={isRegistering || !isWebAuthnSupported || showNameInput}
          className="btn btn-primary"
        >
          {isRegistering ? (
            <>
              <span className="spinner-sm"></span>
              Registering...
            </>
          ) : (
            <>
              <span>➕</span>
              Add New Passkey
            </>
          )}
        </button>

        <button
          onClick={authenticateWithPasskey}
          disabled={isAuthenticating || !isWebAuthnSupported || passkeys.length === 0}
          className="btn btn-success"
        >
          {isAuthenticating ? (
            <>
              <span className="spinner-sm"></span>
              Authenticating...
            </>
          ) : (
            <>
              <span>🔓</span>
              Test Authentication
            </>
          )}
        </button>
      </div>

      {/* Name Input Modal */}
      {showNameInput && (
        <div className="name-input-modal">
          <div className="modal-icon">🏷️</div>
          <h3>Name Your Passkey</h3>
          <p>Give your passkey a memorable name to easily identify it later</p>

          <input
            type="text"
            value={passkeyName}
            onChange={(e) => setPasskeyName(e.target.value)}
            placeholder="e.g., My iPhone, Work Laptop, Home Computer"
            onKeyPress={(e) => e.key === 'Enter' && registerPasskey()}
            autoFocus
          />

          <div className="modal-buttons">
            <button onClick={cancelRegistration} className="btn btn-secondary">
              Cancel
            </button>
            <button
              onClick={registerPasskey}
              disabled={!passkeyName.trim() || isRegistering}
              className="btn btn-primary"
            >
              {isRegistering ? 'Creating...' : 'Create Passkey'}
            </button>
          </div>
        </div>
      )}

      {/* Status Messages */}
      {error && (
        <div className="alert alert-error">
          <div className="alert-icon">❌</div>
          <div className="alert-content">
            <p>{error}</p>
          </div>
          <button onClick={() => setError('')} className="alert-close">×</button>
        </div>
      )}

      {success && (
        <div className="alert alert-success">
          <div className="alert-icon">✅</div>
          <div className="alert-content">
            <p>{success}</p>
          </div>
          <button onClick={() => setSuccess('')} className="alert-close">×</button>
        </div>
      )}

      {/* Passkeys List */}
      <div className="passkeys-section">
        <div className="section-header">
          <h2>Your Passkeys</h2>
          <span className="badge">{passkeys.length}</span>
        </div>

        {passkeys.length === 0 ? (
          <div className="empty-state">
            <div className="empty-icon">🔐</div>
            <h3>No Passkeys Yet</h3>
            <p>Get started by adding your first passkey for secure, passwordless authentication</p>

            <div className="benefits">
              <div className="benefit">
                <span className="benefit-icon">🔒</span>
                <div>
                  <h4>Enhanced Security</h4>
                  <p>Cryptographic keys are much harder to steal than passwords</p>
                </div>
              </div>
              <div className="benefit">
                <span className="benefit-icon">⚡</span>
                <div>
                  <h4>Lightning Fast</h4>
                  <p>Sign in instantly with just a touch or click</p>
                </div>
              </div>
              <div className="benefit">
                <span className="benefit-icon">📱</span>
                <div>
                  <h4>Cross-Device Sync</h4>
                  <p>Your passkeys sync across all your devices</p>
                </div>
              </div>
            </div>
          </div>
        ) : (
          <div className="passkeys-list">
            {passkeys.map((passkey) => (
              <div key={passkey.id} className="passkey-card">
                <div className="passkey-icon">🔑</div>

                <div className="passkey-info">
                  <div className="passkey-header">
                    <h3>{passkey.name}</h3>
                    <span className="status-badge">Active</span>
                  </div>

                  <div className="passkey-details">
                    <div className="detail">
                      <span className="label">ID:</span>
                      <span className="value">{passkey.id.slice(-12)}</span>
                    </div>
                    {passkey.created_at && (
                      <div className="detail">
                        <span className="label">Created:</span>
                        <span className="value">{formatDate(passkey.created_at)}</span>
                      </div>
                    )}
                    {passkey.last_used_at && (
                      <div className="detail">
                        <span className="label">Last Used:</span>
                        <span className="value">{formatDate(passkey.last_used_at)}</span>
                      </div>
                    )}
                  </div>
                </div>

                <button
                  onClick={() => deletePasskey(passkey.id, passkey.name)}
                  className="btn btn-danger btn-sm"
                >
                  <span>🗑️</span>
                  Delete
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Styles */}
      <style jsx>{`
        .passkey-manager {
          max-width: 900px;
          margin: 0 auto;
          padding: 24px;
        }

        .header {
          text-align: center;
          margin-bottom: 32px;
        }

        .icon-badge {
          width: 64px;
          height: 64px;
          background: linear-gradient(135deg, #007bff 0%, #0056b3 100%);
          border-radius: 50%;
          display: flex;
          align-items: center;
          justify-content: center;
          margin: 0 auto 16px;
          box-shadow: 0 4px 12px rgba(0, 123, 255, 0.3);
        }

        .icon-badge span {
          font-size: 28px;
        }

        .header h1 {
          margin: 0 0 8px 0;
          color: #2d3748;
          font-size: 28px;
          font-weight: 700;
        }

        .header p {
          margin: 0;
          color: #718096;
          font-size: 16px;
        }

        .alert {
          padding: 16px 20px;
          border-radius: 12px;
          margin-bottom: 24px;
          display: flex;
          align-items: center;
          gap: 12px;
          position: relative;
        }

        .alert-warning {
          background: linear-gradient(135deg, #fff3cd 0%, #ffeaa7 100%);
          border: 1px solid #f39c12;
        }

        .alert-error {
          background: linear-gradient(135deg, #f8d7da 0%, #f5c6cb 100%);
          border: 1px solid #dc3545;
        }

        .alert-success {
          background: linear-gradient(135deg, #d4edda 0%, #c3e6cb 100%);
          border: 1px solid #28a745;
        }

        .alert-icon {
          font-size: 24px;
          flex-shrink: 0;
        }

        .alert-content {
          flex: 1;
        }

        .alert-content h3 {
          margin: 0 0 4px 0;
          font-size: 16px;
          font-weight: 600;
        }

        .alert-content p {
          margin: 0;
          font-size: 14px;
        }

        .alert-close {
          background: none;
          border: none;
          font-size: 24px;
          cursor: pointer;
          padding: 0;
          width: 24px;
          height: 24px;
          display: flex;
          align-items: center;
          justify-content: center;
          color: inherit;
          opacity: 0.6;
        }

        .alert-close:hover {
          opacity: 1;
        }

        .action-buttons {
          display: flex;
          gap: 16px;
          margin-bottom: 32px;
        }

        .btn {
          flex: 1;
          min-height: 48px;
          border: none;
          border-radius: 12px;
          cursor: pointer;
          font-size: 16px;
          font-weight: 600;
          display: flex;
          align-items: center;
          justify-content: center;
          gap: 8px;
          transition: all 0.2s ease;
          padding: 12px 24px;
        }

        .btn:disabled {
          cursor: not-allowed;
          opacity: 0.6;
        }

        .btn-primary {
          background: linear-gradient(135deg, #007bff 0%, #0056b3 100%);
          color: white;
          box-shadow: 0 4px 12px rgba(0, 123, 255, 0.3);
        }

        .btn-primary:hover:not(:disabled) {
          transform: translateY(-2px);
          box-shadow: 0 6px 16px rgba(0, 123, 255, 0.4);
        }

        .btn-success {
          background: linear-gradient(135deg, #28a745 0%, #1e7e34 100%);
          color: white;
          box-shadow: 0 4px 12px rgba(40, 167, 69, 0.3);
        }

        .btn-success:hover:not(:disabled) {
          transform: translateY(-2px);
          box-shadow: 0 6px 16px rgba(40, 167, 69, 0.4);
        }

        .btn-secondary {
          background: #6c757d;
          color: white;
        }

        .btn-secondary:hover:not(:disabled) {
          background: #5a6268;
        }

        .btn-danger {
          background: #dc3545;
          color: white;
        }

        .btn-danger:hover:not(:disabled) {
          background: #c82333;
        }

        .btn-sm {
          min-height: auto;
          padding: 8px 16px;
          font-size: 14px;
        }

        .name-input-modal {
          background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
          border: 1px solid #dee2e6;
          border-radius: 16px;
          padding: 24px;
          margin-bottom: 24px;
          box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
          text-align: center;
        }

        .modal-icon {
          font-size: 48px;
          margin-bottom: 12px;
        }

        .name-input-modal h3 {
          margin: 0 0 8px 0;
          color: #2d3748;
          font-size: 20px;
          font-weight: 600;
        }

        .name-input-modal p {
          margin: 0 0 20px 0;
          color: #718096;
          font-size: 14px;
        }

        .name-input-modal input {
          width: 100%;
          padding: 12px 16px;
          border: 2px solid #e9ecef;
          border-radius: 8px;
          font-size: 16px;
          margin-bottom: 20px;
          box-sizing: border-box;
        }

        .name-input-modal input:focus {
          outline: none;
          border-color: #007bff;
        }

        .modal-buttons {
          display: flex;
          gap: 12px;
          justify-content: center;
        }

        .modal-buttons .btn {
          flex: 0 1 auto;
          min-width: 120px;
        }

        .passkeys-section {
          margin-top: 32px;
        }

        .section-header {
          display: flex;
          align-items: center;
          justify-content: space-between;
          margin-bottom: 20px;
        }

        .section-header h2 {
          margin: 0;
          color: #2d3748;
          font-size: 22px;
          font-weight: 600;
        }

        .badge {
          background: #e9ecef;
          color: #495057;
          padding: 4px 12px;
          border-radius: 20px;
          font-size: 14px;
          font-weight: 500;
        }

        .empty-state {
          text-align: center;
          padding: 60px 40px;
          background: linear-gradient(135deg, #f8fafc 0%, #e2e8f0 100%);
          border-radius: 20px;
          border: 2px dashed #cbd5e0;
        }

        .empty-icon {
          font-size: 80px;
          margin-bottom: 20px;
        }

        .empty-state h3 {
          margin: 0 0 12px 0;
          color: #2d3748;
          font-size: 24px;
          font-weight: 700;
        }

        .empty-state > p {
          margin: 0 0 40px 0;
          color: #718096;
          font-size: 16px;
        }

        .benefits {
          display: grid;
          gap: 20px;
          max-width: 600px;
          margin: 0 auto;
          text-align: left;
        }

        .benefit {
          display: flex;
          gap: 16px;
          padding: 20px;
          background: white;
          border-radius: 12px;
          border: 1px solid #e2e8f0;
        }

        .benefit-icon {
          font-size: 32px;
          flex-shrink: 0;
        }

        .benefit h4 {
          margin: 0 0 4px 0;
          color: #2d3748;
          font-size: 16px;
          font-weight: 600;
        }

        .benefit p {
          margin: 0;
          color: #718096;
          font-size: 14px;
        }

        .passkeys-list {
          display: grid;
          gap: 16px;
        }

        .passkey-card {
          display: flex;
          align-items: center;
          gap: 16px;
          padding: 20px;
          background: linear-gradient(135deg, #ffffff 0%, #f8f9fa 100%);
          border: 1px solid #e9ecef;
          border-radius: 12px;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
          transition: all 0.2s ease;
        }

        .passkey-card:hover {
          transform: translateY(-2px);
          box-shadow: 0 4px 16px rgba(0, 0, 0, 0.12);
        }

        .passkey-icon {
          width: 48px;
          height: 48px;
          background: linear-gradient(135deg, #007bff 0%, #0056b3 100%);
          border-radius: 12px;
          display: flex;
          align-items: center;
          justify-content: center;
          font-size: 24px;
          flex-shrink: 0;
        }

        .passkey-info {
          flex: 1;
        }

        .passkey-header {
          display: flex;
          align-items: center;
          gap: 12px;
          margin-bottom: 8px;
        }

        .passkey-header h3 {
          margin: 0;
          color: #2d3748;
          font-size: 18px;
          font-weight: 600;
        }

        .status-badge {
          background: #d4edda;
          color: #155724;
          padding: 2px 8px;
          border-radius: 12px;
          font-size: 12px;
          font-weight: 500;
        }

        .passkey-details {
          display: flex;
          gap: 24px;
          flex-wrap: wrap;
        }

        .detail {
          font-size: 14px;
        }

        .detail .label {
          font-weight: 500;
          color: #4a5568;
          margin-right: 4px;
        }

        .detail .value {
          color: #718096;
        }

        .loading-container,
        .error-container {
          display: flex;
          flex-direction: column;
          justify-content: center;
          align-items: center;
          min-height: 300px;
          text-align: center;
        }

        .loading-container .icon,
        .error-container .icon {
          font-size: 64px;
          margin-bottom: 16px;
        }

        .error-container h2 {
          margin: 0 0 8px 0;
          color: #2d3748;
          font-size: 24px;
        }

        .error-container p {
          margin: 0;
          color: #718096;
          font-size: 16px;
        }

        .spinner {
          width: 40px;
          height: 40px;
          border: 4px solid #e9ecef;
          border-top: 4px solid #007bff;
          border-radius: 50%;
          animation: spin 1s linear infinite;
          margin-bottom: 16px;
        }

        .spinner-sm {
          width: 16px;
          height: 16px;
          border: 2px solid rgba(255, 255, 255, 0.3);
          border-top: 2px solid white;
          border-radius: 50%;
          animation: spin 0.8s linear infinite;
          display: inline-block;
        }

        @keyframes spin {
          0% { transform: rotate(0deg); }
          100% { transform: rotate(360deg); }
        }
      `}</style>
    </div>
  );
};

export default PasskeyManager;
