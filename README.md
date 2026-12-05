# polar

Small Axum + MySQL API with session authentication and a SvelteKit frontend in `svelte/`.

The goal of this repository is to stay easy to follow: one feature per module, a thin HTTP layer, and plain SQL in repositories.

## Requirements

- Rust (edition 2024)
- MySQL 8+ or MariaDB 10.11+
- Node.js + npm (only for the frontend)

## Setup

```sh
cp .env.example .env
```

Fill in `DB_URL`, then create the database:

```sql
CREATE DATABASE a_basic CHARACTER SET utf8mb4;
```

```sh
cargo run
```

Migrations in `migrations/` run automatically on startup. The session table is created in the same database on first boot. The server listens on `HOST:PORT` from `.env` (default `localhost:8000`).

## Environment

| Name | Required | Default | Description |
| --- | --- | --- | --- |
| `DB_URL` | yes | — | MySQL connection URL |
| `HOST` | no | `localhost` | Bind host |
| `PORT` | no | `8000` | Bind port |
| `SESSION_TTL_SECS` | no | `1209600` | Session lifetime; refreshed on activity |
| `SESSION_ABSOLUTE_SECS` | no | `2592000` | Hard cap on session lifetime (seconds), even with activity |
| `CORS_ORIGIN` | no | `http://localhost:5173` | Origin allowed by CORS |
| `REQUEST_BODY_LIMIT` | no | `1048576` | Maximum request body size in bytes |
| `REQUEST_TIMEOUT_SECS` | no | `30` | Per-request timeout in seconds |
| `SMTP_HOST` | no | — | SMTP server host (unset = no-op in dev) |
| `SMTP_PORT` | no | `587` | SMTP server port |
| `SMTP_USERNAME` | no | — | SMTP auth username |
| `SMTP_PASSWORD` | no | — | SMTP auth password |
| `SMTP_FROM` | no | `noreply@localhost` | Sender address |

## Authentication

Login sets an HTTP-only session cookie named `session`. The cookie is backed by the `sessions` table in the application database via `tower-sessions`, and `axum-login` stores the authenticated user in it.

Auth endpoints:

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/ws` | WebSocket endpoint (authenticated, broadcast chat) |
| `GET` | `/health/ready` | Readiness check, verifies the database |
| `GET` | `/swagger-ui` | Interactive API documentation |
| `GET` | `/api-docs/openapi.json` | OpenAPI specification |
| `POST` | `/api/v1/auth/register` | Register a user and start a session |
| `POST` | `/api/v1/auth/login` | Log in and start a session |
| `POST` | `/api/v1/auth/logout` | Destroy the current session |
| `GET` | `/api/v1/auth/me` | Return the current user |
| `GET` | `/api/v1/auth/admin/ping` | Admin-only check (requires `admin` role) |

All API responses use this envelope:

```json
{
  "success": true,
  "message": "Logged in successfully",
  "data": {}
}
```

User data returned by the auth endpoints:

```json
{
  "username": "…",
  "name": "…",
  "email": "…"
}
```

Errors use the same shape with `success: false`, `data: null`, and an optional `errors` object for field validation.

## Project structure

```text
src/
  main.rs              entry point: logger + listener
  bootstrap.rs         config, DB, sessions, auth layer, queue
  app.rs               router + middleware
  state.rs             AppState with ready-to-use services
  config/              env parsing, DB pool, logging
  modules/
    auth/              session backend, login/register/logout/me, DTOs
    user/              user entity, public DTO, service, repository
  shared/              service/repository contracts + generic table repository
  queues/              one file per background job
  util/
    http/              response envelope, errors, JSON validation, CORS
    password.rs        Argon2 hashing
macros/                #[derive(Table)] table metadata
migrations/            SQL migrations, run on startup
svelte/                SvelteKit frontend
```

## Request flow

```text
handler -> service -> repository -> MySQL
   |          |            |
   |          |            +-- plain SQL
   |          +-- business rules (hashing, queue jobs)
   +-- parse/validate JSON, map errors to HTTP
```

- `ValidJson<T>` parses the body and runs `validator`.
- `AuthSession<AuthBackend>` extracts and verifies the current session user.
- Services are built once in `bootstrap.rs` and shared through `AppState`.
- Repositories implement `RepositoryContract` and hold the SQL.
- `AppError` converts errors to the JSON error envelope.

## Adding a feature

1. Create `src/modules/<name>/` with `dto.rs`, `entity.rs`, `input.rs`, `contract/`, `service.rs`, `repository.rs`, and `handlers/`.
2. Add the module to `src/modules/mod.rs`.
3. Build the service once in `bootstrap.rs`, put it in `AppState`, then call it from a handler.
4. Mount the router in `app.rs` under `/api/v1/<name>`.
5. Add the table migration in `migrations/`.

Keep contract methods documented in one line:

```rs
// Find a user by username or return NotFound
fn find_by_username(&self, username: &str) -> impl AsyncResult<Result<User, AppError>>;
```

## Background jobs

Jobs use [Apalis](https://apalis.dev) with the MySQL backend (`apalis-mysql`).

- Add a job struct and async handler in `src/queues/<name>.rs`.
- Dispatch it through a function in `src/queues/mod.rs`.
- Start one worker per job type in `src/queues/mod.rs`.
- The `jobs` and `workers` tables are created by migration.
- Retries, heartbeats, and orphan recovery are handled by Apalis.

`apalis-mysql` is pinned to `1.1.0` because its newer query files use `utf8mb4_0900_ai_ci`, which MariaDB 10.11 does not support. Revisit the pin when moving to MySQL 8+.

`send_email` is currently a placeholder that only logs; wire a real provider in `src/queues/send_email.rs`.

## Frontend

```sh
cd svelte
cp .env.example .env
npm install
npm run dev
```

The frontend calls `/api/v1` on its own origin. Vite proxies `/api` to `BACKEND_URL` (default `http://localhost:8000`) during development. In production, route `/api` to the Rust service through the same reverse proxy so the session cookie stays first-party.

Routes:

| Path | Description |
| --- | --- |
| `/` | Redirects to `/dashboard` |
| `/auth/login` | Login form |
| `/auth/register` | Register form |
| `/dashboard` | Protected user page |

See `svelte/README.md` for SvelteKit commands.

## Docker

Build the API image:

```sh
docker build -t polar .
docker run --rm -p 8000:8000 \
  -e DB_URL='mysql://user:pass@host:3306/polar' \
  -e SESSION_SECURE=true \
  polar
```

Migrations run on startup. The frontend is a separate SvelteKit app in `svelte/`.

Coding, module, API, database, and testing conventions are defined in [docs/STANDARDS.md](docs/STANDARDS.md).

## Checks

```sh
cargo fmt
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

Integration tests use `#[sqlx::test]`, which creates and drops a disposable database per test. Point it at a server where the user can `CREATE DATABASE`:

```sh
DATABASE_URL='mysql://root@127.0.0.1:3306/a_basic' cargo test
```

The suite covers password hashing, register, login success/failure, logout, `me`, cookie attributes, field validation, duplicate registration, and one end-to-end queue job. Unit tests live next to the code with `#[cfg(test)]`.

## Shutdown

The server handles `SIGTERM` and Ctrl+C. It stops accepting requests, finishes in-flight ones, then asks the Apalis worker and the expired-session cleanup task to stop and waits for them. Run migrations and shutdown are therefore safe during a rolling deploy.

## Current gaps

- Login and register are not rate limited yet.
- Duplicate registration is checked in the service; a simultaneous request can still hit the database unique constraint.
- The frontend still needs E2E coverage for login, register, logout, and the dashboard guard.
