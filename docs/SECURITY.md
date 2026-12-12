# HTTP request protection

The HTTP protection entry point is `apps/api/src/security.rs`. It is installed once around the application router in `main.rs`; feature modules do not implement their own rate-limit code.

## Current application limits

- General requests: 240 per client IP per rolling 60-second window.
- Login requests: 10 per client IP per rolling 60-second window, independently of the general budget.
- Request body: 1 MiB maximum.
- Concurrent in-flight requests: 64 per process; excess requests receive HTTP 503 rather than waiting in an unbounded queue.
- Request execution timeout: 30 seconds.
- The login repository also retains its per-existing-username limit of 5 attempts per 15 minutes. Unknown usernames do not create rows in `auth_login_attempts`.

The health endpoint is intentionally public for the hosting platform's health checks. It is exempt from application rate and concurrency limits so health probes remain available during application load; it does not perform a database query.

## Client IP and Render deployment

LifeFlow does not require a separately configured Cloudflare account, DNS zone, Tunnel, proxy, or paid Cloudflare service.

Render's public web-service ingress is managed by Render and automatically passes inbound traffic through Cloudflare for edge DDoS protection. This is an implementation detail of Render's platform, not an additional service configured or operated by this project. Render documents that its ingress uses this edge and forwards requests to the application; Cloudflare's `CF-Connecting-IP` header is a single-value visitor IP header. The application reads that header for per-IP rate limiting and does not trust a caller-provided `X-Forwarded-For` chain.

The application fails closed with HTTP 503 on non-health requests if the visitor IP header is missing or invalid. If the service is moved to another hosting provider, placed behind a different proxy, or given a direct public ingress that bypasses Render's managed edge, revisit this trust boundary before deployment.

Render provides the public `onrender.com` address and managed TLS for the web service. No separate Cloudflare configuration is part of the deployment steps.

## Limits of this protection

The in-memory counters and semaphore are per process. They reset on restart and are not shared across multiple instances. They provide basic abuse resistance for the current single-instance personal deployment; they are not a substitute for a distributed rate limiter or provider-level controls. Render provides automatic edge DDoS protection, but targeted application-level abuse such as credential stuffing and expensive API requests still requires application-level defenses.

If the service is scaled to multiple instances, move rate-limit state to a shared service or enforce the limits at a trusted edge. Revisit thresholds using observed legitimate traffic before tightening them.
