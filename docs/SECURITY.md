# HTTP request protection

The HTTP protection entry point is `apps/api/src/security.rs`. It is installed once around the application router in `main.rs`.

## Current application limits

- Request body: 1 MiB maximum.
- Concurrent in-flight requests: 64 per process; excess requests receive HTTP 503 rather than waiting in an unbounded queue.
- Request execution timeout: 30 seconds.
- Login attempts: the repository enforces 5 attempts per existing username per 15 minutes. Unknown usernames do not create rows in `auth_login_attempts`.

The health endpoint is intentionally public for the hosting platform's health checks. It is exempt from the application concurrency limit so health probes remain available during application load; it does not perform a database query.

## Client IP and rate limiting

The application currently does not implement per-IP rate limiting.

Render places public web services behind managed proxy infrastructure. Its documentation recommends reading `X-Forwarded-For` to obtain client IP information, but this header can contain caller-supplied values before proxy-added entries. Trusting its leftmost value would allow clients to spoof their rate-limit identity. Parsing the chain safely requires a verified and stable trusted-proxy boundary.

Render also forwards `CF-Connecting-IP` on its managed ingress, and Cloudflare documents this as a single-value visitor IP header. However, Cloudflare explicitly cautions that visitor-IP headers must not be used for security decisions unless the connection to the origin is authenticated. We have not independently verified the full origin-authentication guarantee for this deployment path. Therefore the application deliberately does not use either header for security-sensitive IP rate limiting.

LifeFlow does not require a separately configured Cloudflare account, DNS zone, Tunnel, proxy, or paid Cloudflare service. Render provides the public service address, TLS, and its own managed edge protection.

## Limits of this protection

The concurrency semaphore is per process and resets on restart. It is a basic resource bound, not a distributed rate limiter. The per-username login limit helps slow repeated password guesses against a known account, but it is not an IP-based login limit and does not fully prevent credential-stuffing attempts distributed across usernames or addresses.

Render provides automatic edge DDoS protection, but application-level abuse such as credential stuffing and expensive API requests still requires application-level defenses. If stronger rate limiting becomes necessary, add it only after choosing a trustworthy client identity source or a provider-level/shared rate-limit mechanism.
