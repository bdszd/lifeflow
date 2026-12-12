# LifeFlow

A lightweight personal record system for projects, activities, and meaningful milestones.

## Core records

- **Project** — a long-running project with a living description and outline.
- **Activity** — a record of something that actually happened, optionally linked to a project.
- **Mark** — an important event in a project's history, linked to a project and optionally an activity.

## Frontend

The frontend lives in `apps/web/` and is bundled into the API Docker image. In deployment, the browser loads the UI and API from the same HTTPS origin. This avoids cross-site cookie restrictions and keeps the private session cookie first-party.

For local development, serve `apps/web/` with a local static server and run the API on `127.0.0.1:8080`.

## Backend

The API is built with Rust, Axum, SQLx, and PostgreSQL.

- `main.rs`: process startup and configuration.
- `app.rs`: HTTP route composition and same-origin frontend serving.
- `state.rs`: shared application state.
- `error.rs`: common API errors.
- `common/`: shared response and pagination types.
- `infrastructure/`: database connection and migrations.
- `modules/{project,activity,mark,auth}/`: module-owned models, handlers, and repositories.

LifeFlow supports one pre-provisioned account. There is no public registration or user-management flow. Protected API routes require a valid server-issued session cookie (`HttpOnly`, `SameSite=Lax`, and `Secure` by default); the health endpoint and login endpoint are public. State-changing browser requests must include the exact configured frontend `Origin`.

## Local development

1. Create a PostgreSQL database.
2. Copy `.env.example` to `.env` and set `DATABASE_URL`, `LIFEFLOW_ADMIN_USERNAME`, and `LIFEFLOW_ADMIN_PASSWORD`.
3. For local PostgreSQL, `DATABASE_URL_DIRECT` may be left empty; the API falls back to `DATABASE_URL` for migrations.
4. Run `cargo run -p lifeflow-api`.
5. Serve `apps/web/` using a local static server. Set `CORS_ALLOWED_ORIGIN` to that server's exact origin. The frontend uses the local API URL when opened from localhost or 127.0.0.1.

Migrations run automatically at API startup. The server binds to `127.0.0.1:8080` by default; managed platforms provide `PORT` and the server binds to `0.0.0.0:$PORT`.

## Deployment

The personal deployment uses one **Render Singapore** Docker web service for both the Rust API and frontend, with **Neon PostgreSQL in Singapore**. Serving both from one origin is intentional: it makes the HttpOnly session cookie first-party and avoids cross-site cookie blocking.

- `Dockerfile` builds the Rust API and copies `apps/web/` into the runtime image.
- `render.yaml` defines the single Render web service.
- `DATABASE_URL` is the Neon pooled connection string for normal application queries.
- `DATABASE_URL_DIRECT` is the Neon direct connection string used for SQLx migrations, which require session-level PostgreSQL advisory locks.
- `LIFEFLOW_ADMIN_USERNAME` and `LIFEFLOW_ADMIN_PASSWORD` initialize the single account on first startup. Later restarts do not overwrite the stored password; use the password-change flow to change it. There is no registration endpoint.
- `CORS_ALLOWED_ORIGIN` must exactly match the deployed app origin, for example `https://lifeflow.onrender.com`.

Never commit database URLs, passwords, or access tokens. Keep PostgreSQL access restricted; the API should connect using the provider's connection URLs.

The free Render web-service tier can sleep while idle, and Neon Free compute can scale to zero. The first request after inactivity may therefore take longer. Review current provider quotas, retention, and backup options before storing important long-term records.

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) for the deployment sequence and environment-variable checklist.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`

GitHub Actions provisions a disposable PostgreSQL service for integration tests and builds the deployment Docker image.

## Interaction protocol

The user-facing `W / R / Review / Mark` protocol is documented in [docs/INTERACTION_PROTOCOL.md](docs/INTERACTION_PROTOCOL.md). HTTP details are in [docs/API_CONTRACT.md](docs/API_CONTRACT.md).
