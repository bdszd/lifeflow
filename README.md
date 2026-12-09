# LifeFlow

A lightweight personal record system for projects, activities, and meaningful milestones.

## Core records
- **Project** — a long-running project with a living description and outline.
- **Activity** — a record of something that actually happened, optionally linked to a project.
- **Mark** — an important event in a project's history, linked to a project and optionally an activity.

## Backend
The API is built with Rust, Axum, SQLx, and PostgreSQL.

Directory ownership:
- `main.rs`: process startup and configuration.
- `app.rs`: HTTP route composition.
- `state.rs`: shared application state.
- `error.rs`: common API errors.
- `common/`: shared response and pagination types.
- `infrastructure/`: database connection and migrations.
- `modules/{project,activity,mark}/`: each module owns its models, handlers, and repository.

Handlers implement HTTP-level validation and delegate all SQL operations to repositories. The PostgreSQL pool is encapsulated by the infrastructure `Database` type.

## Local development
1. Create a PostgreSQL database.
2. Copy `.env.example` to `.env` and set `DATABASE_URL`.
3. Run `cargo run -p lifeflow-api`.

Migrations run automatically when the API starts. The server binds to `127.0.0.1:8080` by default.

API authentication and authorization are not implemented yet; do not expose this service publicly.

## Verification
- `cargo fmt --all -- --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`

For PostgreSQL repository integration tests, set `TEST_DATABASE_URL`. GitHub Actions provisions a disposable PostgreSQL service for CI.

## Interaction protocol
The user-facing `W / R / Review / Mark` protocol is documented in [docs/INTERACTION_PROTOCOL.md](docs/INTERACTION_PROTOCOL.md). HTTP details are in [docs/API_CONTRACT.md](docs/API_CONTRACT.md).