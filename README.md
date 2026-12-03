# a-basic

Small Axum + MySQL + JWT API with a SvelteKit frontend in `svelte/`.

The goal of this repository is to stay easy to follow: one feature per module, a thin HTTP layer, and plain SQL in repositories.

## Requirements

- Rust (edition 2024)
- MySQL 8+
- Node.js + npm (only for the frontend)

## Setup

```sh
cp .env.example .env
```

Fill in `DB_URL` and `JWT_SECRET`, then create the database:

```sql
CREATE DATABASE a_basic CHARACTER SET utf8mb4;
```

```sh
cargo run
```

Migrations in `migrations/` run automatically on startup. The server listens on `HOST:PORT` from `.env` (default `localhost:8000`).

## Environment

| Name | Required | Default | Description |
| --- | --- | --- | --- |
| `DB_URL` | yes | — | MySQL connection URL |
| `HOST` | no | `localhost` | Bind host |
| `PORT` | no | `8000` | Bind port |
| `JWT_SECRET` | yes | — | Access token signing secret |
| `JWT_ACCESS_TTL_SECS` | yes | — | Access token lifetime in seconds |
| `JWT_REFRESH_TTL_SECS` | yes | — | Refresh token lifetime in seconds |

`JWT_ACCESS_TTL_SECS` and `JWT_REFRESH_TTL_SECS` must be set because they are parsed as required numbers.

## Endpoints

All API responses use this envelope:

```json
{
  "success": true,
  "message": "Logged in successfully",
  "data": {}
}
```

Errors use the same shape with `success: false`, `data: null`, and an optional `errors` object for field validation.

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/health` | Health check, returns plain `OK` |
| `POST` | `/api/v1/auth/register` | Register a user |
| `POST` | `/api/v1/auth/login` | Log in; returns an access token and sets the refresh cookie |

Login response `data`:

```json
{
  "access_token": "…",
  "token_type": "Bearer",
  "expires_in": 3600,
  "user": { "username": "…", "name": "…", "email": "…" }
}
```

`expires_in` is a lifetime in seconds, not a timestamp. The refresh token is stored in an HTTP-only `REFRESH_TOKEN` cookie scoped to `/api/v1/auth`.

## Project structure

```text
src/
  main.rs              startup: config, DB, migrations, queue, router
  config/              env parsing, DB pool, logging
  modules/
    auth/              register/login: DTOs, service, repository, handlers
    user/              user entity, service, repository
  shared/              service/repository contracts + generic table repository
  queues/              one file per background job
  util/
    http/              response envelope, errors, JSON validation, cookies, CORS
    queue/             queue client, worker loop, handler registry
    jwt.rs             access token + refresh token helpers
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
   |          +-- business rules (hashing, tokens, queue jobs)
   +-- parse/validate JSON, map errors to HTTP
```

- `ValidJson<T>` parses the body and runs `validator`.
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

`cargo test` covers JWT round-trips, refresh token hashing, and password hashing. Add tests next to the code they cover with `#[cfg(test)]`.

## Current gaps

- Refresh and logout endpoints are not implemented yet; the refresh cookie is issued but unused.
- Duplicate registration is checked in the service; a simultaneous request can still hit the database unique constraint.
- The frontend is still catching up with the backend contract.
