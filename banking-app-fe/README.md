# Banking System Frontend

A modern React-based frontend for the Banking System, providing user-friendly access to banking operations through a secure web interface.

## 🚀 Features

- **User Authentication**: Login, registration, and biometric authentication via WebAuthn
- **Account Management**: Create, view, and manage bank accounts
- **Transaction Processing**: Deposit, withdrawal, and fund transfers
- **Real-time Updates**: WebSocket integration for live transaction notifications
- **Stock Market Data**: Real-time stock quotes and market overview
- **Responsive Design**: Mobile-friendly interface with modern UI components

## 🏗️ Architecture

- **Framework**: React 19 with React Router v7
- **State Management**: TanStack Query for server state
- **Authentication**: Context-based auth management
- **Real-time**: React Context for WebSocket connections
- **Styling**: Pure CSS with modular components

## 🐳 Quick Start with Docker

### Development Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd banking-system-fe
   ```

2. **Start the development server**
   ```bash
   npm start
   ```

3. **Access the application**
   - Frontend: http://localhost:3000
   - Backend API: http://localhost:8080 (proxied)

### Production Build

1. **Build the application**
   ```bash
   npm run build
   ```

2. **Serve static files**
   ```bash
   npm install -g serve
   serve -s build
   ```

## ⚡ Available Scripts

- `npm start` - Start development server
- `npm test` - Run test suite
- `npm run build` - Create production build
- `npm run eject` - Eject from Create React App (not recommended)

## 🔐 Authentication Features

- **JWT Authentication**: Secure token-based auth
- **WebAuthn Support**: Passkeys, biometrics, and security keys
- **Protected Routes**: Automatic redirects for unauthenticated users

## 🌐 API Integration

The frontend communicates with the Banking System Backend API through:

- **REST APIs** for user accounts, transactions, and stock data
- **WebSockets** for real-time notifications and stock updates
- **Proxy configuration** for seamless development experience

## 🧪 Testing

```bash
npm test
```

Tests include:
- Component rendering tests
- API integration tests
- User interaction tests

## 📱 Component Architecture

### Main Components
- **App**: Main application container with routing
- **Login/Register**: Authentication forms with WebAuthn support
- **Dashboard**: User account overview, recent transactions, and quick actions
- **Account Management**: Create and manage bank accounts
- **Transaction Management**: Create transactions, view transaction history
- **Stock Market**: Real-time stock data and trading interface
- **WebSocket Testing**: Test real-time communication features

### Context Providers
- **AuthContext**: User authentication state
- **WebSocketContext**: Real-time connection management

## 🚀 Deployment

### Nginx Configuration

Copy the provided `nginx.conf` for production deployment:

```nginx
server {
    listen 80;
    server_name your-domain.com;

    location / {
        root /path/to/banking-system-fe/build;
        index index.html index.htm;
        try_files $uri $uri/ /index.html;
    }

    location /api {
        proxy_pass http://backend-server:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

### Docker Deployment

```dockerfile
FROM nginx:alpine
COPY build /usr/share/nginx/html
COPY nginx.conf /etc/nginx/conf.d/default.conf
EXPOSE 80
```

## 🔒 Security Features

- **HTTPS**: Always enable SSL in production
- **CORS**: Properly configured for frontend-backend communication
- **JWT Refresh**: Automatic token renewal
- **Secure WebSocket**: WSS connections in production

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Implement your changes
4. Add tests for new features
5. Submit a pull request

## 📝 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🆘 Support

For support and questions:
- Check the backend API documentation
- Review the code comments
- Open an issue on GitHub

---

**Note**: This frontend requires the Banking System Backend to function properly. Ensure both services are running and properly configured.
