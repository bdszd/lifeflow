# Authentication crate

`crates/auth` is a standalone authentication and session library. It is deliberately **not connected** to `apps/api`, the Axum router, application state, or the current database schema.

## Responsibilities

- `credential`: Argon2id password hashing and verification; defines a credential persistence boundary.
- `session`: opaque session token issuance, digest-only persistence, validation, expiration, single-session revocation, and user-wide revocation.
- `error`: authentication-specific error types.
- Repository traits define the persistence boundary. This crate contains no SQLx/PostgreSQL adapter and does not create or migrate tables.

## Session handling

A session token is generated from cryptographically secure random bytes. The raw token is returned only when the session is issued; the repository receives only its SHA-256 digest. Validation hashes the presented token and looks up the digest, then checks revocation and expiration.

## Current exclusions

- No Axum handlers or routes.
- No middleware or request extractors.
- No login/register/logout endpoints.
- No API state dependency or database connection.
- No changes to the existing LifeFlow migration.

The API can adopt this crate later through explicit adapters and routes. Until then, the existing API behavior remains unchanged.
