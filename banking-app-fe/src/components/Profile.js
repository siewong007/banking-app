import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useNavigate } from 'react-router-dom';
import { apiClient } from '../api/client';
import './Profile.css';

// Helper function to get device/browser name
const getDeviceName = () => {
  const ua = navigator.userAgent;
  let deviceName = '';
  let browserName = '';

  // Detect device type
  if (/iPhone/.test(ua)) {
    deviceName = 'iPhone';
  } else if (/iPad/.test(ua)) {
    deviceName = 'iPad';
  } else if (/Mac/.test(ua)) {
    deviceName = 'Mac';
  } else if (/Android/.test(ua)) {
    deviceName = 'Android';
  } else if (/Windows/.test(ua)) {
    deviceName = 'Windows PC';
  } else if (/Linux/.test(ua)) {
    deviceName = 'Linux';
  } else {
    deviceName = 'Desktop';
  }

  // Detect browser
  if (/Chrome/.test(ua) && !/Edg/.test(ua)) {
    browserName = 'Chrome';
  } else if (/Safari/.test(ua) && !/Chrome/.test(ua)) {
    browserName = 'Safari';
  } else if (/Firefox/.test(ua)) {
    browserName = 'Firefox';
  } else if (/Edg/.test(ua)) {
    browserName = 'Edge';
  } else {
    browserName = 'Browser';
  }

  return `${deviceName} - ${browserName}`;
};

// Helper functions for WebAuthn
const arrayBufferToBase64Url = (buffer) => {
  const bytes = new Uint8Array(buffer);
  let binary = '';
  for (let i = 0; i < bytes.byteLength; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
};

const base64UrlToArrayBuffer = (base64Url) => {
  if (!base64Url || typeof base64Url !== 'string') {
    console.error('Invalid base64url input:', base64Url);
    throw new Error('Invalid base64url string: value is not a valid string');
  }

  // Convert base64url to base64
  let base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');

  // Add padding if needed
  const paddingNeeded = (4 - (base64.length % 4)) % 4;
  base64 += '='.repeat(paddingNeeded);

  try {
    const binary = atob(base64);
    const buffer = new ArrayBuffer(binary.length);
    const bytes = new Uint8Array(buffer);
    for (let i = 0; i < binary.length; i++) {
      bytes[i] = binary.charCodeAt(i);
    }
    return buffer;
  } catch (error) {
    console.error('Failed to decode base64url string:', base64Url, error);
    throw new Error(`Failed to decode base64url string: ${error.message}`);
  }
};

const Profile = () => {
  const { user, updateUser } = useAuth();
  const navigate = useNavigate();
  const [editing, setEditing] = useState(false);
  const [loading, setLoading] = useState(false);
  const [passkeys, setPasskeys] = useState([]);

  // Password change states
  const [showPasswordChange, setShowPasswordChange] = useState(false);
  const [nricVerified, setNricVerified] = useState(false);
  const [verificationNric, setVerificationNric] = useState('');

  const [formData, setFormData] = useState({
    first_name: '',
    last_name: '',
    email: '',
    phone: '',
    nric: '',
    date_of_birth: '',
    address: ''
  });

  const [passwordData, setPasswordData] = useState({
    current_password: '',
    new_password: '',
    confirm_password: ''
  });

  const [message, setMessage] = useState({ type: '', text: '' });

  useEffect(() => {
    if (user) {
      setFormData({
        first_name: user.first_name || '',
        last_name: user.last_name || '',
        email: user.email || '',
        phone: user.phone || '',
        nric: user.nric || '',
        date_of_birth: user.date_of_birth || '',
        address: user.address || ''
      });
    }
    fetchPasskeys();
  }, [user]);

  const fetchPasskeys = async () => {
    try {
      const response = await apiClient.get('/webauthn/passkeys');
      const result = await response.json();
      if (result.success) {
        setPasskeys(result.data || []);
      }
    } catch (error) {
      console.error('Error fetching passkeys:', error);
    }
  };

  const handleInputChange = (e) => {
    const { name, value } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: value
    }));
  };

  const handlePasswordChange = (e) => {
    const { name, value } = e.target;
    setPasswordData(prev => ({
      ...prev,
      [name]: value
    }));
  };

  const handleUpdateProfile = async (e) => {
    e.preventDefault();
    setLoading(true);
    setMessage({ type: '', text: '' });

    try {
      const response = await apiClient.put('/users/profile', { json: formData });
      const result = await response.json();

      if (result.success) {
        setMessage({ type: 'success', text: 'Profile updated successfully!' });
        setEditing(false);
        if (updateUser) {
          updateUser(result.data);
        }
      } else {
        setMessage({ type: 'error', text: result.message || 'Failed to update profile' });
      }
    } catch (error) {
      console.error('Error updating profile:', error);
      setMessage({ type: 'error', text: 'An error occurred while updating profile' });
    } finally {
      setLoading(false);
    }
  };

  const handleVerifyNric = (e) => {
    e.preventDefault();
    setMessage({ type: '', text: '' });

    if (!verificationNric) {
      setMessage({ type: 'error', text: 'Please enter your NRIC' });
      return;
    }

    if (verificationNric !== user.nric) {
      setMessage({ type: 'error', text: 'Invalid NRIC. Please enter the correct NRIC from your profile.' });
      return;
    }

    // NRIC verified, show password change form
    setNricVerified(true);
    setMessage({ type: 'success', text: 'NRIC verified. You can now change your password.' });
  };

  const handleSubmitPasswordChange = async (e) => {
    e.preventDefault();
    setLoading(true);
    setMessage({ type: '', text: '' });

    if (passwordData.new_password !== passwordData.confirm_password) {
      setMessage({ type: 'error', text: 'New passwords do not match' });
      setLoading(false);
      return;
    }

    if (passwordData.new_password.length < 8) {
      setMessage({ type: 'error', text: 'Password must be at least 8 characters long' });
      setLoading(false);
      return;
    }

    try {
      const response = await apiClient.put('/users/change-password', {
        json: {
          current_password: passwordData.current_password,
          new_password: passwordData.new_password
        }
      });
      const result = await response.json();

      if (result.success) {
        setMessage({ type: 'success', text: 'Password changed successfully!' });
        // Reset password change form
        setPasswordData({
          current_password: '',
          new_password: '',
          confirm_password: ''
        });
        setVerificationNric('');
        setNricVerified(false);
        setShowPasswordChange(false);
      } else {
        setMessage({ type: 'error', text: result.message || 'Failed to change password' });
      }
    } catch (error) {
      console.error('Error changing password:', error);
      setMessage({ type: 'error', text: 'An error occurred while changing password' });
    } finally {
      setLoading(false);
    }
  };

  const handleCancelPasswordChange = () => {
    setShowPasswordChange(false);
    setNricVerified(false);
    setVerificationNric('');
    setPasswordData({
      current_password: '',
      new_password: '',
      confirm_password: ''
    });
    setMessage({ type: '', text: '' });
  };

  const handleRegisterPasskey = async () => {
    setLoading(true);
    setMessage({ type: '', text: '' });

    try {
      // Request registration options from server
      const optionsResponse = await apiClient.post('/webauthn/register/start', { json: {} });
      const optionsResult = await optionsResponse.json();

      if (!optionsResult.success) {
        setMessage({ type: 'error', text: optionsResult.message || 'Failed to start passkey registration' });
        setLoading(false);
        return;
      }

      // Extract the challenge response which contains { challenge_id, options }
      const challengeResponse = optionsResult.data;
      const challengeId = challengeResponse.challenge_id;
      const options = challengeResponse.options; // This is the CreationChallengeResponse from webauthn-rs

      // Log the full response for debugging
      console.log('==================== WEBAUTHN DEBUG ====================');
      console.log('Full server response:', JSON.stringify(optionsResult, null, 2));
      console.log('Challenge ID:', challengeId);
      console.log('WebAuthn creation options:', JSON.stringify(options, null, 2));
      console.log('Options keys:', Object.keys(options));
      console.log('Has public_key?', 'public_key' in options);
      console.log('Has challenge?', 'challenge' in options);
      console.log('Has publicKey?', 'publicKey' in options);
      console.log('======================================================');

      // Prepare credential creation options with error handling
      let publicKeyCredentialCreationOptions;
      try {
        // CreationChallengeResponse from webauthn-rs can be in different formats
        // Try multiple possible structures
        let publicKey = null;

        // Option 1: { public_key: {...} }
        if (options.public_key) {
          publicKey = options.public_key;
          console.log('Found public_key structure');
        }
        // Option 2: Direct structure with challenge
        else if (options.challenge) {
          publicKey = options;
          console.log('Found direct challenge structure');
        }
        // Option 3: Nested in publicKey field
        else if (options.publicKey) {
          publicKey = options.publicKey;
          console.log('Found publicKey structure');
        }
        else {
          console.error('Unknown options structure:', options);
          throw new Error('Unknown server response format. Check console for details.');
        }

        // Extract challenge
        const challenge = publicKey.challenge;
        if (!challenge) {
          console.error('No challenge in publicKey:', publicKey);
          throw new Error('No challenge found in server response');
        }

        // Extract user data
        const userInfo = publicKey.user || publicKey.User;
        if (!userInfo || !userInfo.id) {
          console.error('No user data in publicKey:', publicKey);
          throw new Error('No user data found in server response');
        }

        console.log('Converting challenge:', challenge);
        console.log('Converting user ID:', userInfo.id);

        // Build the credential creation options
        publicKeyCredentialCreationOptions = {
          challenge: base64UrlToArrayBuffer(challenge),
          rp: publicKey.rp || publicKey.relyingParty || {
            name: 'Banking System',
            id: window.location.hostname
          },
          user: {
            id: base64UrlToArrayBuffer(userInfo.id),
            name: userInfo.name || user?.email || 'user',
            displayName: userInfo.display_name || userInfo.displayName || userInfo.name || user?.first_name || 'User',
          },
          pubKeyCredParams: publicKey.pub_key_cred_params || publicKey.pubKeyCredParams || [
            { type: 'public-key', alg: -7 },  // ES256
            { type: 'public-key', alg: -257 } // RS256
          ],
          authenticatorSelection: publicKey.authenticator_selection || publicKey.authenticatorSelection || {
            authenticatorAttachment: 'platform',
            requireResidentKey: false,
            userVerification: 'preferred'
          },
          timeout: publicKey.timeout || 60000,
          attestation: publicKey.attestation || 'none',
          excludeCredentials: publicKey.exclude_credentials || publicKey.excludeCredentials || [],
        };

        console.log('Successfully prepared credential creation options:', publicKeyCredentialCreationOptions);
      } catch (conversionError) {
        console.error('Failed to convert WebAuthn options:', conversionError);
        console.error('Full error stack:', conversionError.stack);
        setMessage({ type: 'error', text: `Failed to prepare passkey: ${conversionError.message}` });
        setLoading(false);
        return;
      }

      // Create credential using WebAuthn API
      const credential = await navigator.credentials.create({
        publicKey: publicKeyCredentialCreationOptions,
      });

      if (!credential) {
        setMessage({ type: 'error', text: 'Failed to create passkey' });
        setLoading(false);
        return;
      }

      // Prepare credential for server
      const credentialData = {
        id: credential.id,
        rawId: arrayBufferToBase64Url(credential.rawId),
        type: credential.type,
        response: {
          clientDataJSON: arrayBufferToBase64Url(credential.response.clientDataJSON),
          attestationObject: arrayBufferToBase64Url(credential.response.attestationObject),
        },
      };

      // Generate passkey name using device and date
      const deviceName = getDeviceName();
      const passkeyName = `${deviceName} - ${new Date().toLocaleDateString('en-US', {
        month: 'short',
        day: 'numeric',
        year: 'numeric'
      })}`;

      // Send credential to server with challenge_id
      console.log('Sending credential to server:', {
        challenge_id: challengeId,
        credential: credentialData,
        name: passkeyName,
      });

      const finishResponse = await apiClient.post('/webauthn/register/finish', {
        json: {
          challenge_id: challengeId,
          credential: credentialData,
          name: passkeyName,
        }
      });

      const finishResult = await finishResponse.json();

      if (finishResult.success) {
        setMessage({ type: 'success', text: 'Passkey registered successfully!' });
        fetchPasskeys();
      } else {
        setMessage({ type: 'error', text: finishResult.message || 'Failed to complete passkey registration' });
      }
    } catch (error) {
      console.error('Error registering passkey:', error);
      setMessage({ type: 'error', text: error.message || 'An error occurred while registering passkey' });
    } finally {
      setLoading(false);
    }
  };

  const handleDeletePasskey = async (passkeyId) => {
    if (!window.confirm('Are you sure you want to delete this passkey?')) {
      return;
    }

    setLoading(true);
    setMessage({ type: '', text: '' });

    try {
      const response = await apiClient.delete(`/webauthn/passkeys/${passkeyId}`);
      const result = await response.json();

      if (result.success) {
        setMessage({ type: 'success', text: 'Passkey deleted successfully!' });
        fetchPasskeys();
      } else {
        setMessage({ type: 'error', text: result.message || 'Failed to delete passkey' });
      }
    } catch (error) {
      console.error('Error deleting passkey:', error);
      setMessage({ type: 'error', text: 'An error occurred while deleting passkey' });
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="profile-container">
      <div className="back-navigation">
        <button onClick={() => navigate('/dashboard')} className="back-button">
          ← Back to Dashboard
        </button>
      </div>

      <header className="profile-header">
        <h1>Profile Settings</h1>
        <p>Manage your account information and preferences</p>
      </header>

      {message.text && (
        <div className={`message ${message.type}`}>
          {message.text}
        </div>
      )}

      <div className="profile-content">
        {/* Profile Information Section */}
        <div className="profile-section">
          <div className="section-header">
            <h2>Personal Information</h2>
            {!editing && (
              <button
                className="edit-button"
                onClick={() => setEditing(true)}
              >
                Edit
              </button>
            )}
          </div>

          <form onSubmit={handleUpdateProfile} className="profile-form">
            <div className="form-row">
              <div className="form-group">
                <label htmlFor="first_name">First Name</label>
                <input
                  type="text"
                  id="first_name"
                  name="first_name"
                  value={formData.first_name}
                  onChange={handleInputChange}
                  disabled={!editing}
                  required
                />
              </div>

              <div className="form-group">
                <label htmlFor="last_name">Last Name</label>
                <input
                  type="text"
                  id="last_name"
                  name="last_name"
                  value={formData.last_name}
                  onChange={handleInputChange}
                  disabled={!editing}
                  required
                />
              </div>
            </div>

            <div className="form-group">
              <label htmlFor="email">Email</label>
              <input
                type="email"
                id="email"
                name="email"
                value={formData.email}
                onChange={handleInputChange}
                disabled={true}
              />
              <small className="form-hint">Email cannot be changed</small>
            </div>

            <div className="form-row">
              <div className="form-group">
                <label htmlFor="nric">NRIC</label>
                <input
                  type="text"
                  id="nric"
                  name="nric"
                  value={formData.nric}
                  onChange={handleInputChange}
                  disabled={!editing}
                  maxLength="20"
                />
                <small className="form-hint">Required for password changes</small>
              </div>

              <div className="form-group">
                <label htmlFor="phone">Phone</label>
                <input
                  type="tel"
                  id="phone"
                  name="phone"
                  value={formData.phone}
                  onChange={handleInputChange}
                  disabled={!editing}
                />
              </div>
            </div>

            <div className="form-group">
              <label htmlFor="date_of_birth">Date of Birth</label>
              <input
                type="date"
                id="date_of_birth"
                name="date_of_birth"
                value={formData.date_of_birth}
                onChange={handleInputChange}
                disabled={!editing}
              />
            </div>

            <div className="form-group">
              <label htmlFor="address">Address</label>
              <textarea
                id="address"
                name="address"
                value={formData.address}
                onChange={handleInputChange}
                disabled={!editing}
                rows="3"
              />
            </div>

            {editing && (
              <div className="form-actions">
                <button
                  type="button"
                  className="cancel-button"
                  onClick={() => {
                    setEditing(false);
                    setFormData({
                      first_name: user.first_name || '',
                      last_name: user.last_name || '',
                      email: user.email || '',
                      phone: user.phone || '',
                      nric: user.nric || '',
                      date_of_birth: user.date_of_birth || '',
                      address: user.address || ''
                    });
                  }}
                  disabled={loading}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="save-button"
                  disabled={loading}
                >
                  {loading ? 'Saving...' : 'Save Changes'}
                </button>
              </div>
            )}
          </form>
        </div>

        {/* Account Details Section */}
        <div className="profile-section">
          <div className="section-header">
            <h2>Account Details</h2>
          </div>

          <div className="account-info">
            <div className="info-item">
              <span className="info-label">Role</span>
              <span className="info-value">{user?.role || 'User'}</span>
            </div>
            <div className="info-item">
              <span className="info-label">Account Status</span>
              <span className={`info-value status ${user?.is_active ? 'active' : 'inactive'}`}>
                {user?.is_active ? 'Active' : 'Inactive'}
              </span>
            </div>
            <div className="info-item">
              <span className="info-label">Verified</span>
              <span className={`info-value status ${user?.is_verified ? 'verified' : 'unverified'}`}>
                {user?.is_verified ? 'Verified' : 'Unverified'}
              </span>
            </div>
            <div className="info-item">
              <span className="info-label">Member Since</span>
              <span className="info-value">
                {user?.created_at ? new Date(user.created_at).toLocaleDateString('en-US', {
                  month: 'long',
                  day: 'numeric',
                  year: 'numeric'
                }) : 'N/A'}
              </span>
            </div>
          </div>
        </div>

        {/* Passkey Management Section */}
        <div className="profile-section">
          <div className="section-header">
            <h2>Passkey Management</h2>
            <button
              className="edit-button"
              onClick={handleRegisterPasskey}
              disabled={loading}
            >
              + Add Passkey
            </button>
          </div>

          {passkeys.length === 0 ? (
            <div className="empty-passkeys">
              <p>No passkeys registered. Add a passkey for secure, passwordless authentication.</p>
            </div>
          ) : (
            <div className="passkeys-list">
              {passkeys.map((passkey) => (
                <div key={passkey.id} className="passkey-item">
                  <div className="passkey-info">
                    <div className="passkey-name">{passkey.name || 'Passkey'}</div>
                    <div className="passkey-details">
                      <span className="passkey-date">
                        Created: {new Date(passkey.created_at).toLocaleDateString('en-US', {
                          month: 'short',
                          day: 'numeric',
                          year: 'numeric'
                        })}
                      </span>
                      {passkey.last_used_at && (
                        <span className="passkey-date">
                          Last used: {new Date(passkey.last_used_at).toLocaleDateString('en-US', {
                            month: 'short',
                            day: 'numeric',
                            year: 'numeric'
                          })}
                        </span>
                      )}
                    </div>
                  </div>
                  <button
                    className="delete-passkey-button"
                    onClick={() => handleDeletePasskey(passkey.id)}
                    disabled={loading}
                  >
                    Delete
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Change Password Section */}
        <div className="profile-section">
          <div className="section-header">
            <h2>Change Password</h2>
          </div>

          {!showPasswordChange ? (
            <div className="password-change-prompt">
              <p>To change your password, you must first verify your NRIC for security.</p>
              <button
                className="edit-button"
                onClick={() => setShowPasswordChange(true)}
              >
                Change Password
              </button>
            </div>
          ) : !nricVerified ? (
            <div>
              <div className="security-notice">
                <strong>Security Verification:</strong> Please enter your NRIC to proceed with changing your password
              </div>

              <form onSubmit={handleVerifyNric} className="profile-form">
                <div className="form-group">
                  <label htmlFor="nric_verify">NRIC (for verification)</label>
                  <input
                    type="text"
                    id="nric_verify"
                    value={verificationNric}
                    onChange={(e) => setVerificationNric(e.target.value)}
                    required
                    maxLength="20"
                    placeholder="Enter your NRIC"
                    autoFocus
                  />
                  <small className="form-hint">
                    Enter the NRIC from your profile: {user.nric ? user.nric.substring(0, 2) + '****' + user.nric.substring(user.nric.length - 1) : 'Not set'}
                  </small>
                </div>

                <div className="form-actions">
                  <button
                    type="button"
                    className="cancel-button"
                    onClick={handleCancelPasswordChange}
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="save-button"
                  >
                    Verify NRIC
                  </button>
                </div>
              </form>
            </div>
          ) : (
            <div>
              <div className="security-notice">
                <strong>✓ NRIC Verified</strong> - You can now change your password
              </div>

              <form onSubmit={handleSubmitPasswordChange} className="profile-form">
                <div className="form-group">
                  <label htmlFor="current_password">Current Password</label>
                  <input
                    type="password"
                    id="current_password"
                    name="current_password"
                    value={passwordData.current_password}
                    onChange={handlePasswordChange}
                    required
                    autoFocus
                  />
                </div>

                <div className="form-group">
                  <label htmlFor="new_password">New Password</label>
                  <input
                    type="password"
                    id="new_password"
                    name="new_password"
                    value={passwordData.new_password}
                    onChange={handlePasswordChange}
                    required
                    minLength="8"
                  />
                  <small className="form-hint">Must be at least 8 characters</small>
                </div>

                <div className="form-group">
                  <label htmlFor="confirm_password">Confirm New Password</label>
                  <input
                    type="password"
                    id="confirm_password"
                    name="confirm_password"
                    value={passwordData.confirm_password}
                    onChange={handlePasswordChange}
                    required
                    minLength="8"
                  />
                </div>

                <div className="form-actions">
                  <button
                    type="button"
                    className="cancel-button"
                    onClick={handleCancelPasswordChange}
                    disabled={loading}
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="save-button"
                    disabled={loading}
                  >
                    {loading ? 'Changing Password...' : 'Change Password'}
                  </button>
                </div>
              </form>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default Profile;
