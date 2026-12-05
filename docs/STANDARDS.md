# Project Standards

This document defines how code, modules, and changes should be structured in this project. If a change conflicts with these rules, explain why in the pull request or update this document first.

## Stack

- Rust 2024
- Axum 0.8
- Tokio
- SQLx 0.9 + MySQL
- `tower-sessions` + `axum-login` for session authentication
- `serde` + `validator`
- `tracing` for logs
- SvelteKit frontend in `svelte/`

## Architecture

This is a **modular monolith**. Do not split it into microservices unless there is a concrete operational reason.

```text
handler -> service -> repository -> MySQL
```

Responsibilities:

| Layer | Responsibility |
| --- | --- |
| Handler | HTTP parsing, validation, session access, response mapping |
| DTO | Request and response shapes |
| Input | Service command types and conversions |
| Service | Business rules and use-case orchestration |
| Repository | SQL and persistence only |
| Entity | Database/domain representation, internal only |
| Contract | Trait for a service when callers need an abstraction |
| Utility | Cross-cutting helpers with no business rules |

Rules:

- Handlers must not contain SQL.
- Services must not contain `StatusCode`, `Json`, `CookieJar`, or other HTTP types.
- Repositories must not contain business rules.
- Entities must not be serialized directly to HTTP responses.
- Services are created once in `bootstrap.rs` and shared through `AppState`.
- Handlers must receive ready-made services from `AppState`, not construct them per request.

## Project layout

```text
src/
  main.rs              entry point only
  bootstrap.rs         config, DB, sessions, auth, queue, outbox
  app.rs               router and middleware
  state.rs             AppState with ready-to-use services
  config/              environment, database, logger, smtp
  modules/
    <feature>/
      dto.rs           request/response types
      input.rs         service command types
      entity.rs        persistence/domain model
      service.rs       business rules
      repository.rs    SQL
      contract/        traits, only when needed
      handlers/        HTTP handlers
      ws/              WebSocket event handlers (one file per event)
  shared/              shared contracts and generic helpers
  queues/              one module per background job (struct, handler, dispatch, spawn_worker)
  ws.rs                WebSocket transport: upgrade, auth, split socket, broadcast, dispatch
  outbox.rs            retry queue for failed side effects
  openapi.rs           OpenAPI document
  util/                HTTP, password, and other helpers
macros/                proc macros
migrations/            SQL migrations
svelte/                SvelteKit frontend
```

## Module rules

A feature module owns its own DTOs, service, repository, and handlers.

- Module names are singular: `user`, `auth`, `job`.
- A module must not reach into another module's internals.
- Cross-module access goes through the other module's service or a shared contract.
- `entity.rs` stays internal. Public user/domain data lives in `dto.rs` or a dedicated read model.
- Do not create `service.rs`, `contract/`, or `repository.rs` if the module does not need them. Avoid empty layers.

Example:

```text
modules/user/
  dto.rs          UserResponse
  entity.rs       User (contains password_hash, never serialized)
  input.rs        CreateInput
  service.rs      UserService
  repository.rs   UserRepository
  contract/       UserServiceContract
```

## Naming

| Item | Convention | Example |
| --- | --- | --- |
| Module | snake_case, singular | `user`, `auth` |
| Type | PascalCase | `UserService`, `UserResponse` |
| Function/method | snake_case | `find_by_username` |
| Handler file | action name | `login.rs`, `register.rs` |
| Request DTO | `<Action>Request` | `LoginRequest` |
| Response DTO | `<Entity>Response` | `UserResponse` |
| Service input | `<Action>Input` | `CreateInput` |
| Entity | singular noun | `User` |
| Queue job | action noun | `SendEmail` |
| Migration | `YYYYMMDDHHMMSS_description.sql` | `20261203061255_create_jobs_table.up.sql` |

## API rules

All API responses use the same envelope:

```json
{
  "success": true,
  "message": "Logged in successfully",
  "data": {}
}
```

Errors:

```json
{
  "success": false,
  "message": "Validation failed",
  "data": null,
  "errors": {
    "email": "Email is invalid"
  }
}
```

- Use `ApiResponse` for success responses.
- Use `AppError` for errors.
- Return `401` for unauthenticated or invalid credentials.
- Return `400` with `errors` for validation failures.
- Return `404` when a resource does not exist.
- Do not expose SQL errors, stack traces, or internal paths to clients.
- Request bodies must be parsed with `ValidJson<T>` unless there is a documented reason not to validate.

## Authentication and session rules

- Authentication uses `tower-sessions` + `axum-login`.
- Do not add JWT, refresh-token, or custom session logic without a written decision.
- Handlers that need the current user use `AuthSession<AuthBackend>`.
- Public auth responses use `UserResponse`, never `User`.
- `User` may contain `password_hash` and must stay internal.
- `session_auth_hash` must use a value that changes when credentials change.
- Session cookie defaults:
  - name: `session`
  - HTTP-only: true
  - SameSite: `Lax`
  - `Secure`: controlled by `SESSION_SECURE`
- Set `SESSION_SECURE=true` in production.
- Add rate limiting to login and register before public deployment.
- Add CSRF protection when the frontend and API are on different sites.

## Database rules

- Use SQLx with bound parameters.
- Never interpolate user input into SQL strings.
- Table and column names may only come from static constants or macros.
- Multi-write use cases must use a transaction.
- Unique constraint errors must be mapped to a validation response, not a `500`.
- Migrations are append-only. Do not edit an already-applied migration.
- Keep migrations small and reversible when practical.
- Session storage uses the `sessions` table in the application database.

## Repository rules

- Repositories hold SQL only.
- Return entities or domain results, not HTTP responses.
- Keep generic helpers (`shared/repository.rs`) for simple lookups only.
- Write explicit queries for complex reads and reports.
- Avoid `SELECT *` in new code unless the table-to-struct mapping is stable and intentional.

## Service rules

- Services own business rules.
- Services must be independent of HTTP.
- Services may call repositories and other services.
- Throw domain-meaningful errors (`NotFound`, `Conflict`, `Forbidden`, `InvalidCredentials`).
- Do not return `User` outside the module if only public data is needed. Use `UserResponse` or another read model.
- Constructor injection is preferred:

```rust
UserService::new(pool)
AuthService::new(config, Arc<UserService>)
```

## Queue rules

- Background jobs use Apalis with the MySQL backend.
- One job type per file in `src/queues/`.
- Job handlers are async functions in the same file as the job struct.
- Start one worker per job type in `src/queues/mod.rs`.
- Each job module exposes `spawn_worker` so the registry stays a one-line change.

## WebSocket rules

- Transport (upgrade, auth handshake, split socket, broadcast) lives in `src/ws.rs`.
- Event handlers live in `src/modules/<feature>/ws/<event>.rs`, one file per event.
- `src/ws.rs` dispatches incoming events to the feature module handler; it must not contain business logic.
- WebSocket handlers follow the same layering: parse in `ws.rs`, business logic in the module's service/repository.
- Authenticated sockets use the session cookie; unauthenticated upgrades return `401`.
- Keep the protocol minimal: JSON envelope `{ "event", "from", "data" }`.
- Jobs must be idempotent.
- Do not block the async runtime. Use async clients or `spawn_blocking` for CPU-heavy work.
- Jobs that create side effects must have retry limits and clear error messages.
- A placeholder job must say so explicitly in its handler and documentation.
- `apalis-mysql` is pinned to `1.1.0` for MariaDB 10.11 compatibility. Do not upgrade without testing the MySQL query collation and migration path.

## Configuration rules

- Configuration comes from environment variables.
- Secrets must never be committed. Use `.env.example` for placeholders.
- `Config` is the only place that reads environment variables.
- Do not hardcode CORS origins, API URLs, cookie settings, or ports in handlers.
- Required configuration must fail fast at startup.

## Error rules

- Use `AppError` at the HTTP boundary.
- Log internal errors with context.
- Do not log passwords, session IDs, tokens, or full request bodies containing secrets.
- A user-facing error message must not reveal database or infrastructure details.
- Validation messages should be field-specific.

## Frontend rules

- The SvelteKit app lives in `svelte/`.
- API calls go through `svelte/src/lib/api/`, not directly from components.
- Use the same-origin `/api/v1` path. Vite proxies `/api` in development; production must route `/api` through the reverse proxy.
- Do not store session tokens in `localStorage`. Authentication uses the HTTP-only session cookie.
- Protected routes must guard with `me()` and redirect to `/auth/login` on `401`.
- Handle `ApiError.errors` and display field-level validation messages.
- Use `svelte-check` and `npm run build` before merging.
- Follow the existing `#lib` alias convention.

## Testing rules

Required checks before merging:

```sh
cargo fmt
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

Frontend:

```sh
cd svelte
npm run check
npm run build
```

Testing expectations:

- Unit tests live next to the code with `#[cfg(test)]`.
- Integration tests use `sqlx::test` or a disposable MySQL database.
- Router tests use `tower::ServiceExt::oneshot`.
- Run integration tests with `DATABASE_URL` pointing at a server where the test user can create databases.
- Auth changes must cover register, login success, login failure, logout, and `me`.
- Session changes must verify cookie behavior.
- Queue changes must include a test that runs the worker and observes a completed job.
- Do not merge a behavior change without a test or a documented reason.

Shutdown expectations:

- The HTTP server must drain in-flight requests on `SIGTERM` and Ctrl+C.
- Background workers and cleanup tasks must be cancelled and awaited, not dropped.
- A behavior change to startup or shutdown needs a manual log check or a test.

## Security checklist

- Passwords use Argon2.
- Session cookies are HTTP-only and `Secure` in production.
- Login and register are rate limited.
- CORS allows only trusted origins.
- Request body size is limited.
- Error responses do not leak internals.
- Dependencies are checked with `cargo audit` and `cargo deny`.
- Secrets are not logged or committed.
- `.env` and `logs/` remain untracked.

## Git rules

- Use conventional commits:
  - `feat: ...`
  - `fix: ...`
  - `refactor: ...`
  - `docs: ...`
  - `chore: ...`
  - `test: ...`
- Keep commits focused.
- Do not commit `.env`, logs, `node_modules`, or generated build output.
- Include migration files with the code that needs them.
- Update `README.md` or `todo.md` when behavior or operational steps change.

## Definition of done

A change is done when:

- [ ] The behavior is implemented in the correct layer.
- [ ] No entity with secrets is returned from an HTTP handler.
- [ ] Errors use the standard envelope.
- [ ] Validation is applied at the request boundary.
- [ ] Multi-write operations use a transaction.
- [ ] Relevant tests exist and pass.
- [ ] `cargo fmt`, `cargo check`, `cargo clippy`, and `cargo test` pass.
- [ ] Frontend checks pass if frontend code changed.
- [ ] Documentation is updated.
- [ ] No secret, log, or generated file is committed.

## Known gaps

These are accepted temporarily but should not become the standard:

- CSRF protection is not implemented (not needed while FE and API share an origin).
- The `send_email` handler still needs a real provider in non-development environments (SMTP is wired; defaults to no-op when `SMTP_HOST` is unset).
- Integration tests require a running MySQL/MariaDB server (`DATABASE_URL`).
- Metrics and distributed tracing export are not wired yet.
