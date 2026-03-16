import React, { useState, useEffect } from 'react';
import { api } from '../api/client';
import { useNavigate } from 'react-router-dom';

const CreateTransaction = () => {
  const [accounts, setAccounts] = useState([]);
  const [formData, setFormData] = useState({
    transaction_type: 'transfer',
    amount: '',
    currency: 'MYR',
    description: '',
    from_account_id: '',
    to_account_id: '',
  });
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');
  const navigate = useNavigate();

  useEffect(() => {
    fetchAccounts();
  }, []);

  const fetchAccounts = async () => {
    try {
      const response = await api.accounts.getAll();
      // Backend returns { success, data, message } structure
      setAccounts(response.data.data || []);
    } catch (error) {
      console.error('Error fetching accounts:', error);
      setAccounts([]); // Ensure accounts is always an array
    }
  };

  const handleChange = (e) => {
    setFormData({
      ...formData,
      [e.target.name]: e.target.value,
    });
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setError('');
    setSuccess('');
    try {
      const dataToSend = { ...formData };
      if (formData.transaction_type === 'deposit') {
        delete dataToSend.from_account_id;
      } else if (formData.transaction_type === 'withdrawal') {
        delete dataToSend.to_account_id;
      }
      await api.transactions.create(dataToSend);
      setSuccess('Transaction created successfully!');
      setTimeout(() => navigate('/dashboard'), 2000);
    } catch (error) {
      setError(error.message || 'Failed to create transaction');
    }
  };

  return (
    <div className="create-transaction-container">
      <h2>Create Transaction</h2>
      <form onSubmit={handleSubmit}>
        <div>
          <label>Transaction Type:</label>
          <select name="transaction_type" value={formData.transaction_type} onChange={handleChange}>
            <option value="transfer">Transfer</option>
            <option value="deposit">Deposit</option>
            <option value="withdrawal">Withdrawal</option>
          </select>
        </div>
        <div>
          <label>Amount:</label>
          <input
            type="number"
            name="amount"
            value={formData.amount}
            onChange={handleChange}
            step="0.01"
            required
          />
        </div>
        <div>
          <label>Currency:</label>
          <select name="currency" value={formData.currency} onChange={handleChange}>
            <option value="MYR">MYR</option>
            <option value="USD">USD</option>
          </select>
        </div>
        <div>
          <label>Description:</label>
          <input
            type="text"
            name="description"
            value={formData.description}
            onChange={handleChange}
            required
          />
        </div>
        {formData.transaction_type === 'transfer' && (
          <>
            <div>
              <label>From Account:</label>
              <select name="from_account_id" value={formData.from_account_id} onChange={handleChange} required>
                <option value="">Select Account</option>
                {accounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.account_type} - {account.currency}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label>To Account:</label>
              <select name="to_account_id" value={formData.to_account_id} onChange={handleChange} required>
                <option value="">Select Account</option>
                {accounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.account_type} - {account.currency}
                  </option>
                ))}
              </select>
            </div>
          </>
        )}
        {formData.transaction_type === 'deposit' && (
          <div>
            <label>To Account:</label>
            <select name="to_account_id" value={formData.to_account_id} onChange={handleChange} required>
              <option value="">Select Account</option>
              {accounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.account_type} - {account.currency}
                </option>
              ))}
            </select>
          </div>
        )}
        {formData.transaction_type === 'withdrawal' && (
          <div>
            <label>From Account:</label>
            <select name="from_account_id" value={formData.from_account_id} onChange={handleChange} required>
              <option value="">Select Account</option>
              {accounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.account_type} - {account.currency}
                </option>
              ))}
            </select>
          </div>
        )}
        {error && <p className="error">{error}</p>}
        {success && <p className="success">{success}</p>}
        <button type="submit">Create Transaction</button>
      </form>
      <button onClick={() => navigate('/dashboard')}>Back to Dashboard</button>
    </div>
  );
};

export default CreateTransaction;
