# HTTP request protection

The HTTP protection entry point is `apps/api/src/security.rs`. It is installed once around the application router in `main.rs`.

## Current application limits

- Request body: 1 MiB maximum.
- Concurrent in-flight requests: 64 per process; excess requests receive HTTP 503 rather than waiting in an unbounded queue.
- Request execution timeout: 30 seconds.
- Login password verification: at most 2 concurrent Argon2 verifications per process. Excess login requests receive HTTP 429.
- Login failures: 10 per client IP in a rolling 15-minute window; successful login clears that IP's bucket. The in-memory map is bounded to 4,096 IPs and is per process.

The health endpoint is intentionally public for the hosting platform's health checks. It is exempt from the application concurrency limit so health probes remain available during application load; it does not perform a database query.

## Client IP and login rate limiting

Render states that all inbound traffic to public web services passes through Cloudflare. Its deployment guidance identifies `CF-Connecting-IP` as the client address header: Cloudflare overwrites caller-supplied values and sends the header to the Render origin. The application therefore uses only this single-value header for IP-based login limiting. It deliberately ignores `X-Forwarded-For`, whose leftmost value may be supplied by the caller and spoofed.

Login failures are limited to 10 attempts per client IP in a rolling 15-minute window. A successful login clears that IP's failure bucket. Unknown or malformed `CF-Connecting-IP` values share a fallback bucket rather than bypassing the limit. The in-memory limiter is bounded to 4,096 active IP buckets and is per process; it resets on restart and is not shared across multiple instances. The current Render Blueprint runs one service instance, so this is an appropriate first-stage control, not a distributed rate limiter.

The limiter counts failed credentials only and does not lock by username. This avoids allowing someone who knows the account name to deny the owner access. The existing two-per-process Argon2 semaphore remains as a separate CPU-concurrency control.

LifeFlow does not require a separately configured Cloudflare account, DNS zone, Tunnel, proxy, or paid Cloudflare service; this trust decision relies on Render's managed public-web-service ingress.

## Limits of this protection

The concurrency semaphores and IP failure buckets are per process and reset on restart. The login limiter is not distributed; if the service is later scaled to multiple instances, move rate-limit state to a shared store before scaling. The limiter also does not stop a distributed attacker who can spread attempts across many client IPs. Render's edge DDoS protection does not replace application-level controls for credential stuffing and API abuse. Migration `0008_remove_unused_login_attempts.sql` removes the obsolete username-lockout table while preserving migration history.
