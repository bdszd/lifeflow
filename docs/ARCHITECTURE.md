# Backend Architecture

HTTP client -> app.rs (route composition) -> module handlers -> module repositories -> infrastructure/database.rs -> PostgreSQL.

## Shared application layers
- `main.rs`: configuration, connection initialization, migrations, and server startup.
- `app.rs`: combines module routers.
- `state.rs`: shared application state.
- `error.rs`: maps application/database errors into a stable JSON error envelope.
- `common/`: shared response envelopes and pagination types.
- `infrastructure/database.rs`: owns the SQLx pool and migration execution. The raw pool is not exposed to HTTP handlers.

## Business module ownership
Each business module owns `model.rs`, `handlers/`, `repository.rs`, and `mod.rs`. Operation-specific handlers live in separate files under `handlers/`.
- Models define persistence entities and HTTP input/query structures.
- Handlers perform HTTP extraction, input validation, and response construction.
- Repositories contain all SQL statements and PostgreSQL persistence operations.
- Module roots export functionality and construct routes.

A handler must not issue SQL directly. A module should not reach into another module's repository; cross-module use cases should be coordinated in a dedicated application/service layer when they arise.

## Current scope
- Project, Activity, and Mark are the only core record types.
- No task planner, attachment storage, or persisted chart output.
- The API binds to localhost by default.
- Authentication and authorization are not implemented. Public deployment is blocked until those controls are added.
- The ChatGPT transport adapter and frontend remain separate from the domain API.