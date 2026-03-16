import React, { useState } from 'react';
import { useAdmin } from '../../contexts/AdminContext';
import './Modal.css';

const UserDetailsModal = ({ user, onClose }) => {
  const { updateUser } = useAdmin();
  const [editing, setEditing] = useState(false);
  const [formData, setFormData] = useState({
    first_name: user.first_name,
    last_name: user.last_name,
    phone: user.phone || '',
    address: user.address || '',
    is_active: user.is_active,
    is_verified: user.is_verified,
  });
  const [saving, setSaving] = useState(false);

  const handleChange = (e) => {
    const { name, value, type, checked } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: type === 'checkbox' ? checked : value
    }));
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setSaving(true);
    try {
      await updateUser(user.id, formData);
      setEditing(false);
      alert('User updated successfully');
    } catch (err) {
      alert('Failed to update user: ' + err.message);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>User Details</h3>
          <button className="close-btn" onClick={onClose}>&times;</button>
        </div>

        <div className="modal-body">
          {!editing ? (
            <div className="user-details">
              <div className="detail-row">
                <label>Name:</label>
                <span>{user.first_name} {user.last_name}</span>
              </div>
              <div className="detail-row">
                <label>Email:</label>
                <span>{user.email}</span>
              </div>
              <div className="detail-row">
                <label>Phone:</label>
                <span>{user.phone || 'Not provided'}</span>
              </div>
              <div className="detail-row">
                <label>Address:</label>
                <span>{user.address || 'Not provided'}</span>
              </div>
              <div className="detail-row">
                <label>Status:</label>
                <span className={user.is_active ? 'text-success' : 'text-danger'}>
                  {user.is_active ? 'Active' : 'Inactive'}
                </span>
              </div>
              <div className="detail-row">
                <label>Verified:</label>
                <span className={user.is_verified ? 'text-success' : 'text-warning'}>
                  {user.is_verified ? 'Yes' : 'No'}
                </span>
              </div>
              <div className="detail-row">
                <label>Roles:</label>
                <div className="roles-list">
                  {user.roles.map(role => (
                    <span key={role.id} className={`role-badge role-${role.name}`}>
                      {role.name}
                    </span>
                  ))}
                </div>
              </div>
              <div className="detail-row">
                <label>Permissions:</label>
                <div className="permissions-list">
                  {user.permissions.slice(0, 10).map(perm => (
                    <span key={perm.id} className="permission-badge">
                      {perm.name}
                    </span>
                  ))}
                  {user.permissions.length > 10 && (
                    <span className="permission-badge">+{user.permissions.length - 10} more</span>
                  )}
                </div>
              </div>
              <div className="detail-row">
                <label>Created:</label>
                <span>{new Date(user.created_at).toLocaleString()}</span>
              </div>
            </div>
          ) : (
            <form onSubmit={handleSubmit}>
              <div className="form-group">
                <label>First Name:</label>
                <input
                  type="text"
                  name="first_name"
                  value={formData.first_name}
                  onChange={handleChange}
                  required
                />
              </div>
              <div className="form-group">
                <label>Last Name:</label>
                <input
                  type="text"
                  name="last_name"
                  value={formData.last_name}
                  onChange={handleChange}
                  required
                />
              </div>
              <div className="form-group">
                <label>Phone:</label>
                <input
                  type="tel"
                  name="phone"
                  value={formData.phone}
                  onChange={handleChange}
                />
              </div>
              <div className="form-group">
                <label>Address:</label>
                <textarea
                  name="address"
                  value={formData.address}
                  onChange={handleChange}
                  rows="3"
                />
              </div>
              <div className="form-group checkbox-group">
                <label>
                  <input
                    type="checkbox"
                    name="is_active"
                    checked={formData.is_active}
                    onChange={handleChange}
                  />
                  Active
                </label>
              </div>
              <div className="form-group checkbox-group">
                <label>
                  <input
                    type="checkbox"
                    name="is_verified"
                    checked={formData.is_verified}
                    onChange={handleChange}
                  />
                  Verified
                </label>
              </div>
              <div className="form-actions">
                <button type="submit" className="btn-primary" disabled={saving}>
                  {saving ? 'Saving...' : 'Save Changes'}
                </button>
                <button type="button" className="btn-secondary" onClick={() => setEditing(false)}>
                  Cancel
                </button>
              </div>
            </form>
          )}
        </div>

        {!editing && (
          <div className="modal-footer">
            <button className="btn-primary" onClick={() => setEditing(true)}>
              Edit User
            </button>
            <button className="btn-secondary" onClick={onClose}>
              Close
            </button>
          </div>
        )}
      </div>
    </div>
  );
};

export default UserDetailsModal;
