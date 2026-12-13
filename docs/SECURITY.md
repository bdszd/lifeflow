# HTTP request protection

The HTTP protection entry point is `apps/api/src/security.rs`. It is installed once around the application router in `main.rs`.

## Current application limits

- Request body: 1 MiB maximum.
- Concurrent in-flight requests: 64 per process; excess requests receive HTTP 503 rather than waiting in an unbounded queue.
- Request execution timeout: 30 seconds.
- Login password verification: at most 2 concurrent Argon2 verifications per process. Excess login requests receive HTTP 429 with code `service_busy`.
- Failed login attempts: 10 per client IP in a rolling 15-minute window. The in-memory map is bounded to 4,096 IPs and is per process. In-flight password verifications reserve quota slots atomically, preventing concurrent requests from exceeding the per-IP limit. Successful logins release their reservation without consuming a failure slot. Exceeding the IP quota returns HTTP 429 with code `login_rate_limited` and a `Retry-After` header containing the remaining seconds.

The health endpoint is intentionally public for the hosting platform's health checks. It is exempt from the application concurrency limit so health probes remain available during application load; it does not perform a database query.

## Client IP and login rate limiting

Render states that all inbound traffic to public web services passes through Cloudflare, and its DDoS guidance recommends reading `X-Forwarded-For` for the client address. This application currently reads the single-value `CF-Connecting-IP` header and ignores `X-Forwarded-For`. Cloudflare documents that `CF-Connecting-IP` is set at its edge, but also explicitly warns that visitor-IP headers must not be trusted for security decisions unless the Cloudflare-to-origin connection is authenticated. The application cannot independently authenticate that provider-managed connection; therefore this limiter relies on Render's managed ingress behavior and must be verified against the deployed service before being treated as a strong anti-abuse boundary. It is defense-in-depth, not proof of client identity.

Failed login attempts are limited to 10 per client IP in a rolling 15-minute window. Each login reserves a slot before password verification; failed credentials consume that slot, while successful logins and interrupted requests release it. This makes the limit safe against concurrent verification races without penalizing successful logins. Unknown or malformed `CF-Connecting-IP` values share a fallback bucket rather than bypassing the limit. The in-memory limiter is bounded to 4,096 active IP buckets and is per process; it resets on restart and is not shared across multiple instances. The current Render Blueprint runs one service instance, so this is an appropriate first-stage control, not a distributed rate limiter.

The limiter is keyed by client IP, not username, so knowing the account name alone cannot be used to lock the owner out. The existing two-per-process Argon2 semaphore remains as a separate CPU-concurrency control. Expired sessions and sessions revoked for more than 30 days are cleaned at startup, opportunistically after successful logins, and by a background job every six hours. The background job is stopped during graceful server shutdown before the database pool is closed.

LifeFlow does not require a separately configured Cloudflare account, DNS zone, Tunnel, proxy, or paid Cloudflare service; this trust decision relies on Render's managed public-web-service ingress.

## Limits of this protection

The concurrency semaphores and IP failure buckets are per process and reset on restart. The login limiter is not distributed; if the service is later scaled to multiple instances, move rate-limit state to a shared store before scaling. The limiter also does not stop a distributed attacker who can spread attempts across many client IPs. Render's edge DDoS protection does not replace application-level controls for credential stuffing and API abuse. Migration `0008_remove_unused_login_attempts.sql` removes the obsolete username-lockout table while preserving migration history.

## Content Security Policy

The API applies a same-origin Content Security Policy. Scripts and stylesheet elements must load from the application origin; inline scripts and inline style elements are not allowed. The policy currently permits inline style attributes (style-src-attr 'unsafe-inline') because the timeline, floating menus, and tooltips calculate element positions and dimensions at runtime. This is narrower than allowing arbitrary inline style elements, but it is not a nonce-based strict style policy. Replace those dynamic style attributes with a constrained styling mechanism before removing this allowance.
