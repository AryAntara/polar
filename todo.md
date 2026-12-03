# Improvement TODO

Ordered by impact. Keep each change small and verify the behavior it affects.

## P0 — Make the current flow reliable

- [x] Remove the database URL `print!` from `src/config/db.rs`. Keep credentials out of process output.
- [x] Align the refresh cookie path with `/api/v1/auth` and use the same path when clearing it.
- [ ] Complete the refresh token lifecycle: validate the stored hash and expiry, rotate tokens on refresh, revoke them on logout, and remove expired rows. `login` currently inserts tokens that cannot be used.
- [x] Fix the login response contract: `expires_in` is now the TTL in seconds.
- [x] Align `svelte/src/lib/api/auth.ts` with the backend register/login contract and remove the `/auth/me` call.

## P1 — Improve maintainability

- [x] Break the `user → auth` dependency: conversions now live in the auth module.
- [ ] Handle duplicate registration at the database constraint too. Two simultaneous requests can pass `is_taken`; map the unique constraint error to a validation response.
- [ ] Add focused integration tests for register, login success and failure, refresh rotation, and cookie attributes. Unit tests cover JWT and password helpers only.
- [ ] Stop tracking `.env` and generated `logs/` files. `.gitignore` and `.env.example` are ready, but `.env` is still tracked; run `git rm --cached .env` after checking for committed credentials.

## P2 — Simplify the boilerplate

- [ ] Reassess the generic repository and per-request `Arc` setup once the core flows are complete.
- [ ] Make the CORS origin and frontend API base URL configurable for environments beyond local development.
- [ ] Replace the `send_email` placeholder with a real provider.
