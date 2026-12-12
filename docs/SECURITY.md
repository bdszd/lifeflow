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

The IP limiter reads `CF-Connecting-IP`. Render documents that inbound traffic to public web services passes through Cloudflare and Render's load balancers; Cloudflare documents that it sets this single-value header to the visitor IP when traffic reaches an origin through its edge. The limiter fails closed with HTTP 503 if the header is missing or invalid. Do not move the service behind an additional proxy, enable a Worker path that rewrites visitor-IP headers, or change providers without revisiting this trust boundary. The Render service must remain reachable through Render's managed edge; do not expose the application process through a separate direct route. `CF-Ray` can be used to correlate requests with Cloudflare when investigating incidents.

## Limits of this protection

The in-memory counters and semaphore are per process. They reset on restart and are not shared across multiple instances. They provide basic abuse resistance for the current single-instance personal deployment; they are not a substitute for edge DDoS protection, a distributed rate limiter, or provider-level controls. A large volumetric attack can saturate the network before requests reach this middleware.

If the service is scaled to multiple instances, move rate-limit state to a shared service or enforce the limits at a trusted edge. Revisit thresholds using observed legitimate traffic before tightening them.
