# banking-app

Personal banking and finance app with a Rust API, React UI, WebAuthn passkeys, and MCP servers for fraud scoring and insights.

This is a **demo / educational** project. It is not a licensed bank, not production-ready for real money, and not a substitute for regulated financial software.

## Features

- Accounts, transfers, deposits, and withdrawals
- JWT sessions plus WebAuthn passkeys
- Budgets, bills, goals, debts, net worth, and investments
- Real-time updates over WebSockets
- Stock quotes and market overview
- Admin tools: users, roles, audit logs, system health
- MCP servers for fraud detection, spending insights, and market data

## Repository layout

| Path | What it is |
| --- | --- |
| [`banking-app-be`](banking-app-be) | Rust backend (Axum, Diesel, PostgreSQL, Redis) |
| [`banking-app-fe`](banking-app-fe) | React 19 + Vite frontend |
| [`banking-app-mcp`](banking-app-mcp) | Python MCP servers (fraud, insights, stocks) |
| [`banking-app-be/frontend-api`](banking-app-be/frontend-api) | TypeScript API client |

## Stack

- **Backend:** Rust 2024 edition, Axum 0.8, Diesel 2.3, PostgreSQL 18, Redis 8, WebAuthn
- **Frontend:** React 19, React Router 7, Vite 8, Vitest 4
- **MCP:** Python 3.10+, MCP SDK 2, scikit-learn
- **Deploy:** Docker Compose, optional Kubernetes manifests under `banking-app-be/k8s`

## Quick start

### 1. Backend (API + Postgres + Redis)

```bash
git clone https://github.com/siewong007/banking-app.git
cd banking-app/banking-app-be
docker compose up --build
```

- API: http://localhost:8080
- Health: http://localhost:8080/api/v1/health
- Swagger UI: http://localhost:8080/swagger-ui

### 2. Frontend

In a second terminal:

```bash
cd banking-app/banking-app-fe
npm install
npm run dev
```

UI: http://localhost:3000 (Vite proxies `/api` to the backend).

### 3. MCP servers (optional)

```bash
cd banking-app/banking-app-mcp
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
python fraud_detection_server.py
```

See [`banking-app-mcp/README.md`](banking-app-mcp/README.md) for Claude Desktop config.

## Demo users

Seeded by backend migrations. **Local development only.**

| Role | Email | Password |
| --- | --- | --- |
| Admin | `admin@banking.test` | `password123` |
| User | `john.doe@banking.test` | `password123` |
| User | `jane.smith@banking.test` | `password123` |

## Scripts

**Backend** (`banking-app-be`)

```bash
cargo test
cargo run
cargo fmt && cargo clippy
```

**Frontend** (`banking-app-fe`)

```bash
npm run dev
npm test
npm run build
```

## Configuration

Copy and edit env files rather than committing secrets.

- Backend: `DATABASE_URL`, `REDIS_URL`, `JWT_SECRET`, `BANKING_WEBAUTHN__RP_ID`, `BANKING_WEBAUTHN__RP_ORIGIN`
- Frontend: `banking-app-fe/.env.example` (`VITE_API_URL`, `VITE_WS_URL`)
- Stocks MCP: `ALPHA_VANTAGE_API_KEY` (falls back to mock data)

WebAuthn origin for local UI is `http://localhost:3000`.

## Docs

- Backend: [`banking-app-be/README.md`](banking-app-be/README.md)
- Frontend: [`banking-app-fe/README.md`](banking-app-fe/README.md)
- MCP: [`banking-app-mcp/README.md`](banking-app-mcp/README.md)
- Kubernetes: [`banking-app-be/k8s/README.md`](banking-app-be/k8s/README.md)
- Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Code of conduct: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)

## License

[MIT](LICENSE)

## Disclaimer

Do not run this against real customer funds, real KYC data, or a public internet endpoint without a full security review, threat model, and legal/compliance work. Demo credentials in this README exist only so you can click through the UI locally.
