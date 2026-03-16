import React, { useState, useEffect } from 'react';
import { useAdmin } from '../../contexts/AdminContext';
import UserDetailsModal from './UserDetailsModal';
import RoleAssignmentModal from './RoleAssignmentModal';
import './UserManagement.css';

const UserManagement = () => {
  const {
    users,
    loading,
    error,
    pagination,
    fetchUsers,
    deleteUser
  } = useAdmin();

  const [searchTerm, setSearchTerm] = useState('');
  const [selectedUser, setSelectedUser] = useState(null);
  const [showDetailsModal, setShowDetailsModal] = useState(false);
  const [showRoleModal, setShowRoleModal] = useState(false);
  const [deleteConfirm, setDeleteConfirm] = useState(null);

  useEffect(() => {
    fetchUsers(1, 20);
  }, [fetchUsers]);

  const handleSearch = (e) => {
    e.preventDefault();
    fetchUsers(1, pagination.pageSize, searchTerm);
  };

  const handlePageChange = (newPage) => {
    fetchUsers(newPage, pagination.pageSize, searchTerm);
  };

  const handleViewDetails = (user) => {
    setSelectedUser(user);
    setShowDetailsModal(true);
  };

  const handleManageRoles = (user) => {
    setSelectedUser(user);
    setShowRoleModal(true);
  };

  const handleDelete = async (userId) => {
    if (deleteConfirm === userId) {
      try {
        await deleteUser(userId);
        setDeleteConfirm(null);
      } catch (err) {
        alert('Failed to delete user: ' + err.message);
      }
    } else {
      setDeleteConfirm(userId);
      setTimeout(() => setDeleteConfirm(null), 3000);
    }
  };

  if (loading && users.length === 0) {
    return <div className="loading">Loading users...</div>;
  }

  return (
    <div className="user-management">
      <div className="header">
        <h2>User Management</h2>
        <div className="search-bar">
          <form onSubmit={handleSearch}>
            <input
              type="text"
              placeholder="Search by name or email..."
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
            />
            <button type="submit">Search</button>
          </form>
        </div>
      </div>

      {error && <div className="error-message">{error}</div>}

      <div className="users-table">
        <table>
          <thead>
            <tr>
              <th>Name</th>
              <th>Email</th>
              <th>Roles</th>
              <th>Status</th>
              <th>Created</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {users.map((user) => {
              // Backend flattens user fields to top level
              const roles = user.roles || [];

              return (
                <tr key={user.id}>
                  <td>{user.first_name} {user.last_name}</td>
                  <td>{user.email}</td>
                  <td>
                    <div className="roles-badges">
                      {roles.map(role => (
                        <span key={role.id} className={`role-badge role-${role.name}`}>
                          {role.name}
                        </span>
                      ))}
                      {roles.length === 0 && <span className="role-badge role-none">No roles</span>}
                    </div>
                  </td>
                  <td>
                    <span className={`status-badge ${user.is_active ? 'active' : 'inactive'}`}>
                      {user.is_active ? 'Active' : 'Inactive'}
                    </span>
                  </td>
                  <td>{new Date(user.created_at).toLocaleDateString()}</td>
                  <td>
                    <div className="action-buttons">
                      <button
                        className="btn-view"
                        onClick={() => handleViewDetails(user)}
                      >
                        View
                      </button>
                      <button
                        className="btn-roles"
                        onClick={() => handleManageRoles(user)}
                      >
                        Roles
                      </button>
                      <button
                        className={`btn-delete ${deleteConfirm === user.id ? 'confirm' : ''}`}
                        onClick={() => handleDelete(user.id)}
                      >
                        {deleteConfirm === user.id ? 'Confirm?' : 'Delete'}
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>

        {users.length === 0 && !loading && (
          <div className="no-data">No users found</div>
        )}
      </div>

      {/* Pagination */}
      <div className="pagination">
        <button
          onClick={() => handlePageChange(pagination.page - 1)}
          disabled={pagination.page <= 1}
        >
          Previous
        </button>
        <span className="page-info">
          Page {pagination.page} of {pagination.totalPages} ({pagination.total} total users)
        </span>
        <button
          onClick={() => handlePageChange(pagination.page + 1)}
          disabled={pagination.page >= pagination.totalPages}
        >
          Next
        </button>
      </div>

      {/* Modals */}
      {showDetailsModal && (
        <UserDetailsModal
          user={selectedUser}
          onClose={() => setShowDetailsModal(false)}
        />
      )}

      {showRoleModal && (
        <RoleAssignmentModal
          user={selectedUser}
          onClose={() => setShowRoleModal(false)}
        />
      )}
    </div>
  );
};

export default UserManagement;
