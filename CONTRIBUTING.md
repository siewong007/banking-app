# Contributing to banking-app

Thanks for taking the time to contribute. This project is a personal banking and finance demo — not a production bank — and we welcome bug fixes, docs, tests, and well-scoped features.

## Ground rules

- Keep changes focused. One pull request, one purpose.
- Do not commit secrets, API keys, `.env` files, or production credentials.
- Treat the seeded demo users as local-only. Never reuse those passwords elsewhere.
- This is not a licensed financial institution. Do not add claims of regulatory compliance unless they are backed by real work and clearly documented.

## Development setup

Prerequisites:

- Rust 1.85+ (1.98 recommended)
- Node.js 20+ (24 LTS recommended)
- Python 3.10+ (for MCP servers)
- Docker and Docker Compose
- PostgreSQL 18 and Redis 8 if you run services without Compose

### Backend

```bash
cd banking-app-be
cargo fmt
cargo clippy
cargo test
cargo run
```

Set `DATABASE_URL` and `REDIS_URL` (see `banking-app-be/README.md`). Compose is the easiest path:

```bash
cd banking-app-be
docker compose up --build
```

### Frontend

```bash
cd banking-app-fe
npm install
npm run dev      # http://localhost:3000, API proxied to :8080
npm test
npm run build
```

### MCP servers

```bash
cd banking-app-mcp
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
python fraud_detection_server.py
```

## Branch and pull request workflow

1. Fork the repository (or create a branch if you have write access).
2. Create a branch from `main`: `git checkout -b feat/short-name`.
3. Make your change with tests when behavior changes.
4. Run the relevant checks above.
5. Open a pull request against `main`. Describe what changed and why.

Suggested prefixes: `feat/`, `fix/`, `docs/`, `chore/`, `test/`.

## What a good PR looks like

- Compiles and tests pass for the area you touched.
- New API surface is documented (README, Swagger annotations, or MCP tool docstring).
- UI changes include an empty/error path, not only the happy path.
- No drive-by refactors mixed into a bugfix unless they are required to land the fix.

## Reporting issues

Include:

- What you expected vs what happened
- Steps to reproduce
- Component (`banking-app-be`, `banking-app-fe`, `banking-app-mcp`)
- OS, Rust/Node/Python versions if relevant
- Logs with secrets redacted

Security-sensitive reports should not be filed as public issues if they expose a way to move money, steal sessions, or dump credentials. Open a private advisory on GitHub if you can, or contact the maintainer.

## Code of conduct

Be respectful. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
