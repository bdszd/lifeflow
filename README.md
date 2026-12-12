# LifeFlow

A lightweight personal record system for projects, activities, and meaningful milestones.

## Core records

- **Project** — a long-running project with a living description and outline.
- **Activity** — a record of something that actually happened, optionally linked to a project.
- **Mark** — an important event in a project's history, linked to a project and optionally an activity.

## Frontend

The static frontend lives in `apps/web/` and is deployed as a Render Static Site.

The API base URL is configured in `apps/web/config.js` before `api.js` loads:

```js
window.LIFEFLOW_API_BASE = "https://your-lifeflow-api.onrender.com";
```

Leave it empty during local-only development if the frontend is opened from `localhost` or `127.0.0.1`; the client then uses `http://127.0.0.1:8080`. A hosted frontend with an empty API URL fails closed.

## Backend

The API is built with Rust, Axum, SQLx, and PostgreSQL.

- `main.rs`: process startup and configuration.
- `app.rs`: HTTP route composition.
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
5. Serve `apps/web/` using a local static server.

Migrations run automatically at API startup. The server binds to `127.0.0.1:8080` by default; managed platforms provide `PORT` and the server binds to `0.0.0.0:$PORT`.

## Deployment

The planned personal deployment uses **Render in Singapore** for the Rust API, **Render's global CDN** for the static frontend, and **Neon PostgreSQL in Singapore**.

- `Dockerfile` builds the Rust API.
- `render.yaml` defines the API web service and frontend static site in Singapore.
- `DATABASE_URL` is the Neon pooled connection string for normal application queries.
- `DATABASE_URL_DIRECT` is the Neon direct connection string used for SQLx migrations, which require session-level PostgreSQL advisory locks.
- `LIFEFLOW_ADMIN_USERNAME` and `LIFEFLOW_ADMIN_PASSWORD` initialize the single account. There is no registration endpoint.
- `CORS_ALLOWED_ORIGIN` must exactly match the deployed frontend origin.
- After Render assigns the API's public URL, set it in `apps/web/config.js`.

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
