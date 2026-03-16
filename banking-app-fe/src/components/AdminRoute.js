import React from 'react';
import { Navigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';

/**
 * AdminRoute - Restricts access to admin users only
 *
 * Wraps components that should only be accessible to administrators.
 * Redirects to dashboard if user is not an admin.
 */
const AdminRoute = ({ children }) => {
  const { isAuthenticated, user } = useAuth();

  if (!isAuthenticated) {
    // Not logged in, redirect to login
    return <Navigate to="/login" replace />;
  }

  if (user && user.role !== 'admin' && user.role !== 'superuser') {
    // Logged in but not an admin, redirect to dashboard
    return <Navigate to="/dashboard" replace />;
  }

  // User is authenticated and is an admin
  return children;
};

export default AdminRoute;
