import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { api } from '../api/client';

const CreateAccount = () => {
  const [formData, setFormData] = useState({
    account_type: 'savings',
    currency: 'MYR',
  });
  const navigate = useNavigate();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const [success, setSuccess] = useState(false);

  const handleChange = (e) => {
    setFormData({
      ...formData,
      [e.target.name]: e.target.value,
    });
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      await api.accounts.create(formData);
      setSuccess(true);
      // Navigate to dashboard after 2 seconds
      setTimeout(() => navigate('/dashboard'), 2000);
    } catch (err) {
      setError(err.message || 'Failed to create account');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="create-account-container">
      <h2>Create New Account</h2>
      <form onSubmit={handleSubmit}>
        <div>
          <label>Account Type:</label>
          <select
            name="account_type"
            value={formData.account_type}
            onChange={handleChange}
            disabled={loading}
          >
            <option value="savings">Savings</option>
            <option value="checking">Checking</option>
          </select>
        </div>
        <div>
          <label>Currency:</label>
          <select
            name="currency"
            value={formData.currency}
            onChange={handleChange}
            disabled={loading}
          >
            <option value="MYR">MYR</option>
            <option value="USD">USD</option>
          </select>
        </div>

        {/* Display error */}
        {error && (
          <p className="error">
            {error}
          </p>
        )}

        {/* Display success message */}
        {success && (
          <p className="success">Account created successfully! Redirecting...</p>
        )}

        <button
          type="submit"
          disabled={loading}
        >
          {loading ? 'Creating...' : 'Create Account'}
        </button>
      </form>
      <button
        onClick={() => navigate('/dashboard')}
        disabled={loading}
      >
        Back to Dashboard
      </button>
    </div>
  );
};

export default CreateAccount;
