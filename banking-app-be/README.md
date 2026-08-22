# Banking System Backend

A secure, scalable banking system backend built with Rust, featuring comprehensive WebAuthn authentication supporting passkeys, biometrics, and security keys.

## 🚀 Features

- **Multi-factor Authentication**: WebAuthn support for passkeys, biometrics, and security keys
- **Secure API**: JWT-based authentication with refresh tokens
- **Database**: PostgreSQL with Diesel ORM
- **Real-time**: WebSocket support for live updates
- **Docker**: Containerized deployment with docker-compose
- **Production Ready**: Health checks, logging, and monitoring

## 🏗️ Architecture

- **Framework**: Axum (async web framework)
- **Database**: PostgreSQL with connection pooling
- **Authentication**: JWT + WebAuthn
- **WebAuthn**: webauthn-rs library for comprehensive credential support
- **Serialization**: Serde for JSON handling
- **Migrations**: Diesel migrations for database schema

## 🐳 Quick Start with Docker

### Development Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd banking-system-be
   ```

2. **Start the development environment**
   ```bash
   docker-compose up --build
   ```

3. **Access the application**
   - API: http://localhost:8080
   - Health Check: http://localhost:8080/api/v1/health
   - Swagger UI: http://localhost:8080/swagger-ui

### Production Setup

1. **Create environment file**
   ```bash
   cp .env.example .env
   # Edit .env with your production values
   ```

2. **Start production environment**
   ```bash
   docker-compose -f docker-compose.prod.yml up --build
   ```

## 🔧 Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | PostgreSQL connection string | `postgres://user:password@db:5432/banking_db` |
| `JWT_SECRET` | JWT signing secret | `dev-secret-key` |
| `RUN_MODE` | Environment mode | `development` |
| `WEBAUTHN_RP_ID` | WebAuthn Relying Party ID | `localhost` |
| `WEBAUTHN_RP_ORIGIN` | WebAuthn Relying Party Origin | `http://localhost:8080` |

### Sample Data

The system includes sample data for testing:

**Test Users:**
- Admin: `admin@banking.test` / `password123`
- User 1: `john.doe@banking.test` / `password123`
- User 2: `jane.smith@banking.test` / `password123`
- User 3: `bob.wilson@banking.test` / `password123`
- User 4: `alice.brown@banking.test` / `password123`

## 🔐 WebAuthn Authentication

The system supports comprehensive WebAuthn authentication:

### Supported Credential Types
- **Passkeys** (discoverable credentials)
- **Biometric authentication** (fingerprint, face recognition)
- **Security keys** (YubiKey, Titan, etc.)
- **Platform authenticators** (device-integrated)

### API Endpoints

#### Registration
```bash
POST /api/v1/webauthn/register/start
POST /api/v1/webauthn/register/finish
```

#### Authentication
```bash
POST /api/v1/webauthn/authenticate/start
POST /api/v1/webauthn/authenticate/finish
```

#### Credential Management
```bash
GET /api/v1/webauthn/passkeys
GET /api/v1/webauthn/passkeys/status
DELETE /api/v1/webauthn/passkeys/{id}
PUT /api/v1/webauthn/passkeys/{id}
```

## 🧪 Testing

### Unit Tests
```bash
cargo test
```

### Integration Tests
```bash
# With database
docker-compose exec app cargo test --test integration
```

### WebAuthn Testing
```bash
cargo test webauthn
```

## 📊 Database Schema

### Core Tables
- `users` - User accounts
- `accounts` - Bank accounts
- `transactions` - Financial transactions
- `passkeys` - WebAuthn credentials
- `webauthn_challenges` - Challenge storage
- `audit_logs` - Security audit logs

### Migrations
Database migrations are automatically run on container startup.

## 🔒 Security Features

- **WebAuthn**: Phishing-resistant authentication
- **JWT**: Secure token-based authentication
- **Password Hashing**: bcrypt with configurable cost
- **Rate Limiting**: Configurable request limits
- **Audit Logging**: Comprehensive security logging
- **CORS**: Configurable cross-origin policies

## 📈 Monitoring

- **Health Checks**: `/api/v1/health` endpoint
- **Metrics**: Prometheus-compatible metrics
- **Logging**: Structured logging with configurable levels
- **Tracing**: Request tracing and performance monitoring

## 🚀 Deployment

### Docker Compose (Recommended)
```bash
# Development
docker-compose up

# Production
docker-compose -f docker-compose.prod.yml up -d
```

### Manual Deployment
```bash
# Build
cargo build --release

# Run
./target/release/banking-system
```

## 🛠️ Development

### Prerequisites
- Rust 1.85+ (1.98 recommended)
- Docker & Docker Compose
- PostgreSQL (for local development)

### Local Development
```bash
# Install dependencies
cargo build

# Run tests
cargo test

# Run with local database
DATABASE_URL="postgres://localhost/banking_db" cargo run
```

### Code Quality
```bash
# Format code
cargo fmt

# Lint code
cargo clippy

# Check compilation
cargo check
```

## 📚 API Documentation

- **Swagger UI**: http://localhost:8080/swagger-ui
- **OpenAPI Spec**: http://localhost:8080/api-docs/openapi.json

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🆘 Support

For support and questions:
- Create an issue on GitHub
- Check the documentation
- Review the code examples

---

**Note**: This system is designed for educational and demonstration purposes. For production banking systems, additional security measures, compliance requirements, and regulatory approvals are necessary.
