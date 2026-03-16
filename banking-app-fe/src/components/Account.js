import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useNavigate } from 'react-router-dom';
import { api } from '../api/client';
import PasskeyManager from './PasskeyManager';

const Account = () => {
  const { user, logout, isAuthenticated } = useAuth();
  const navigate = useNavigate();
  const [accounts, setAccounts] = useState([]);
  const [loading, setLoading] = useState(true);
  const [activeTab, setActiveTab] = useState('profile');
  const [showWelcomeMessage, setShowWelcomeMessage] = useState(false);
  const [isEditingProfile, setIsEditingProfile] = useState(false);
  const [profileForm, setProfileForm] = useState({
    first_name: '',
    last_name: '',
    phone: '',
    address: '',
  });
  const [profileLoading, setProfileLoading] = useState(false);
  const [profileError, setProfileError] = useState('');

  const handleEditProfileToggle = () => {
    if (!isEditingProfile) {
      // Initialize form with current user data
      setProfileForm({
        first_name: user?.first_name || '',
        last_name: user?.last_name || '',
        phone: user?.phone || '',
        address: user?.address || '',
      });
    }
    setIsEditingProfile(!isEditingProfile);
    setProfileError('');
  };

  const handleProfileFormChange = (e) => {
    setProfileForm({
      ...profileForm,
      [e.target.name]: e.target.value,
    });
  };

  const handleProfileUpdate = async (e) => {
    e.preventDefault();
    setProfileLoading(true);
    setProfileError('');

    try {
      // Only send fields that have values
      const updateData = {};
      Object.keys(profileForm).forEach(key => {
        if (profileForm[key].trim()) {
          updateData[key] = profileForm[key];
        }
      });

      await api.users.updateProfile(updateData);
      setIsEditingProfile(false);
    } catch (error) {
      setProfileError(error.message || 'Failed to update profile');
    } finally {
      setProfileLoading(false);
    }
  };

  useEffect(() => {
    fetchAccounts();

    // Check if user came from passkey registration
    const cameFromPasskeyRegistration = sessionStorage.getItem('cameFromPasskeyRegistration');
    if (cameFromPasskeyRegistration) {
      setActiveTab('security');
      setShowWelcomeMessage(true);
      sessionStorage.removeItem('cameFromPasskeyRegistration');

      // Auto-hide welcome message after 5 seconds
      setTimeout(() => {
        setShowWelcomeMessage(false);
      }, 5000);
    }
  }, []);

  const fetchAccounts = async () => {
    try {
      const response = await api.accounts.getAll();
      // Backend returns { success, data, message } structure
      const accountsData = response.data.data || [];
      setAccounts(Array.isArray(accountsData) ? accountsData : []);
    } catch (error) {
      console.error('Error fetching accounts:', error);
      setAccounts([]); // Ensure accounts is always an array
    } finally {
      setLoading(false);
    }
  };

  const handleLogout = async () => {
    await logout();
    navigate('/login');
  };

  if (loading) return <div>Loading...</div>;

  if (!isAuthenticated) {
    return <div>Please log in to access your account settings.</div>;
  }

  return (
    <div style={{
      minHeight: '100vh',
      backgroundColor: '#f8fafc',
      padding: '24px'
    }}>
      <div style={{
        maxWidth: '1200px',
        margin: '0 auto',
        backgroundColor: '#ffffff',
        borderRadius: '16px',
        boxShadow: '0 4px 20px rgba(0, 0, 0, 0.08)',
        border: '1px solid #e9ecef',
        overflow: 'hidden'
      }}>
        {/* Header */}
        <div style={{
          background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)',
          padding: '32px 24px',
          color: 'white',
          position: 'relative'
        }}>
          <div style={{
            position: 'absolute',
            top: '24px',
            right: '24px',
            display: 'flex',
            gap: '12px'
          }}>
            <button
              onClick={() => navigate('/dashboard')}
              style={{
                backgroundColor: 'rgba(255, 255, 255, 0.2)',
                color: 'white',
                border: '1px solid rgba(255, 255, 255, 0.3)',
                padding: '8px 16px',
                borderRadius: '8px',
                cursor: 'pointer',
                fontSize: '14px',
                fontWeight: '500',
                backdropFilter: 'blur(10px)',
                transition: 'all 0.2s ease'
              }}
              onMouseEnter={(e) => e.target.style.backgroundColor = 'rgba(255, 255, 255, 0.3)'}
              onMouseLeave={(e) => e.target.style.backgroundColor = 'rgba(255, 255, 255, 0.2)'}
            >
              ← Back to Dashboard
            </button>
            <button
              onClick={handleLogout}
              style={{
                backgroundColor: 'rgba(220, 53, 69, 0.8)',
                color: 'white',
                border: 'none',
                padding: '8px 16px',
                borderRadius: '8px',
                cursor: 'pointer',
                fontSize: '14px',
                fontWeight: '500',
                transition: 'all 0.2s ease'
              }}
              onMouseEnter={(e) => e.target.style.backgroundColor = 'rgba(220, 53, 69, 1)'}
              onMouseLeave={(e) => e.target.style.backgroundColor = 'rgba(220, 53, 69, 0.8)'}
            >
              Logout
            </button>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '20px' }}>
            <div style={{
              width: '80px',
              height: '80px',
              backgroundColor: 'rgba(255, 255, 255, 0.2)',
              borderRadius: '50%',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              backdropFilter: 'blur(10px)',
              border: '2px solid rgba(255, 255, 255, 0.3)'
            }}>
              <span style={{ fontSize: '32px' }}>👤</span>
            </div>
            <div>
              <h1 style={{
                margin: '0 0 8px 0',
                fontSize: '32px',
                fontWeight: '700',
                textShadow: '0 2px 4px rgba(0, 0, 0, 0.1)'
              }}>
                My Account
              </h1>
              <p style={{
                margin: 0,
                fontSize: '16px',
                opacity: 0.9,
                fontWeight: '400'
              }}>
                Manage your profile, security settings, and banking accounts
              </p>
            </div>
          </div>
        </div>

        {/* Tab Navigation */}
        <div style={{
          backgroundColor: '#f8fafc',
          borderBottom: '1px solid #e9ecef',
          padding: '0 24px'
        }}>
          <div style={{
            display: 'flex',
            gap: '0',
            maxWidth: '600px'
          }}>
            <button
              onClick={() => setActiveTab('profile')}
              style={{
                padding: '16px 24px',
                border: 'none',
                backgroundColor: activeTab === 'profile' ? '#ffffff' : 'transparent',
                color: activeTab === 'profile' ? '#667eea' : '#718096',
                borderBottom: activeTab === 'profile' ? '3px solid #667eea' : '3px solid transparent',
                cursor: 'pointer',
                fontSize: '16px',
                fontWeight: '600',
                transition: 'all 0.2s ease',
                position: 'relative'
              }}
            >
              <span style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <span>👤</span>
                Profile
              </span>
            </button>
            <button
              onClick={() => setActiveTab('security')}
              style={{
                padding: '16px 24px',
                border: 'none',
                backgroundColor: activeTab === 'security' ? '#ffffff' : 'transparent',
                color: activeTab === 'security' ? '#667eea' : '#718096',
                borderBottom: activeTab === 'security' ? '3px solid #667eea' : '3px solid transparent',
                cursor: 'pointer',
                fontSize: '16px',
                fontWeight: '600',
                transition: 'all 0.2s ease'
              }}
            >
              <span style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <span>🔐</span>
                Security
              </span>
            </button>
            <button
              onClick={() => setActiveTab('accounts')}
              style={{
                padding: '16px 24px',
                border: 'none',
                backgroundColor: activeTab === 'accounts' ? '#ffffff' : 'transparent',
                color: activeTab === 'accounts' ? '#667eea' : '#718096',
                borderBottom: activeTab === 'accounts' ? '3px solid #667eea' : '3px solid transparent',
                cursor: 'pointer',
                fontSize: '16px',
                fontWeight: '600',
                transition: 'all 0.2s ease'
              }}
            >
              <span style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <span>💳</span>
                Accounts
              </span>
            </button>
          </div>
        </div>

        {/* Tab Content */}
        <div style={{ padding: '32px 24px' }}>
          {activeTab === 'profile' && (
            <div>
              <div style={{ marginBottom: '24px' }}>
                <h2 style={{
                  margin: '0 0 8px 0',
                  color: '#2d3748',
                  fontSize: '24px',
                  fontWeight: '600'
                }}>
                  Profile Information
                </h2>
                <p style={{ margin: 0, color: '#718096', fontSize: '16px' }}>
                  Your personal account details and information
                </p>
              </div>

              <div style={{
                background: 'linear-gradient(135deg, #ffffff 0%, #f8fafc 100%)',
                padding: '32px',
                borderRadius: '12px',
                border: '1px solid #e9ecef',
                boxShadow: '0 4px 12px rgba(0, 0, 0, 0.05)'
              }}>
                <div style={{
                  display: 'grid',
                  gap: '24px',
                  maxWidth: '600px'
                }}>
                  <div style={{
                    display: 'flex',
                    alignItems: 'center',
                    padding: '20px',
                    backgroundColor: '#ffffff',
                    borderRadius: '8px',
                    border: '1px solid #e9ecef'
                  }}>
                    <div style={{
                      width: '48px',
                      height: '48px',
                      backgroundColor: '#667eea',
                      borderRadius: '50%',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      marginRight: '16px',
                      flexShrink: 0
                    }}>
                      <span style={{ fontSize: '20px', color: 'white' }}>👤</span>
                    </div>
                    <div style={{ flex: 1 }}>
                      <label style={{
                        display: 'block',
                        fontSize: '12px',
                        fontWeight: '600',
                        color: '#718096',
                        textTransform: 'uppercase',
                        letterSpacing: '0.5px',
                        marginBottom: '4px'
                      }}>
                        Full Name
                      </label>
                      <span style={{
                        fontSize: '16px',
                        fontWeight: '500',
                        color: '#2d3748'
                      }}>
                        {user?.first_name && user?.last_name
                          ? `${user.first_name} ${user.last_name}`
                          : 'N/A'}
                      </span>
                    </div>
                  </div>

                  <div style={{
                    display: 'flex',
                    alignItems: 'center',
                    padding: '20px',
                    backgroundColor: '#ffffff',
                    borderRadius: '8px',
                    border: '1px solid #e9ecef'
                  }}>
                    <div style={{
                      width: '48px',
                      height: '48px',
                      backgroundColor: '#48bb78',
                      borderRadius: '50%',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      marginRight: '16px',
                      flexShrink: 0
                    }}>
                      <span style={{ fontSize: '20px', color: 'white' }}>✉️</span>
                    </div>
                    <div style={{ flex: 1 }}>
                      <label style={{
                        display: 'block',
                        fontSize: '12px',
                        fontWeight: '600',
                        color: '#718096',
                        textTransform: 'uppercase',
                        letterSpacing: '0.5px',
                        marginBottom: '4px'
                      }}>
                        Email Address
                      </label>
                      <span style={{
                        fontSize: '16px',
                        fontWeight: '500',
                        color: '#2d3748'
                      }}>
                        {user?.email || 'N/A'}
                      </span>
                    </div>
                  </div>

                  <div style={{
                    display: 'flex',
                    alignItems: 'center',
                    padding: '20px',
                    backgroundColor: '#ffffff',
                    borderRadius: '8px',
                    border: '1px solid #e9ecef'
                  }}>
                    <div style={{
                      width: '48px',
                      height: '48px',
                      backgroundColor: '#ed8936',
                      borderRadius: '50%',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      marginRight: '16px',
                      flexShrink: 0
                    }}>
                      <span style={{ fontSize: '20px', color: 'white' }}>📅</span>
                    </div>
                    <div style={{ flex: 1 }}>
                      <label style={{
                        display: 'block',
                        fontSize: '12px',
                        fontWeight: '600',
                        color: '#718096',
                        textTransform: 'uppercase',
                        letterSpacing: '0.5px',
                        marginBottom: '4px'
                      }}>
                        Account Created
                      </label>
                      <span style={{
                        fontSize: '16px',
                        fontWeight: '500',
                        color: '#2d3748'
                      }}>
                        {user?.created_at ? new Date(user.created_at).toLocaleString('en-US', {
                          year: 'numeric',
                          month: 'long',
                          day: 'numeric',
                          hour: '2-digit',
                          minute: '2-digit'
                        }) : 'N/A'}
                      </span>
                    </div>
                  </div>

                  <div style={{
                    display: 'flex',
                    alignItems: 'center',
                    padding: '20px',
                    backgroundColor: '#ffffff',
                    borderRadius: '8px',
                    border: '1px solid #e9ecef'
                  }}>
                    <div style={{
                      width: '48px',
                      height: '48px',
                      backgroundColor: '#9f7aea',
                      borderRadius: '50%',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      marginRight: '16px',
                      flexShrink: 0
                    }}>
                      <span style={{ fontSize: '20px', color: 'white' }}>🕒</span>
                    </div>
                    <div style={{ flex: 1 }}>
                      <label style={{
                        display: 'block',
                        fontSize: '12px',
                        fontWeight: '600',
                        color: '#718096',
                        textTransform: 'uppercase',
                        letterSpacing: '0.5px',
                        marginBottom: '4px'
                      }}>
                        Last Updated
                      </label>
                      <span style={{
                        fontSize: '16px',
                        fontWeight: '500',
                        color: '#2d3748'
                      }}>
                        {user?.updated_at ? new Date(user.updated_at).toLocaleString('en-US', {
                          year: 'numeric',
                          month: 'short',
                          day: 'numeric',
                          hour: '2-digit',
                          minute: '2-digit'
                        }) : 'N/A'}
                      </span>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'security' && (
            <div>
              <div style={{ marginBottom: '24px' }}>
                <h2 style={{
                  margin: '0 0 8px 0',
                  color: '#2d3748',
                  fontSize: '24px',
                  fontWeight: '600'
                }}>
                  Security Settings
                </h2>
                <p style={{ margin: 0, color: '#718096', fontSize: '16px' }}>
                  Manage your passkeys and security preferences
                </p>
              </div>

              {/* Welcome message for new passkey users */}
              {showWelcomeMessage && (
                <div style={{
                  background: 'linear-gradient(135deg, #d4edda 0%, #c3e6cb 100%)',
                  border: '1px solid #28a745',
                  borderRadius: '12px',
                  padding: '20px 24px',
                  marginBottom: '24px',
                  display: 'flex',
                  alignItems: 'center',
                  gap: '16px',
                  boxShadow: '0 4px 12px rgba(40, 167, 69, 0.15)'
                }}>
                  <div style={{
                    width: '48px',
                    height: '48px',
                    backgroundColor: '#28a745',
                    borderRadius: '50%',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    flexShrink: 0
                  }}>
                    <span style={{ fontSize: '24px', color: 'white' }}>🎉</span>
                  </div>
                  <div style={{ flex: 1 }}>
                    <h3 style={{
                      margin: '0 0 8px 0',
                      color: '#155724',
                      fontSize: '18px',
                      fontWeight: '600'
                    }}>
                      Welcome to Passkey Security!
                    </h3>
                    <p style={{
                      margin: 0,
                      color: '#155724',
                      fontSize: '14px',
                      lineHeight: '1.5'
                    }}>
                      Your passkey has been successfully registered. You can now use biometric authentication
                      (fingerprint, face, or PIN) to securely access your banking account. Your passkey is
                      displayed below and can be managed or renamed at any time.
                    </p>
                  </div>
                  <button
                    onClick={() => setShowWelcomeMessage(false)}
                    style={{
                      background: 'none',
                      border: 'none',
                      color: '#155724',
                      cursor: 'pointer',
                      fontSize: '20px',
                      padding: '4px',
                      opacity: 0.7,
                      flexShrink: 0
                    }}
                    onMouseEnter={(e) => e.target.style.opacity = '1'}
                    onMouseLeave={(e) => e.target.style.opacity = '0.7'}
                  >
                    ×
                  </button>
                </div>
              )}

              <PasskeyManager />
            </div>
          )}

          {activeTab === 'accounts' && (
            <div>
              <div style={{ marginBottom: '24px' }}>
                <h2 style={{
                  margin: '0 0 8px 0',
                  color: '#2d3748',
                  fontSize: '24px',
                  fontWeight: '600'
                }}>
                  My Accounts
                </h2>
                <p style={{ margin: 0, color: '#718096', fontSize: '16px' }}>
                  View and manage your banking accounts
                </p>
              </div>

              <div style={{
                background: 'linear-gradient(135deg, #ffffff 0%, #f8fafc 100%)',
                padding: '32px',
                borderRadius: '12px',
                border: '1px solid #e9ecef',
                boxShadow: '0 4px 12px rgba(0, 0, 0, 0.05)'
              }}>
                <div style={{ marginBottom: '24px' }}>
                  <button
                    onClick={() => navigate('/create-account')}
                    style={{
                      background: 'linear-gradient(135deg, #48bb78 0%, #38a169 100%)',
                      color: 'white',
                      border: 'none',
                      padding: '14px 28px',
                      borderRadius: '8px',
                      cursor: 'pointer',
                      fontSize: '16px',
                      fontWeight: '600',
                      display: 'flex',
                      alignItems: 'center',
                      gap: '8px',
                      boxShadow: '0 4px 12px rgba(72, 187, 120, 0.3)',
                      transition: 'all 0.2s ease'
                    }}
                    onMouseEnter={(e) => e.target.style.transform = 'translateY(-1px)'}
                    onMouseLeave={(e) => e.target.style.transform = 'translateY(0)'}
                  >
                    <span style={{ fontSize: '18px' }}>➕</span>
                    Create New Account
                  </button>
                </div>

                {accounts.length === 0 ? (
                  <div style={{
                    textAlign: 'center',
                    padding: '80px 20px',
                    background: 'linear-gradient(135deg, #f8fafc 0%, #e2e8f0 100%)',
                    borderRadius: '12px',
                    border: '2px dashed #cbd5e0'
                  }}>
                    <div style={{
                      width: '80px',
                      height: '80px',
                      backgroundColor: '#cbd5e0',
                      borderRadius: '50%',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      margin: '0 auto 20px'
                    }}>
                      <span style={{ fontSize: '36px', color: '#718096' }}>💳</span>
                    </div>
                    <h3 style={{ margin: '0 0 8px 0', color: '#4a5568', fontSize: '20px', fontWeight: '600' }}>
                      No Accounts Yet
                    </h3>
                    <p style={{ margin: 0, color: '#718096', fontSize: '16px', lineHeight: '1.5' }}>
                      Create your first banking account to start managing your finances
                    </p>
                  </div>
                ) : (
                  <div style={{ display: 'grid', gap: '16px' }}>
                    {accounts.map((account) => (
                      <div key={account.id} style={{
                        backgroundColor: '#ffffff',
                        border: '1px solid #e9ecef',
                        borderRadius: '12px',
                        padding: '24px',
                        boxShadow: '0 2px 8px rgba(0, 0, 0, 0.04)',
                        transition: 'all 0.2s ease',
                        cursor: 'pointer'
                      }}
                      onMouseEnter={(e) => {
                        e.target.style.transform = 'translateY(-2px)';
                        e.target.style.boxShadow = '0 4px 16px rgba(0, 0, 0, 0.08)';
                      }}
                      onMouseLeave={(e) => {
                        e.target.style.transform = 'translateY(0)';
                        e.target.style.boxShadow = '0 2px 8px rgba(0, 0, 0, 0.04)';
                      }}
                      >
                        <div style={{ display: 'flex', alignItems: 'center', gap: '16px' }}>
                          <div style={{
                            width: '56px',
                            height: '56px',
                            background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)',
                            borderRadius: '12px',
                            display: 'flex',
                            alignItems: 'center',
                            justifyContent: 'center',
                            flexShrink: 0
                          }}>
                            <span style={{ fontSize: '24px', color: 'white' }}>💳</span>
                          </div>

                          <div style={{ flex: 1 }}>
                            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', marginBottom: '8px' }}>
                              <h3 style={{
                                margin: 0,
                                color: '#2d3748',
                                fontSize: '18px',
                                fontWeight: '600'
                              }}>
                                {account.account_type} Account
                              </h3>
                              <span style={{
                                backgroundColor: '#48bb78',
                                color: 'white',
                                padding: '2px 8px',
                                borderRadius: '12px',
                                fontSize: '12px',
                                fontWeight: '500'
                              }}>
                                Active
                              </span>
                            </div>

                            <div style={{
                              display: 'flex',
                              alignItems: 'center',
                              gap: '16px',
                              fontSize: '14px',
                              color: '#718096',
                              marginBottom: '8px'
                            }}>
                              <div>
                                <span style={{ fontWeight: '500', color: '#4a5568' }}>Balance:</span>
                                <span style={{
                                  fontSize: '18px',
                                  fontWeight: '700',
                                  color: '#48bb78',
                                  marginLeft: '4px'
                                }}>
                                  {account.balance} {account.currency}
                                </span>
                              </div>
                              <div>
                                <span style={{ fontWeight: '500', color: '#4a5568' }}>ID:</span>
                                <span style={{ marginLeft: '4px' }}>
                                  {account.id}
                                </span>
                              </div>
                            </div>

                            <div style={{
                              display: 'flex',
                              alignItems: 'center',
                              gap: '16px',
                              fontSize: '12px',
                              color: '#a0aec0'
                            }}>
                              {account.created_at && (
                                <div>
                                  <span style={{ fontWeight: '500' }}>Created:</span>
                                  <span style={{ marginLeft: '4px' }}>
                                    {new Date(account.created_at).toLocaleDateString('en-US', {
                                      year: 'numeric',
                                      month: 'short',
                                      day: 'numeric'
                                    })}
                                  </span>
                                </div>
                              )}
                              {account.updated_at && (
                                <div>
                                  <span style={{ fontWeight: '500' }}>Updated:</span>
                                  <span style={{ marginLeft: '4px' }}>
                                    {new Date(account.updated_at).toLocaleDateString('en-US', {
                                      year: 'numeric',
                                      month: 'short',
                                      day: 'numeric'
                                    })}
                                  </span>
                                </div>
                              )}
                            </div>
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default Account;
