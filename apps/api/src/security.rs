use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    http::{HeaderMap, HeaderValue, Request, StatusCode},
    middleware::Next,
    response::Response,
};
use tokio::sync::Semaphore;

const MAX_CONCURRENT_REQUESTS: usize = 64;
const MAX_CONCURRENT_LOGIN_VERIFICATIONS: usize = 2;
const MAX_REQUEST_BODY_BYTES: u64 = 1_048_576;
const LOGIN_ATTEMPT_WINDOW: Duration = Duration::from_secs(15 * 60);
const MAX_LOGIN_ATTEMPTS_PER_IP: usize = 10;
const MAX_TRACKED_LOGIN_IPS: usize = 4096;

static CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();
static LOGIN_CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();
static LOGIN_ATTEMPTS: OnceLock<LoginRateLimiter> = OnceLock::new();

#[derive(Default)]
struct LoginIpState {
    failures: VecDeque<Instant>,
    in_flight: usize,
}

#[derive(Default)]
struct LoginRateLimiter {
    failures: Mutex<HashMap<IpAddr, LoginIpState>>,
}

/// Reserves one failed-login slot while credentials are being checked.
/// Dropping it releases the reservation; recording a failure consumes it.
pub struct LoginAttemptPermit {
    ip: IpAddr,
    completed: bool,
}

impl LoginRateLimiter {
    fn prune_expired(failures: &mut HashMap<IpAddr, LoginIpState>, now: Instant) {
        failures.retain(|_, state| {
            while state.failures.front().is_some_and(|attempt| {
                now.saturating_duration_since(*attempt) >= LOGIN_ATTEMPT_WINDOW
            }) {
                state.failures.pop_front();
            }
            !state.failures.is_empty() || state.in_flight > 0
        });
    }

    fn reserve_at(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::prune_expired(&mut failures, now);
        if !failures.contains_key(&ip) && failures.len() >= MAX_TRACKED_LOGIN_IPS {
            // Capacity pressure is temporary service contention, not an IP quota.
            return Err(0);
        }
        let state = failures.entry(ip).or_default();
        if state.failures.len() + state.in_flight >= MAX_LOGIN_ATTEMPTS_PER_IP {
            let retry_after = state.failures.front()
                .map(|oldest| LOGIN_ATTEMPT_WINDOW.saturating_sub(now.saturating_duration_since(*oldest)))
                .unwrap_or(Duration::from_secs(1))
                .as_secs_f64().ceil() as u64;
            return Err(retry_after);
        }
        state.in_flight += 1;
        Ok(())
    }

    fn finish_at(&self, ip: IpAddr, failure: bool, now: Instant) {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(state) = failures.get_mut(&ip) {
            state.in_flight = state.in_flight.saturating_sub(1);
            if failure {
                state.failures.push_back(now);
            }
        }
        Self::prune_expired(&mut failures, now);
    }

}

impl LoginAttemptPermit {
    pub fn record_failure(mut self) {
        login_rate_limiter().finish_at(self.ip, true, Instant::now());
        self.completed = true;
    }
}

impl Drop for LoginAttemptPermit {
    fn drop(&mut self) {
        if !self.completed {
            login_rate_limiter().finish_at(self.ip, false, Instant::now());
        }
    }
}

fn login_rate_limiter() -> &'static LoginRateLimiter {
    LOGIN_ATTEMPTS.get_or_init(LoginRateLimiter::default)
}

/// Render routes public traffic through Cloudflare, which overwrites CF-Connecting-IP.
/// Ignore X-Forwarded-For because callers can supply values that remain in its chain.
/// A missing or malformed trusted header shares a fallback bucket instead of bypassing limits.
pub fn login_client_ip(headers: &HeaderMap) -> IpAddr {
    headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

pub fn reserve_login_attempt(ip: IpAddr) -> Result<LoginAttemptPermit, u64> {
    login_rate_limiter().reserve_at(ip, Instant::now())?;
    Ok(LoginAttemptPermit { ip, completed: false })
}

/// Bound concurrent password-hash verifications separately from ordinary API work.
/// This protects CPU capacity; it is not a per-user or per-IP request rate limit.
pub fn try_login_verification_permit() -> Result<tokio::sync::OwnedSemaphorePermit, ()> {
    LOGIN_CONCURRENCY
        .get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_LOGIN_VERIFICATIONS)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| ())
}

/// Add browser-facing security headers to every response.
///
/// The current static frontend still has inline bootstrap JavaScript and styles.
/// Inline scripts and style elements are externalized. Inline style attributes
/// remain allowed only for runtime positioning and sizing; see docs/SECURITY.md.
fn apply_security_headers(headers: &mut HeaderMap, enable_hsts: bool) {
    headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), geolocation=(), microphone=()"),
    );
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; script-src 'self'; style-src 'self'; style-src-elem 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'",
        ),
    );

    if enable_hsts {
        // Do not include subdomains: other onrender.com tenants are unrelated.
        headers.insert(
            "strict-transport-security",
            HeaderValue::from_static("max-age=31536000"),
        );
    }
}

pub async fn security_headers(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let enable_hsts = std::env::var("ENABLE_HSTS")
        .is_ok_and(|value| value.eq_ignore_ascii_case("true"));
    apply_security_headers(response.headers_mut(), enable_hsts);
    response
}

pub async fn guard(request: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    if request
        .headers()
        .get(axum::http::header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length > MAX_REQUEST_BODY_BYTES)
    {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }

    if request.uri().path() == "/health" {
        return Ok(next.run(request).await);
    }

    let semaphore = CONCURRENCY
        .get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_REQUESTS)))
        .clone();
    let _permit = semaphore
        .try_acquire_owned()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::{apply_security_headers, login_client_ip, LoginRateLimiter, MAX_LOGIN_ATTEMPTS_PER_IP};
    use axum::http::HeaderMap;
    use std::{net::{IpAddr, Ipv4Addr}, time::{Duration, Instant}};

    #[test]
    fn render_client_ip_uses_cloudflare_header_and_ignores_forwarded_chain() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "203.0.113.99".parse().unwrap());
        headers.insert("cf-connecting-ip", "198.51.100.24".parse().unwrap());
        assert_eq!(login_client_ip(&headers), "198.51.100.24".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn missing_or_malformed_client_ip_uses_shared_fallback_bucket() {
        let headers = HeaderMap::new();
        assert_eq!(login_client_ip(&headers), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        let mut malformed = HeaderMap::new();
        malformed.insert("cf-connecting-ip", "not-an-ip".parse().unwrap());
        assert_eq!(login_client_ip(&malformed), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }

    #[test]
    fn login_attempts_are_limited_per_ip_and_expire_after_window() {
        let limiter = LoginRateLimiter::default();
        let ip = "198.51.100.24".parse::<IpAddr>().unwrap();
        let other_ip = "198.51.100.25".parse::<IpAddr>().unwrap();
        let now = Instant::now();
        // Reservations count immediately, so concurrent verifications cannot
        // collectively exceed the per-IP failure quota.
        for _ in 0..MAX_LOGIN_ATTEMPTS_PER_IP {
            limiter.reserve_at(ip, now).unwrap();
        }
        assert_eq!(limiter.reserve_at(ip, now), Err(1));
        for _ in 0..MAX_LOGIN_ATTEMPTS_PER_IP {
            limiter.finish_at(ip, true, now);
        }
        assert_eq!(limiter.reserve_at(ip, now), Err(900));
        assert!(limiter.reserve_at(other_ip, now).is_ok());
        assert!(limiter.reserve_at(ip, now + Duration::from_secs(15 * 60 + 1)).is_ok());
    }

    #[test]
    fn baseline_security_headers_are_present() {
        let mut headers = HeaderMap::new();
        apply_security_headers(&mut headers, false);

        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(headers["x-frame-options"], "DENY");
        assert_eq!(headers["referrer-policy"], "strict-origin-when-cross-origin");
        assert_eq!(headers["permissions-policy"], "camera=(), geolocation=(), microphone=()");
        let csp = headers["content-security-policy"].to_str().unwrap();
        assert!(csp.contains("frame-ancestors 'none'"));
        assert!(csp.contains("script-src 'self'"));
        assert!(!csp.contains("script-src 'self' 'unsafe-inline'"));
        assert!(csp.contains("style-src 'self'"));
        assert!(csp.contains("style-src-elem 'self'"));
        assert!(csp.contains("style-src-attr 'unsafe-inline'"));
        assert!(!csp.contains("style-src 'self' 'unsafe-inline'"));
        assert!(!headers.contains_key("strict-transport-security"));
    }

    #[test]
    fn hsts_is_opt_in_and_does_not_cover_provider_sibling_domains() {
        let mut headers = HeaderMap::new();
        apply_security_headers(&mut headers, true);

        assert_eq!(headers["strict-transport-security"], "max-age=31536000");
        assert!(!headers["strict-transport-security"].to_str().unwrap().contains("includeSubDomains"));
    }
}
