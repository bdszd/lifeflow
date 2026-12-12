use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use tokio::sync::Semaphore;

const WINDOW: Duration = Duration::from_secs(60);
const GENERAL_REQUESTS_PER_MINUTE: u32 = 240;
const LOGIN_REQUESTS_PER_MINUTE: u32 = 10;
const MAX_TRACKED_CLIENTS: usize = 20_000;
const MAX_CONCURRENT_REQUESTS: usize = 64;
const MAX_REQUEST_BODY_BYTES: u64 = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum RateLimitKind { General, Login }

#[derive(Clone, Copy)]
struct Bucket {
    window_started: Instant,
    requests: u32,
}

static RATE_LIMITS: OnceLock<Mutex<HashMap<(IpAddr, RateLimitKind), Bucket>>> = OnceLock::new();
static CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();

fn client_ip(request: &Request<Body>) -> IpAddr {
    // Render's public edge is behind Cloudflare. Prefer Cloudflare's
    // single-value visitor header; use Render's documented X-Forwarded-For
    // client entry as a local/development fallback.
    request
        .headers()
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
        .or_else(|| {
            request
                .headers()
                .get("x-forwarded-for")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.split(',').next())
                .and_then(|value| value.trim().parse().ok())
        })
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

fn rate_limit_exceeded(ip: IpAddr, kind: RateLimitKind, limit: u32, now: Instant) -> bool {
    let buckets = RATE_LIMITS.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut buckets) = buckets.lock() else {
        return true;
    };

    let key = (ip, kind);
    if let Some(bucket) = buckets.get_mut(&key) {
        if now.duration_since(bucket.window_started) >= WINDOW {
            bucket.window_started = now;
            bucket.requests = 1;
            return false;
        }
        bucket.requests = bucket.requests.saturating_add(1);
        return bucket.requests > limit;
    }

    if buckets.len() >= MAX_TRACKED_CLIENTS {
        buckets.retain(|_, bucket| now.duration_since(bucket.window_started) < WINDOW);
    }
    if buckets.len() >= MAX_TRACKED_CLIENTS {
        return true;
    }

    buckets.insert(key, Bucket { window_started: now, requests: 1 });
    false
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

    let path = request.uri().path();
    if path != "/health" {
        let (kind, limit) = if path == "/api/auth/login" {
            (RateLimitKind::Login, LOGIN_REQUESTS_PER_MINUTE)
        } else {
            (RateLimitKind::General, GENERAL_REQUESTS_PER_MINUTE)
        };
        if rate_limit_exceeded(client_ip(&request), kind, limit, Instant::now()) {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
    }

    if path == "/health" {\n        return Ok(next.run(request).await);\n    }\n\n    let semaphore = CONCURRENCY
        .get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_REQUESTS)))
        .clone();
    let _permit = semaphore.try_acquire_owned()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::{rate_limit_exceeded, RateLimitKind, RATE_LIMITS, WINDOW};
    use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::{Duration, Instant}};

    #[test]
    fn rate_limit_blocks_after_the_configured_number_of_requests_and_resets() {
        let ip: IpAddr = "192.0.2.10".parse().unwrap();
        let now = Instant::now();
        let buckets = RATE_LIMITS.get_or_init(|| Mutex::new(HashMap::new()));
        buckets.lock().unwrap().remove(&(ip, RateLimitKind::General));

        for _ in 0..3 {
            assert!(!rate_limit_exceeded(ip, RateLimitKind::General, 3, now));
        }
        assert!(rate_limit_exceeded(ip, RateLimitKind::General, 3, now));
        assert!(!rate_limit_exceeded(ip, RateLimitKind::General, 3, now + WINDOW + Duration::from_secs(1)));
    }    
    #[test]
    fn login_and_general_budgets_are_independent() {
        let ip: IpAddr = "192.0.2.11".parse().unwrap();
        let now = Instant::now();
        let buckets = RATE_LIMITS.get_or_init(|| Mutex::new(HashMap::new()));
        let mut buckets = buckets.lock().unwrap();
        buckets.remove(&(ip, RateLimitKind::General));
        buckets.remove(&(ip, RateLimitKind::Login));
        drop(buckets);

        for _ in 0..3 {
            assert!(!rate_limit_exceeded(ip, RateLimitKind::General, 3, now));
        }
        assert!(!rate_limit_exceeded(ip, RateLimitKind::Login, 1, now));
        assert!(rate_limit_exceeded(ip, RateLimitKind::General, 3, now));
    }
    
    #[test]
    fn client_ip_uses_cloudflare_single_value_header() {
        use super::client_ip;
        use axum::{body::Body, http::{Request, HeaderValue}};
        let request = Request::builder()
            .header("cf-connecting-ip", HeaderValue::from_static("203.0.113.7"))
            .header("x-forwarded-for", "198.51.100.9, 203.0.113.8")
            .body(Body::empty())
            .unwrap();
        assert_eq!(client_ip(&request), "203.0.113.7".parse::<IpAddr>().unwrap());
    }
    
    #[test]
    fn client_ip_falls_back_to_render_forwarded_for() {
        use super::client_ip;
        use axum::{body::Body, http::Request};
        let request = Request::builder()
            .header("x-forwarded-for", "203.0.113.9, 198.51.100.1")
            .body(Body::empty())
            .unwrap();
        assert_eq!(client_ip(&request), "203.0.113.9".parse::<IpAddr>().unwrap());
    }

}
