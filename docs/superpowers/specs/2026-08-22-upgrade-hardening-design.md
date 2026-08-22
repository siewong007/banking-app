# Upgrade & Hardening Design — banking-app

Date: 2026-08-22
Status: Approved

## Goal
Bring every component to latest dependencies, verify via smoke tests, harden via static+dynamic security testing, polish end-user UX, and add community docs.

## Scope Decisions (user-approved)
- **Upgrade depth**: Full bleeding edge — includes Diesel 1.4→2.x migration and CRA→Vite migration.
- **Pentest**: Static audits (cargo audit, npm audit, pip-audit, secret scan) **plus** dynamic probes against a running docker-compose stack (SQLi, JWT tampering/expiry, IDOR between seeded users, rate limits, security headers, error leakage).
- **Usability**: End-user UX — shared toasts, loading/error/empty states, form validation feedback, accessibility pass.
- Docs: root README rewrite, CONTRIBUTING.md, CODE_OF_CONDUCT.md (Contributor Covenant v3).

## Components
| Path | Stack | Key upgrades |
|---|---|---|
| `banking-app-be` | Rust / Axum / Diesel | axum 0.8, diesel 2.x, webauthn-rs 0.5, reqwest 0.12, edition 2024 |
| `banking-app-fe` | React (CRA) | Vite + vitest migration; React 19, router 7 latest |
| `banking-app-mcp` | Python MCP servers | pinned requirements.txt with latest `mcp` |
| `banking-app-be/frontend-api` | TS client | typescript ^5.9, @types/react ^19 |

## Execution Order
1. Dependency upgrades (backend → frontend → mcp → api-client), staged per component.
2. Smoke tests: `cargo build`/`cargo test`, vitest run, docker-compose boot + health/login probe, MCP import/list-tools check.
3. Penetration test on upgraded stack; fix or document findings.
4. UX upgrade pass.
5. Docs (README, CONTRIBUTING, CODE_OF_CONDUCT).

## Risks
- Diesel 1→2 touches most of ~40 source files; mitigated by compiler-driven fixes + full test suite.
- CRA→Vite changes entry points/env vars (`REACT_APP_*` → `VITE_*`, `%PUBLIC_URL%` removal).
- Dynamic pentest requires seeded sample users (provided by migrations).

## Verification
Each phase ends with its own verification step; final gate = green smoke suite + pentest report with no unmitigated criticals.
