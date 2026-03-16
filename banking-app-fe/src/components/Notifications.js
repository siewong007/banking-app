import React from 'react';
import { useWebSocket } from '../contexts/WebSocketContext';
import './Notifications.css';

const Notifications = () => {
  const { notifications, clearNotifications, isConnected, isReconnecting } = useWebSocket();

  const getNotificationClass = (level) => {
    switch (level) {
      case 'success':
        return 'notification-success';
      case 'warning':
        return 'notification-warning';
      case 'error':
        return 'notification-error';
      default:
        return 'notification-info';
    }
  };

  return (
    <div className="notifications-container">
      {notifications.length > 0 && (
        <div className="notifications-header">
          <button onClick={clearNotifications} className="clear-notifications">
            Clear All
          </button>
        </div>
      )}

      {notifications.length > 0 && (
        <div className="notifications-list">
          {notifications.map((notification) => (
            <div
              key={notification.id}
              className={`notification ${getNotificationClass(notification.level)}`}
            >
              <div className="notification-content">
                <span className="notification-message">{notification.message}</span>
                <span className="notification-time">
                  {notification.timestamp.toLocaleTimeString()}
                </span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

export default Notifications;
