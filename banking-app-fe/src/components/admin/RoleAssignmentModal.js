import React, { useState, useEffect } from 'react';
import { useAdmin } from '../../contexts/AdminContext';
import './Modal.css';

const RoleAssignmentModal = ({ user, onClose }) => {
  const { roles, fetchRoles, assignRole, removeRole } = useAdmin();
  const [loading, setLoading] = useState(true);
  const [processing, setProcessing] = useState(false);

  useEffect(() => {
    const loadRoles = async () => {
      try {
        await fetchRoles();
      } catch (err) {
        console.error('Failed to load roles:', err);
      } finally {
        setLoading(false);
      }
    };
    loadRoles();
  }, [fetchRoles]);

  const userRoleIds = user.roles.map(r => r.id);

  const handleToggleRole = async (roleId) => {
    setProcessing(true);
    try {
      if (userRoleIds.includes(roleId)) {
        await removeRole(user.id, roleId);
      } else {
        await assignRole(user.id, roleId);
      }
    } catch (err) {
      alert('Failed to update role: ' + err.message);
    } finally {
      setProcessing(false);
    }
  };

  if (loading) {
    return (
      <div className="modal-overlay" onClick={onClose}>
        <div className="modal-content" onClick={(e) => e.stopPropagation()}>
          <div className="loading">Loading roles...</div>
        </div>
      </div>
    );
  }

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content role-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Manage Roles for {user.first_name} {user.last_name}</h3>
          <button className="close-btn" onClick={onClose}>&times;</button>
        </div>

        <div className="modal-body">
          <div className="current-roles">
            <h4>Current Roles:</h4>
            <div className="roles-list">
              {user.roles.length > 0 ? (
                user.roles.map(role => (
                  <span key={role.id} className={`role-badge role-${role.name}`}>
                    {role.name}
                  </span>
                ))
              ) : (
                <span className="text-muted">No roles assigned</span>
              )}
            </div>
          </div>

          <div className="available-roles">
            <h4>Available Roles:</h4>
            <div className="roles-grid">
              {roles.map(roleWithPerms => {
                const role = roleWithPerms.role;
                const isAssigned = userRoleIds.includes(role.id);
                const isSystemRole = role.is_system_role;

                return (
                  <div key={role.id} className="role-card">
                    <div className="role-card-header">
                      <div className="role-info">
                        <span className={`role-badge role-${role.name}`}>
                          {role.name}
                        </span>
                        {isSystemRole && <span className="system-badge">System</span>}
                      </div>
                      <button
                        className={`toggle-btn ${isAssigned ? 'assigned' : 'not-assigned'}`}
                        onClick={() => handleToggleRole(role.id)}
                        disabled={processing}
                      >
                        {isAssigned ? 'Remove' : 'Assign'}
                      </button>
                    </div>
                    <p className="role-description">{role.description || 'No description'}</p>
                    <div className="role-permissions">
                      <strong>Permissions ({roleWithPerms.permissions.length}):</strong>
                      <div className="permissions-preview">
                        {roleWithPerms.permissions.slice(0, 5).map(perm => (
                          <span key={perm.id} className="permission-badge-small">
                            {perm.action}:{perm.resource}
                          </span>
                        ))}
                        {roleWithPerms.permissions.length > 5 && (
                          <span className="permission-badge-small">
                            +{roleWithPerms.permissions.length - 5} more
                          </span>
                        )}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>

        <div className="modal-footer">
          <button className="btn-primary" onClick={onClose}>
            Done
          </button>
        </div>
      </div>
    </div>
  );
};

export default RoleAssignmentModal;
