import React, { useState, useEffect } from 'react';
import { useAuth } from '../../contexts/AuthContext';
import { api } from '../../api/client';
import './PasskeyPrompt.css';

const PasskeyPrompt = () => {
  const { user, registerPasskey } = useAuth();
  const [hasPasskey, setHasPasskey] = useState(false);
  const [loading, setLoading] = useState(true);
  const [registering, setRegistering] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');
  const [passkeyName, setPasskeyName] = useState('');
  const [showNameInput, setShowNameInput] = useState(false);

  // Check if user has passkeys
  useEffect(() => {
    const checkPasskeyStatus = async () => {
      if (!user) {
        setLoading(false);
        return;
      }

      try {
        // Check if dismissed in this session
        const dismissedKey = `passkey_prompt_dismissed_${user.id}`;
        const isDismissed = sessionStorage.getItem(dismissedKey);
        if (isDismissed) {
          setDismissed(true);
          setLoading(false);
          return;
        }

        // Check if user has passkeys
        const response = await api.webauthn.getPasskeyStatus();
        const status = response.data;

        if (status.has_passkeys) {
          setHasPasskey(true);
          setDismissed(true); // Don't show if already has passkey
        }
      } catch (err) {
        console.error('Error checking passkey status:', err);
      } finally {
        setLoading(false);
      }
    };

    checkPasskeyStatus();
  }, [user]);

  const handleRegisterPasskey = async () => {
    if (!showNameInput) {
      setShowNameInput(true);
      return;
    }

    if (!passkeyName.trim()) {
      setError('Please enter a name for your passkey');
      return;
    }

    setRegistering(true);
    setError('');
    setSuccess('');

    try {
      const result = await registerPasskey(passkeyName.trim());

      if (result.success) {
        setSuccess('Passkey registered successfully! You can now use biometric authentication.');
        setHasPasskey(true);
        setTimeout(() => {
          setDismissed(true);
        }, 3000);
      } else {
        setError(result.error || 'Failed to register passkey');
      }
    } catch (err) {
      setError(err.message || 'Failed to register passkey');
    } finally {
      setRegistering(false);
    }
  };

  const handleDismiss = () => {
    if (user) {
      const dismissedKey = `passkey_prompt_dismissed_${user.id}`;
      sessionStorage.setItem(dismissedKey, 'true');
    }
    setDismissed(true);
  };

  // Check if browser supports WebAuthn
  const isWebAuthnSupported = () => {
    return window.PublicKeyCredential !== undefined;
  };

  if (loading || dismissed || hasPasskey || !user || !isWebAuthnSupported()) {
    return null;
  }

  return (
    <div className="passkey-prompt">
      <div className="passkey-prompt-content">
        <button className="passkey-prompt-close" onClick={handleDismiss}>
          ×
        </button>

        <div className="passkey-prompt-icon">🔐</div>

        <div className="passkey-prompt-header">
          <h3>Secure Your Account with Passkey</h3>
          <p>
            Use biometric authentication (Face ID, Touch ID, or fingerprint) for faster and more secure logins.
          </p>
        </div>

        {error && (
          <div className="passkey-prompt-error">
            <span className="error-icon">⚠️</span>
            {error}
          </div>
        )}

        {success && (
          <div className="passkey-prompt-success">
            <span className="success-icon">✅</span>
            {success}
          </div>
        )}

        <div className="passkey-prompt-features">
          <div className="feature-item">
            <span className="feature-icon">⚡</span>
            <span>Faster login with biometrics</span>
          </div>
          <div className="feature-item">
            <span className="feature-icon">🔒</span>
            <span>More secure than passwords</span>
          </div>
          <div className="feature-item">
            <span className="feature-icon">📱</span>
            <span>Works across all your devices</span>
          </div>
        </div>

        {showNameInput && (
          <div className="passkey-name-input-group">
            <label htmlFor="passkey-name">Passkey Name</label>
            <input
              id="passkey-name"
              type="text"
              placeholder="e.g., MacBook Touch ID, iPhone Face ID"
              value={passkeyName}
              onChange={(e) => setPasskeyName(e.target.value)}
              disabled={registering}
              autoFocus
            />
          </div>
        )}

        <div className="passkey-prompt-actions">
          <button
            className="passkey-prompt-btn passkey-prompt-btn-primary"
            onClick={handleRegisterPasskey}
            disabled={registering}
          >
            {registering ? (
              <>
                <span className="spinner-small"></span>
                Registering...
              </>
            ) : showNameInput ? (
              'Complete Registration'
            ) : (
              'Set Up Passkey'
            )}
          </button>
          {!showNameInput && (
            <button
              className="passkey-prompt-btn passkey-prompt-btn-secondary"
              onClick={handleDismiss}
            >
              Maybe Later
            </button>
          )}
          {showNameInput && (
            <button
              className="passkey-prompt-btn passkey-prompt-btn-secondary"
              onClick={() => setShowNameInput(false)}
              disabled={registering}
            >
              Back
            </button>
          )}
        </div>

        <div className="passkey-prompt-help">
          <p className="help-text">
            Your passkey is stored securely on your device and never shared.
          </p>
        </div>
      </div>
    </div>
  );
};

export default PasskeyPrompt;
