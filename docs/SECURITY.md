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

## Client IP and deployment assumptions

The IP limiter reads `CF-Connecting-IP`, which Cloudflare sets to the visitor address when proxying requests to an origin. This is appropriate for the current Render-hosted deployment, which is served through Cloudflare. Do not expose the application container directly or put another untrusted proxy in front of Render without revisiting this trust boundary. If the deployment provider or proxy chain changes, verify the header behavior before relying on it for security decisions.

## Limits of this protection

The in-memory counters and semaphore are per process. They reset on restart and are not shared across multiple instances. They provide basic abuse resistance for the current single-instance personal deployment; they are not a substitute for edge DDoS protection, a distributed rate limiter, or provider-level controls. A large volumetric attack can saturate the network before requests reach this middleware.

If the service is scaled to multiple instances, move rate-limit state to a shared service or enforce the limits at a trusted edge. Revisit thresholds using observed legitimate traffic before tightening them.
