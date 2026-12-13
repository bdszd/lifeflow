# LifeFlow deployment (Singapore)

This guide deploys the private, single-account LifeFlow instance with:

- **Render Singapore** — one Docker web service serving both the Rust API and frontend from the same HTTPS origin.
- **Neon Singapore** — PostgreSQL database.
- **GitHub** — source repository and automatic deploy trigger.

The Render service is explicitly pinned to the protected `main` branch. Pull-request checks validate changes but do not deploy the PR branch. After a PR is merged into `main`, Render's `checksPass` policy automatically deploys that branch revision only after its GitHub checks pass. This is automatic deployment, not a separate manual approval step.

No custom domain is required. Render assigns one HTTPS `onrender.com` address to the combined application. Keeping the frontend and API on the same origin is deliberate: the HttpOnly session cookie remains first-party and is not blocked as a third-party cookie.

## 1. Neon database

The Neon project `lifeflow` already exists in AWS Singapore. Its production branch is currently the empty branch named `production`. The API runs the eight checked-in SQL migrations automatically at startup; do not manually create the LifeFlow tables.

In the Neon Console, open the `production` branch and copy both connection strings:

- **Pooled** URL (hostname contains `-pooler`) → Render `DATABASE_URL`.
- **Direct** URL (hostname does not contain `-pooler`) → Render `DATABASE_URL_DIRECT`.

Both should use SSL. Treat both strings as passwords; never put them in GitHub, source files, or chat.

The direct migration connection is configured with a 25-second `statement_timeout` and a 5-second `lock_timeout`. These session settings are intentionally not applied to the pooled runtime connection: Neon uses PgBouncer transaction pooling, which does not support session-level `SET` and can leak settings between clients. Runtime requests are bounded by the HTTP request timeout; database-side statement timeouts for pooled traffic require a transaction-scoped or role-level configuration and must be designed separately. If a future migration legitimately needs a longer lock window, review and change the migration limits deliberately.

Render also sets `REQUIRE_SEPARATE_DATABASE_ROLES=true`. Before applying any migration, the API opens both connections and checks PostgreSQL's `current_user` value. Startup stops before migrations if both URLs resolve to the same database role. This prevents a missing or misconfigured runtime/migration role split from silently applying schema changes with the application account. Local development keeps this check disabled by default so a single local PostgreSQL role remains supported.

Use separate Neon roles for the two connections:

- The **migration/owner role** is used only by `DATABASE_URL_DIRECT` and owns the schema. It needs permission to create and alter schema objects.
- The **application role** is used by `DATABASE_URL` and must not own the schema or have DDL privileges. It needs only data access to the application tables. Its PostgreSQL role defaults also set `statement_timeout` to 25 seconds and `lock_timeout` to 5 seconds; these are applied when PostgreSQL creates backend sessions for that role, rather than by issuing session-level `SET` through the transaction pooler.

Create a login role such as `lifeflow_app` in the Neon SQL Editor, using a newly generated password that you enter only in the SQL Editor:

The current Neon production database owner is `neondb_owner`. Use that role as the migration owner for the `ALTER DEFAULT PRIVILEGES` statements below, and keep it only in `DATABASE_URL_DIRECT`. The application role must remain a separate login role with no elevated role attributes or ownership.

```sql
CREATE ROLE lifeflow_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '<GENERATE_A_UNIQUE_PASSWORD_AND_REPLACE_THIS>';
GRANT CONNECT ON DATABASE <YOUR_DATABASE_NAME> TO lifeflow_app;
GRANT USAGE ON SCHEMA public TO lifeflow_app;

-- Apply database-side limits to every backend session created for the runtime role.
-- Role defaults are applied at login, avoiding session-level SET from the transaction pooler.
ALTER ROLE lifeflow_app SET statement_timeout = '25s';
ALTER ROLE lifeflow_app SET lock_timeout = '5s';
```

**Important: configure default privileges before the first application startup.** The production branch is currently empty, so the application tables do not exist yet. Do not run table-specific `GRANT` statements against an empty schema. While connected as the migration/owner role (the role used by `DATABASE_URL_DIRECT`), run:

```sql
ALTER DEFAULT PRIVILEGES FOR ROLE <MIGRATION_OWNER_ROLE> IN SCHEMA public
GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO lifeflow_app;
ALTER DEFAULT PRIVILEGES FOR ROLE <MIGRATION_OWNER_ROLE> IN SCHEMA public
GRANT USAGE, SELECT ON SEQUENCES TO lifeflow_app;
```

These defaults apply to tables and sequences subsequently created by that exact migration role (`neondb_owner` in the current production branch). The API runs migrations through `DATABASE_URL_DIRECT`, then uses `DATABASE_URL` for normal queries and initial-account creation. The new application tables will therefore receive the required data privileges as the migrations create them.

The default table privileges also initially match SQLx's `_sqlx_migrations` bookkeeping table. The API automatically revokes all privileges on this table from `lifeflow_app` immediately after applying migrations and before opening the application connection pool. This cleanup is conditional: local development environments without the separate `lifeflow_app` role continue to work. Future migrations use `DATABASE_URL_DIRECT`, so the application role never needs access to migration metadata.

If you later connect this application role to a database that already has LifeFlow tables, also grant privileges on those existing tables and sequences:

```sql
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO lifeflow_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO lifeflow_app;
```

Replace the database and migration-role placeholders with the actual names shown by Neon. Do not grant the application role ownership, `CREATE`, or privileges on `_sqlx_migrations`. Keep `DATABASE_URL_DIRECT` on the owner role and `DATABASE_URL` on the restricted application role. This separates routine API access from schema-changing permissions. After configuring the role defaults, verify them through the pooled `DATABASE_URL` connection with `SHOW statement_timeout;` and `SHOW lock_timeout;`; expected values are `25s` and `5s`. If existing pooled backend connections predate the change, recycle the API/pooler connections before verifying.


## 2. Create the Render service

1. Connect the GitHub account that owns `bdszd/lifeflow` to Render.
2. Choose **New → Blueprint** and select the repository.
3. Render reads `render.yaml` and creates one Docker web service named `lifeflow` in Singapore.
4. Keep the Free plan for the initial personal trial.
5. Supply these environment values when Render asks:

| Key | Value |
| --- | --- |
| `DATABASE_URL` | Neon pooled connection string |
| `DATABASE_URL_DIRECT` | Neon direct (non-pooler) connection string |
| `LIFEFLOW_ADMIN_USERNAME` | Your chosen single account username |
| `LIFEFLOW_ADMIN_PASSWORD` | A unique password of at least 12 bytes |
| `CORS_ALLOWED_ORIGIN` | `https://lifeflow.onrender.com` (change only if Render assigns a different service URL) |

Keep `COOKIE_SECURE` unset in production. Secure cookies are enabled by default.

Do not send database URLs or passwords in chat. Enter them only in Render's environment settings.

## 3. First-run verification

1. Wait for the Render service to become healthy.
2. Open its HTTPS URL. The login gate should appear; the application shell remains hidden until the session is verified.
3. Sign in with the one username and password configured on the API.
4. Confirm `<APP URL>/health` returns JSON.
5. Create a temporary project and activity, refresh the page, and confirm they remain.
6. Sign out and confirm the private application content is hidden again.
7. Check Render logs if startup or migration fails.

There is no public registration route. The single account is initialized from the API environment variables on first startup. `LIFEFLOW_ADMIN_USERNAME` and `LIFEFLOW_ADMIN_PASSWORD` must remain configured because the API validates them at every startup. On later restarts, the existing account is left unchanged: changing `LIFEFLOW_ADMIN_PASSWORD` in Render does not change the database password. Change the password through the authenticated password-change flow instead; keep the environment variable set to a non-empty value so the service can start.

## 4. Free-tier behavior and data safety

- Render Free web services spin down after 15 minutes without inbound traffic. The first request after sleep can take about a minute while the API starts again.
- Neon Free compute scales to zero after 5 minutes without database activity. The first query after idle may take longer than a warm query.
- Neon Free has usage quotas, including compute-hours, storage, and network transfer. Check the current Neon dashboard rather than assuming the free allowance is unlimited.
- Render's filesystem is not durable storage. LifeFlow data belongs in PostgreSQL, not in files inside the API container.
- Before entering important long-term records, configure and test database backups. A provider snapshot or export should be stored separately from the live database.

For a personal trial, these free tiers are a reasonable starting point. They are not an always-on production guarantee.

## 5. Backup and recovery

Neon's Free plan currently provides a point-in-time restore history window of up to 6 hours and allows one manual snapshot. It does not provide automated snapshot schedules on the Free plan. Check the current plan limits in the Neon Console before relying on a retention period.

Before the first production migration, and before any later schema change that could affect existing data:

1. Open the root `production` branch in Neon Console → **Backup & restore**.
2. Create a manual snapshot and give it a clear name such as `before-first-deploy` or `before-migration-0009`.
3. Confirm the snapshot appears in the snapshot list before proceeding.
4. After the change, verify the application can read and write records.

A snapshot is a recovery point, not an independent export. For records that become important, periodically export the database with PostgreSQL `pg_dump` and store the encrypted export somewhere separate from the Neon project. Do not store the only backup in the Render container or in the same database.

If data is accidentally changed or deleted:

1. Stop further writes if practical.
2. In Neon **Backup & restore**, preview the target restore time or snapshot before applying it.
3. Restore to a separate branch first when possible; inspect the recovered tables and records.
4. Only switch production over after confirming the recovered data. Keep the automatically preserved old branch until the restored application has been checked.
5. Verify Render's database connection and perform a small read/write test.

Restoring a branch can change its branch ID and may require updating connection settings. Never run a restore or delete a backup branch merely as a test on the production branch.

## 6. Session security

The browser does not read or store the session token. The API sets a 30-day `lifeflow_session` cookie with `HttpOnly`, `SameSite=Lax`, and `Secure` enabled by default. Since the UI and API share one origin, browser requests are first-party and do not depend on third-party cookie support.

State-changing requests require the exact configured `Origin`; CORS is restricted to that same origin and allows credentials. Do not disable these checks for deployment. Do not reuse the LifeFlow password on other services.
