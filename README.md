# LifeFlow

A lightweight personal record system for projects, activities, and meaningful milestones.

## Core records
- **Project** — a long-running project with a living description and outline.
- **Activity** — a record of something that actually happened, optionally linked to a project.
- **Mark** — an important event in a project's history, linked to a project and optionally an activity.

## Frontend

The static frontend lives in `apps/web/`. The current deployment blueprint hosts it as a Render Static Site.

The API base URL is configured in `apps/web/config.js` before `api.js` loads:
```js
window.LIFEFLOW_API_BASE = "https://your-lifeflow-api.onrender.com";
```
For local development only, the client falls back to `http://127.0.0.1:8080` when opened from localhost. On a hosted site, an empty API URL fails closed instead of sending personal requests to localhost.

## Backend

The API is built with Rust, Axum, SQLx, and PostgreSQL.

Directory ownership:
- `main.rs`: process startup and configuration.
- `app.rs`: HTTP route composition.
- `state.rs`: shared application state.
- `error.rs`: common API errors.
- `common/`: shared response and pagination types.
- `infrastructure/`: database connection and migrations.
- `modules/{project,activity,mark,auth}/`: each module owns its models, handlers, and repository.

The API requires a single pre-provisioned account. It is initialized from environment variables and cannot be created through a public registration endpoint. Protected API routes require a valid Bearer session token. The health endpoint remains public for platform health checks.

## Local development

1. Create a PostgreSQL database.
2. Copy `.env.example` to `.env` and set `DATABASE_URL`, `LIFEFLOW_ADMIN_USERNAME`, and `LIFEFLOW_ADMIN_PASSWORD`.
3. Run `cargo run -p lifeflow-api`.
4. Serve the frontend from `apps/web/` using a local static server.

Migrations run automatically when the API starts. The server binds to `127.0.0.1:8080` by default; managed platforms can provide `PORT` and the service binds to `0.0.0.0:$PORT`.

## Deployment

The current deployment target is **Render (Singapore) for the API and static frontend, with Neon PostgreSQL (Singapore)**.

- `Dockerfile` builds the Rust API.
- `render.yaml` defines the API web service and frontend static site.
- Neon provides the PostgreSQL database; its connection string is supplied to Render as the `DATABASE_URL` secret.
- The API runs migrations automatically at startup and bootstraps the one allowed account from `LIFEFLOW_ADMIN_USERNAME` and `LIFEFLOW_ADMIN_PASSWORD`.
- `CORS_ALLOWED_ORIGIN` must exactly match the deployed frontend origin (scheme + hostname, without a path).
- After Render assigns the API's public URL, set that URL in `apps/web/config.js` as `window.LIFEFLOW_API_BASE`.

Do not commit database URLs, passwords, or tokens. Do not expose the PostgreSQL database publicly unless there is a specific operational need.

The free Render web-service tier may sleep when idle, so the first API request after inactivity can be delayed. Neon may also scale compute down while idle, which can add a cold-start delay to the first database request. Review the current provider limits, retention, backups, and storage quotas before storing important records.

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) for the deployment sequence and environment-variable checklist.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`

GitHub Actions provisions a disposable PostgreSQL service for integration tests.

## Interaction protocol

The user-facing `W / R / Review / Mark` protocol is documented in [docs/INTERACTION_PROTOCOL.md](docs/INTERACTION_PROTOCOL.md). HTTP details are in [docs/API_CONTRACT.md](docs/API_CONTRACT.md).
