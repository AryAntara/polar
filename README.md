# a-basic

Small Axum + MySQL API with session authentication and a SvelteKit frontend in `svelte/`.

The goal of this repository is to stay easy to follow: one feature per module, a thin HTTP layer, and plain SQL in repositories.

## Requirements

- Rust (edition 2024)
- MySQL 8+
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
| `SESSION_SECURE` | no | `false` | Set `true` when served over HTTPS |

## Authentication

Login sets an HTTP-only session cookie named `session`. The cookie is backed by the `sessions` table in the application database via `tower-sessions`, and `axum-login` stores the authenticated user in it.

Auth endpoints:

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/health` | Health check, returns plain `OK` |
| `POST` | `/api/v1/auth/register` | Register a user and start a session |
| `POST` | `/api/v1/auth/login` | Log in and start a session |
| `POST` | `/api/v1/auth/logout` | Destroy the current session |
| `GET` | `/api/v1/auth/me` | Return the current user |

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
  main.rs              startup: config, DB, sessions, queue, router
  config/              env parsing, DB pool, logging
  modules/
    auth/              session backend, login/register/logout/me, DTOs
    user/              user entity, service, repository
  shared/              service/repository contracts + generic table repository
  queues/              one file per background job
  util/
    http/              response envelope, errors, JSON validation, CORS
    queue/             queue client, worker loop, handler registry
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
- Services implement a contract trait from `contract/service.rs`.
- Repositories implement `RepositoryContract` and hold the SQL.
- `AppError` converts errors to the JSON error envelope.

## Adding a feature

1. Create `src/modules/<name>/` with `dto.rs`, `entity.rs`, `input.rs`, `contract/`, `service.rs`, `repository.rs`, and `handlers/`.
2. Add the module to `src/modules/mod.rs`.
3. Build the service in `ServiceContract::boot`, then call it from a handler.
4. Mount the router in `main.rs` under `/api/v1/<name>`.
5. Add the table migration in `migrations/`.

Keep contract methods documented in one line:

```rs
// Find a user by username or return NotFound
fn find_by_username(&self, username: &str) -> impl AsyncResult<Result<User, AppError>>;
```

## Background jobs

Jobs are stored in the `jobs` table.

- Register a handler in `src/queue.rs` with `registry.register::<MyJob>()`.
- Dispatch it with `Queue::client(db).dispatch(job).await`.
- The worker starts in `main` and polls one job per second, with 3 attempts by default and a 5 second retry delay.

`send_email` is currently a placeholder that only logs; wire a real provider in `src/queues/send_email.rs`.

## Frontend

```sh
cd svelte
npm install
npm run dev
```

The frontend expects the API at `http://localhost:8000`. See `svelte/README.md` for SvelteKit commands.

## Checks

```sh
cargo fmt
cargo check
cargo test
```

`cargo test` covers password hashing. Add tests next to the code they cover with `#[cfg(test)]`.

## Current gaps

- Login and register are not rate limited yet.
- Duplicate registration is checked in the service; a simultaneous request can still hit the database unique constraint.
- The frontend is still catching up with the backend contract.
