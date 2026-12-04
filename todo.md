# Improvement TODO

Ordered by impact. Keep each change small and verify the behavior it affects.

## P0 — Make the current flow reliable

- [x] Remove the database URL `print!` from `src/config/db.rs`. Keep credentials out of process output.
- [x] Replace JWT auth with `tower-sessions` + `axum-login`.
- [x] Add `login`, `logout`, and `me` endpoints backed by the session.
- [x] Align `svelte/src/lib/api/auth.ts` with the session auth contract.
- [x] Build services once in `bootstrap.rs` and share them through `AppState`.
- [x] Return `UserResponse` from auth endpoints instead of the `User` entity.
- [x] Add rate limiting to login and register.
- [x] Map duplicate registration to a conflict response.
- [ ] Add CSRF protection if the frontend and API are served from different sites.
- [x] Add health readiness checks for the database and worker.
- [x] Run integration tests against a real MySQL database for session login/logout/me.
- [x] Add graceful shutdown for the HTTP server, queue worker, and session cleanup task.

## P1 — Improve maintainability

- [x] Break the `user → auth` dependency: conversions now live in the auth module.
- [x] Handle duplicate registration at the database constraint too. Two simultaneous requests can pass `is_taken`; map the unique constraint error to a validation response.
- [x] Add integration tests for register, login success and failure, and session cookie attributes.
- [x] Stop tracking `.env` and generated `logs/` files.
- [x] Remove the unused `refresh_tokens` table and migration once no longer needed.
- [x] Make the CORS origin configurable through `CORS_ORIGIN`.

## P2 — Simplify the boilerplate

- [ ] Reassess the generic repository once the core flows are complete.
- [x] Make the CORS origin and frontend API base URL configurable for environments beyond local development.
- [x] Replace the custom queue with Apalis + MySQL storage.
- [ ] Replace the `send_email` placeholder with a real provider.
- [ ] Revisit the Apalis 1.1 pin after moving to MySQL 8+.
