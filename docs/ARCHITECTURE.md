# Initial Architecture

ChatGPT / Web UI -> LifeFlow interaction protocol (W / R / Review / Mark) -> Rust + Axum HTTP API -> PostgreSQL.

The interaction protocol is a business-level contract. MCP, a custom connector, or the web client can be transport adapters later; the API and database model do not depend on a specific ChatGPT connection method.

## First-version boundaries
- PostgreSQL is the source of truth.
- Project, Activity, and Mark are the only core record types.
- No task planner, attachment storage, or persisted chart output.
- API binds to localhost by default. Authentication and deployment hardening are required before public exposure.
- Frontend is not included in this backend foundation.
