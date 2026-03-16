import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useNavigate } from 'react-router-dom';
import { apiClient } from '../api/client';
import Spinner from './Spinner';
import './Login.css';

const Login = () => {
  const [step, setStep] = useState(1); // 1 = email, 2 = auth method
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const [passkeyLoading, setPasskeyLoading] = useState(false);
  const [hasPasskeys, setHasPasskeys] = useState(false);
  const [checkingPasskeys, setCheckingPasskeys] = useState(false);
  const [isWebAuthnSupported, setIsWebAuthnSupported] = useState(false);

  const { login, passkeyLogin } = useAuth();
  const navigate = useNavigate();

  useEffect(() => {
    if (window.PublicKeyCredential) {
      setIsWebAuthnSupported(true);
    }
  }, []);

  const handleEmailSubmit = async (e) => {
    e.preventDefault();

    if (!email.trim()) {
      setError('Please enter your email address');
      return;
    }

    setError('');
    setCheckingPasskeys(true);

    try {
      const response = await apiClient.post('/webauthn/authenticate/start', {
        json: { email: email.trim() }
      });

      const data = await response.json();

      if (data.success && data.data && data.data.options) {
        setHasPasskeys(true);
      } else {
        setHasPasskeys(false);
      }
    } catch (err) {
      console.log('No passkeys found for user:', err);
      setHasPasskeys(false);
    } finally {
      setCheckingPasskeys(false);
      setStep(2);
    }
  };

  const handlePasswordSubmit = async (e) => {
    e.preventDefault();
    setError('');
    setLoading(true);

    const result = await login(email, password);
    setLoading(false);

    if (result.success) {
      navigate('/dashboard');
    } else {
      setError(result.error);
    }
  };

  const handlePasskeyAuthentication = async () => {
    setPasskeyLoading(true);
    setError('');

    try {
      const result = await passkeyLogin(email);

      if (result.success) {
        navigate('/dashboard');
      } else {
        if (result.error) {
          setError(result.error);
        }
      }
    } catch (error) {
      console.error('Passkey authentication error:', error);
      setError('Passkey authentication failed');
    } finally {
      setPasskeyLoading(false);
    }
  };

  const goBackToEmail = () => {
    setStep(1);
    setPassword('');
    setError('');
  };

  return (
    <div className="login-container">
      <div className="login-card">
        {/* Header */}
        <div className="login-header">
          <div className="login-icon">
            <span>🏦</span>
          </div>
          <h1>
            {step === 1 ? 'Welcome Back' : 'Choose Sign In Method'}
          </h1>
          <p>
            {step === 1 ? 'Enter your email to continue' : email}
          </p>
        </div>

        {/* Step 1: Email Entry */}
        {step === 1 && (
          <form onSubmit={handleEmailSubmit}>
            <div className="form-group">
              <label htmlFor="email">Email Address</label>
              <input
                type="email"
                id="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoFocus
                placeholder="you@example.com"
              />
            </div>

            {error && (
              <div className="error-message">
                <span>⚠️</span>
                <span>{error}</span>
              </div>
            )}

            <button
              type="submit"
              className="login-button"
              disabled={checkingPasskeys}
            >
              {checkingPasskeys ? (
                <>
                  <Spinner size="small" />
                  Checking account...
                </>
              ) : (
                'Next'
              )}
            </button>
          </form>
        )}

        {/* Step 2: Authentication Method Selection */}
        {step === 2 && (
          <div>
            {/* Passkey Option (if available) */}
            {hasPasskeys && isWebAuthnSupported && (
              <div>
                <div className="passkey-notice">
                  <div className="passkey-notice-icon">🔐</div>
                  <p className="passkey-notice-title">Passkey Available</p>
                  <p className="passkey-notice-description">
                    Sign in securely with biometrics
                  </p>
                </div>

                <button
                  onClick={handlePasskeyAuthentication}
                  className="passkey-button"
                  disabled={passkeyLoading}
                >
                  {passkeyLoading ? (
                    <>
                      <Spinner size="small" />
                      Authenticating...
                    </>
                  ) : (
                    <>
                      <span>✨</span>
                      Sign in with Passkey
                    </>
                  )}
                </button>

                {/* Divider */}
                <div className="divider">
                  <div className="divider-line"></div>
                  <span className="divider-text">or use password</span>
                </div>
              </div>
            )}

            {/* Password Option */}
            <form onSubmit={handlePasswordSubmit}>
              <div className="form-group">
                <label htmlFor="password">Password</label>
                <input
                  type="password"
                  id="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  required
                  autoFocus
                  placeholder="Enter your password"
                />
              </div>

              {error && (
                <div className="error-message">
                  <span>⚠️</span>
                  <span>{error}</span>
                </div>
              )}

              <button
                type="submit"
                className="login-button"
                disabled={loading}
              >
                {loading ? (
                  <>
                    <Spinner size="small" />
                    Signing In...
                  </>
                ) : (
                  'Sign In with Password'
                )}
              </button>

              <button
                type="button"
                onClick={goBackToEmail}
                className="back-button"
              >
                ← Back to email
              </button>
            </form>
          </div>
        )}

        {/* Footer */}
        {step === 1 && (
          <div className="login-footer">
            <p>
              Don't have an account?{' '}
              <a href="/register">Create one here</a>
            </p>
          </div>
        )}
      </div>
    </div>
  );
};

export default Login;
