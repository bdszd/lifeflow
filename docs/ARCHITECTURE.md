# Initial Architecture

```text
HTTP entrypoint (main.rs)
        |
        v
Application router (app.rs)
        |
        +---- Project module
        +---- Activity module
        +---- Mark module
        |
        v
Module handlers
        |
        v
Module repositories (SQL / PostgreSQL access)
        |
        v
PostgreSQL
```

Each business module owns its HTTP handlers, request/response models, and repository. Handlers deal with HTTP concerns and delegate persistence to repositories; SQL statements stay out of handlers.

## API shared infrastructure

- `state.rs`: shared application state and database pool.
- `error.rs`: centralized API error mapping.
- `app.rs`: route composition.
- `main.rs`: configuration, database pool, migrations, and server startup.

## First-version boundaries

- PostgreSQL is the source of truth.
- Project, Activity, and Mark are the only core record types.
- No task planner, attachment storage, or persisted chart output.
- API binds to localhost by default. Authentication and deployment hardening are required before public exposure.
- Frontend and ChatGPT transport adapter are separate follow-up layers.
