# LifeFlow deployment (Singapore)

This guide deploys the private, single-account LifeFlow instance with:

- **Render Singapore** — Rust API web service; Render serves the static frontend through its CDN.
- **Neon Singapore** — PostgreSQL database.
- **GitHub** — source repository and automatic deploy trigger.

No custom domain is required for the first deployment. Render assigns HTTPS `onrender.com` addresses to both services.

## 1. Create the Neon database

1. Create a Neon account and a new project named `lifeflow`.
2. Select the **AWS Singapore** region (`ap-southeast-1`) when creating the project. A project's region cannot be changed later; create it in Singapore from the start.
3. Keep the default PostgreSQL database and role, unless you have a reason to change them.
4. Open the connection details and copy **both** connection strings:
   - **Pooled** URL: hostname contains `-pooler`; use this as `DATABASE_URL` for normal API queries.
   - **Direct** URL: hostname does not contain `-pooler`; use this as `DATABASE_URL_DIRECT` for schema migrations.
   - Both should begin with `postgresql://` and include `sslmode=require`.
5. Treat both URLs as passwords. Store them only in Render's environment settings, never in GitHub or in a committed file.

The distinction matters: SQLx migrations use PostgreSQL advisory locks. The API runs migrations using the direct connection, then opens its normal connection pool using the pooled URL.

The API runs all SQL migrations automatically during startup using `DATABASE_URL_DIRECT`. Normal application queries use `DATABASE_URL`. Do not manually create the LifeFlow tables.

## 2. Create the Render services

1. Connect the GitHub account that owns `bdszd/lifeflow` to Render.
2. In Render, choose **New → Blueprint** and select the `bdszd/lifeflow` repository.
3. Render reads the root `render.yaml` and proposes two services:
   - `lifeflow-api` — Docker web service in Singapore.
   - `lifeflow-web` — static site served by Render's global CDN (static sites do not run in a selected server region).
4. Review the service settings and create the services. Keep the API on the Free plan for initial testing.
5. When prompted, supply the API environment values below.

### API environment values

| Key | Value |
| --- | --- |
| `DATABASE_URL` | The Neon pooled connection string copied in step 1 |
| `DATABASE_URL_DIRECT` | The Neon direct (non-pooler) connection string copied in step 1 |
| `LIFEFLOW_ADMIN_USERNAME` | The one username you want to use |
| `LIFEFLOW_ADMIN_PASSWORD` | A unique password of at least 12 bytes |
| `CORS_ALLOWED_ORIGIN` | The exact public origin of `lifeflow-web`, for example `https://lifeflow-web.onrender.com` |

The CORS value must contain only scheme and hostname: no trailing slash and no path. If Render assigns a different static-site hostname, update the API environment value to match it exactly and redeploy the API. This same exact origin is also used for CSRF protection on state-changing requests. The Render frontend and API use different subdomains of `onrender.com`; they are cross-origin but same-site, so the `SameSite=Lax` session cookie can accompany credentialed API fetches.

Do not put the database URL or password in chat, source files, or GitHub Actions.

## 3. Point the frontend at the deployed API

1. Wait until Render has deployed `lifeflow-api`.
2. Copy its public HTTPS URL from the Render dashboard, for example `https://lifeflow-api.onrender.com`.
3. Replace the empty value in `apps/web/config.js` with that exact API URL:
   ```js
   window.LIFEFLOW_API_BASE = "https://lifeflow-api.onrender.com";
   ```
4. Commit and push this one configuration change. Render will redeploy the static site automatically.

The API URL is public configuration, not a secret. Never put credentials or tokens in `config.js`.

## 4. First-run verification

1. Open the static site's HTTPS URL.
2. The application shell should remain hidden while the session is checked.
3. Sign in with the one username and password configured on the API.
4. Confirm the API health endpoint returns JSON at `<API URL>/health`.
5. Create a temporary project and activity, refresh the page, and confirm they remain.
6. Sign out and confirm the private application content is hidden again.
7. Check Render logs if startup or migration fails. The API must connect to Neon successfully before it can become healthy.

There is no public registration route. The single account is initialized from the API environment variables on first startup.

## 5. Free-tier behavior and data safety

- Render Free web services spin down after 15 minutes without inbound traffic. The first request after sleep can take about a minute while the API starts again.
- Neon Free compute scales to zero after 5 minutes without database activity. The first query after idle may take longer than a warm query.
- Neon Free has usage quotas, including compute-hours, storage, and network transfer. Check the current Neon dashboard rather than assuming the free allowance is unlimited.
- Render's filesystem is not durable storage. LifeFlow data belongs in PostgreSQL, not in files inside the API container.
- Before entering important long-term records, configure and test database backups. A provider snapshot or export should be stored separately from the live database.

For a personal trial, these free tiers are a reasonable starting point. They are not an always-on production guarantee.

## 6. Important current security note

All project, activity, mark, and authenticated account endpoints are protected by the API middleware. The health endpoint and login endpoint are intentionally public.

The browser client does not read or store the session token. The API sets a 30-day `lifeflow_session` cookie with `HttpOnly`, `SameSite=Lax`, and `Secure` enabled by default. Browser API requests use `credentials: include`; CORS allows credentials only for the exact `CORS_ALLOWED_ORIGIN`, and state-changing requests require that exact `Origin`. Keep `COOKIE_SECURE` unset in production (the default is secure); only set it to `false` for local plain-HTTP testing if your browser does not accept the Secure cookie on the local address. Do not reuse this password on other services.
