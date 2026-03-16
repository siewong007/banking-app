import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { AdminProvider } from '../contexts/AdminContext';
import UserManagement from './admin/UserManagement';
import RolesPermissions from './admin/RolesPermissions';
import Statistics from './admin/Statistics';
import AuditLogs from './admin/AuditLogs';
import PasskeyPrompt from './admin/PasskeyPrompt';
import './NewAdminDashboard.css';

const NewAdminDashboard = () => {
  const { logout, user } = useAuth();
  const navigate = useNavigate();
  const [activeTab, setActiveTab] = useState('users');

  const handleLogout = async () => {
    await logout();
  };

  return (
    <AdminProvider>
      <div className="new-admin-dashboard">
        <PasskeyPrompt />
        <header className="admin-header">
          <div className="header-content">
            <h1>Admin Dashboard</h1>
            <div className="header-actions">
              <span className="user-info">
                {user?.first_name} {user?.last_name} ({user?.role})
              </span>
              <button onClick={handleLogout} className="logout-btn">Logout</button>
            </div>
          </div>
        </header>

        <div className="admin-layout">
          <aside className="admin-sidebar">
            <nav>
              <button
                className={`nav-item ${activeTab === 'users' ? 'active' : ''}`}
                onClick={() => setActiveTab('users')}
              >
                <span className="nav-icon">👥</span>
                User Management
              </button>
              <button
                className={`nav-item ${activeTab === 'roles' ? 'active' : ''}`}
                onClick={() => setActiveTab('roles')}
              >
                <span className="nav-icon">🔐</span>
                Roles & Permissions
              </button>
              <button
                className={`nav-item ${activeTab === 'stats' ? 'active' : ''}`}
                onClick={() => setActiveTab('stats')}
              >
                <span className="nav-icon">📊</span>
                Statistics
              </button>
              <button
                className={`nav-item ${activeTab === 'audit' ? 'active' : ''}`}
                onClick={() => setActiveTab('audit')}
              >
                <span className="nav-icon">📋</span>
                Audit Logs
              </button>
              <button
                className="nav-item"
                onClick={() => navigate('/admin/system-health')}
              >
                <span className="nav-icon">💚</span>
                System Health
              </button>
            </nav>
          </aside>

          <main className="admin-content">
            {activeTab === 'users' && <UserManagement />}
            {activeTab === 'roles' && <RolesPermissions />}
            {activeTab === 'stats' && <Statistics />}
            {activeTab === 'audit' && <AuditLogs />}
          </main>
        </div>
      </div>
    </AdminProvider>
  );
};

export default NewAdminDashboard;
