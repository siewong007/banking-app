import React, { createContext, useContext, useState, useCallback } from 'react';
import { api, apiClient } from '../api/client';

const AdminContext = createContext();

export const useAdmin = () => {
  const context = useContext(AdminContext);
  if (!context) {
    throw new Error('useAdmin must be used within an AdminProvider');
  }
  return context;
};

export const AdminProvider = ({ children }) => {
  const [users, setUsers] = useState([]);
  const [roles, setRoles] = useState([]);
  const [permissions, setPermissions] = useState({});
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const [pagination, setPagination] = useState({
    page: 1,
    pageSize: 20,
    total: 0,
    totalPages: 0
  });

  // Fetch all users with pagination
  const fetchUsers = useCallback(async (page = 1, pageSize = 20, search = '') => {
    setLoading(true);
    setError(null);
    try {
      const params = {
        page: page.toString(),
        page_size: pageSize.toString(),
      };
      if (search) {
        params.search = search;
      }

      const response = await apiClient.get('/admin/users', { searchParams: params }).json();
      setUsers(response.data);
      setPagination({
        page: response.page,
        pageSize: response.page_size,
        total: response.total,
        totalPages: response.total_pages
      });
      return response;
    } catch (err) {
      const errorData = JSON.parse(err.message);
      setError(errorData.message || 'Failed to fetch users');
      throw errorData;
    } finally {
      setLoading(false);
    }
  }, []);

  // Fetch single user with roles and permissions
  const fetchUser = useCallback(async (userId) => {
    setLoading(true);
    setError(null);
    try {
      const response = await api.users.getById(userId);
      return response.data;
    } catch (err) {
      setError(err.message || 'Failed to fetch user');
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  // Update user
  const updateUser = useCallback(async (userId, userData) => {
    setLoading(true);
    setError(null);
    try {
      const response = await api.users.update(userId, userData);
      // Update user in list
      setUsers(prev => prev.map(u => u.id === userId ? response.data : u));
      return response.data;
    } catch (err) {
      setError(err.message || 'Failed to update user');
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  // Delete user
  const deleteUser = useCallback(async (userId) => {
    setLoading(true);
    setError(null);
    try {
      await api.users.delete(userId);
      // Remove user from list
      setUsers(prev => prev.filter(u => u.id !== userId));
    } catch (err) {
      setError(err.message || 'Failed to delete user');
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  // Fetch all roles with permissions
  const fetchRoles = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const response = await api.admin.getRoles();
      // Backend returns { success, data, message } structure
      const rolesData = response.data.data || [];
      setRoles(rolesData);
      return rolesData;
    } catch (err) {
      setError(err.message || 'Failed to fetch roles');
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  // Fetch all permissions grouped by resource
  const fetchPermissions = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const response = await api.admin.getPermissions();
      // Backend returns { success, data, message } structure
      const permissionsData = response.data.data || [];
      setPermissions(permissionsData);
      return permissionsData;
    } catch (err) {
      setError(err.message || 'Failed to fetch permissions');
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  // Assign role to user
  const assignRole = useCallback(async (userId, roleId) => {
    setLoading(true);
    setError(null);
    try {
      await api.admin.assignRole({ user_id: userId, role_id: roleId });
      // Refresh user data
      const updatedUser = await fetchUser(userId);
      setUsers(prev => prev.map(u => u.id === userId ? updatedUser : u));
    } catch (err) {
      setError(err.message || 'Failed to assign role');
      throw err;
    } finally {
      setLoading(false);
    }
  }, [fetchUser]);

  // Remove role from user
  const removeRole = useCallback(async (userId, roleId) => {
    setLoading(true);
    setError(null);
    try {
      await api.admin.removeRole({ user_id: userId, role_id: roleId });
      // Refresh user data
      const updatedUser = await fetchUser(userId);
      setUsers(prev => prev.map(u => u.id === userId ? updatedUser : u));
    } catch (err) {
      setError(err.message || 'Failed to remove role');
      throw err;
    } finally {
      setLoading(false);
    }
  }, [fetchUser]);

  // Check if user has specific permission
  const hasPermission = useCallback((userPermissions, permissionName) => {
    return userPermissions.some(p => p.name === permissionName);
  }, []);

  // Check if user has specific role
  const hasRole = useCallback((userRoles, roleName) => {
    return userRoles.some(r => r.name === roleName);
  }, []);

  const value = {
    users,
    roles,
    permissions,
    loading,
    error,
    pagination,
    fetchUsers,
    fetchUser,
    updateUser,
    deleteUser,
    fetchRoles,
    fetchPermissions,
    assignRole,
    removeRole,
    hasPermission,
    hasRole,
  };

  return (
    <AdminContext.Provider value={value}>
      {children}
    </AdminContext.Provider>
  );
};
