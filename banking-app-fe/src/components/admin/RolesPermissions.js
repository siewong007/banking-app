import React, { useState, useEffect } from 'react';
import { apiClient } from '../../api/client';
import './RolesPermissions.css';

const RolesPermissions = () => {
  const [roles, setRoles] = useState([]);
  const [permissions, setPermissions] = useState([]);
  const [rolePermissions, setRolePermissions] = useState({});
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [selectedRole, setSelectedRole] = useState(null);
  const [showPermissionModal, setShowPermissionModal] = useState(false);

  useEffect(() => {
    fetchRolesAndPermissions();
  }, []);

  const fetchRolesAndPermissions = async () => {
    try {
      setLoading(true);
      const [rolesRes, permsRes] = await Promise.all([
        apiClient.get('/admin/roles').json(),
        apiClient.get('/admin/permissions').json()
      ]);

      // Backend returns { success, data, message } structure
      const rolesData = rolesRes.data || [];
      setRoles(Array.isArray(rolesData) ? rolesData : []);

      // Build role permissions map
      const rolePermsMap = {};
      (Array.isArray(rolesData) ? rolesData : []).forEach(role => {
        rolePermsMap[role.id] = role.permissions || [];
      });
      setRolePermissions(rolePermsMap);

      // Permissions come as { success, data, message } where data is a HashMap grouped by resource
      const permsData = permsRes.data || {};
      // Flatten the hashmap to an array
      const permsList = Object.values(permsData).flat();
      setPermissions(Array.isArray(permsList) ? permsList : []);
    } catch (err) {
      console.error('Error fetching roles and permissions:', err);
      setError('Failed to load roles and permissions');
    } finally {
      setLoading(false);
    }
  };

  const handleManagePermissions = (role) => {
    setSelectedRole(role);
    setShowPermissionModal(true);
  };

  const groupPermissions = () => {
    const groups = {};
    permissions.forEach(perm => {
      const category = perm.name.split('.')[0];
      if (!groups[category]) {
        groups[category] = [];
      }
      groups[category].push(perm);
    });
    return groups;
  };

  const getRoleIcon = (roleName) => {
    const icons = {
      'superuser': '👑',
      'admin': '🔐',
      'manager': '📊',
      'analyst': '📈',
      'auditor': '🔍',
      'support': '🎧',
      'user': '👤',
      'viewer': '👁️'
    };
    return icons[roleName] || '🔹';
  };

  const getRoleColor = (roleName) => {
    const colors = {
      'superuser': '#9333ea',
      'admin': '#dc2626',
      'manager': '#2563eb',
      'analyst': '#10b981',
      'auditor': '#f59e0b',
      'support': '#06b6d4',
      'user': '#059669',
      'viewer': '#6b7280'
    };
    return colors[roleName] || '#3b82f6';
  };

  if (loading) {
    return (
      <div className="roles-permissions-container">
        <div className="loading-state">
          <div className="spinner"></div>
          <p>Loading roles and permissions...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="roles-permissions-container">
      <div className="header">
        <h2>Roles & Permissions Management</h2>
        <p className="subtitle">Manage system roles and their associated permissions</p>
      </div>

      {error && (
        <div className="error-alert">
          <span className="error-icon">⚠️</span>
          {error}
        </div>
      )}

      {/* Roles Grid */}
      <div className="roles-section">
        <h3>System Roles</h3>
        <div className="roles-grid">
          {roles.map(role => (
            <div
              key={role.id}
              className="role-card"
              style={{ borderColor: getRoleColor(role.name) }}
            >
              <div className="role-header">
                <div className="role-icon" style={{ background: getRoleColor(role.name) }}>
                  {getRoleIcon(role.name)}
                </div>
                <div className="role-info">
                  <h4>{role.name}</h4>
                  <p className="role-description">{role.description || 'No description'}</p>
                </div>
              </div>

              <div className="role-stats">
                <div className="stat">
                  <span className="stat-value">{rolePermissions[role.id]?.length || 0}</span>
                  <span className="stat-label">Permissions</span>
                </div>
                <div className="stat">
                  <span className="stat-value">{role.user_count || 0}</span>
                  <span className="stat-label">Users</span>
                </div>
              </div>

              <button
                className="manage-perms-btn"
                onClick={() => handleManagePermissions(role)}
                style={{ background: getRoleColor(role.name) }}
              >
                View Permissions
              </button>
            </div>
          ))}
        </div>
      </div>

      {/* Permissions by Category */}
      <div className="permissions-section">
        <h3>All Permissions</h3>
        <div className="permissions-categories">
          {Object.entries(groupPermissions()).map(([category, perms]) => (
            <div key={category} className="permission-category">
              <div className="category-header">
                <h4>{category.charAt(0).toUpperCase() + category.slice(1)}</h4>
                <span className="badge">{perms.length}</span>
              </div>
              <div className="permissions-list">
                {perms.map(perm => (
                  <div key={perm.id} className="permission-item">
                    <div className="permission-info">
                      <span className="permission-name">{perm.name}</span>
                      <span className="permission-desc">{perm.description || 'No description'}</span>
                    </div>
                    <div className="permission-usage">
                      {roles.filter(role =>
                        rolePermissions[role.id]?.some(p => p.id === perm.id)
                      ).map(role => (
                        <span
                          key={role.id}
                          className="role-tag"
                          style={{ background: getRoleColor(role.name) }}
                        >
                          {role.name}
                        </span>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Permission Details Modal */}
      {showPermissionModal && selectedRole && (
        <div className="modal-overlay" onClick={() => setShowPermissionModal(false)}>
          <div className="modal-content" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <div className="modal-title">
                <span
                  className="role-icon-large"
                  style={{ background: getRoleColor(selectedRole.name) }}
                >
                  {getRoleIcon(selectedRole.name)}
                </span>
                <div>
                  <h3>{selectedRole.name} Permissions</h3>
                  <p>{selectedRole.description || 'No description'}</p>
                </div>
              </div>
              <button
                className="close-button"
                onClick={() => setShowPermissionModal(false)}
              >
                ×
              </button>
            </div>

            <div className="modal-body">
              <div className="permission-stats">
                <div className="stat-item">
                  <span className="stat-number">{rolePermissions[selectedRole.id]?.length || 0}</span>
                  <span className="stat-text">Total Permissions</span>
                </div>
                <div className="stat-item">
                  <span className="stat-number">{selectedRole.user_count || 0}</span>
                  <span className="stat-text">Users with this Role</span>
                </div>
              </div>

              <div className="permissions-grid">
                {Object.entries(groupPermissions()).map(([category, perms]) => {
                  const rolePerms = rolePermissions[selectedRole.id] || [];
                  const categoryPerms = perms.filter(p =>
                    rolePerms.some(rp => rp.id === p.id)
                  );

                  if (categoryPerms.length === 0) return null;

                  return (
                    <div key={category} className="permission-group">
                      <h4>{category.charAt(0).toUpperCase() + category.slice(1)}</h4>
                      <ul>
                        {categoryPerms.map(perm => (
                          <li key={perm.id}>
                            <span className="check-icon">✓</span>
                            <div>
                              <strong>{perm.name}</strong>
                              <p>{perm.description || 'No description'}</p>
                            </div>
                          </li>
                        ))}
                      </ul>
                    </div>
                  );
                })}
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

export default RolesPermissions;
