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
const GENERAL_REQUESTS_PER_MINUTE: u32 = 120;
const LOGIN_REQUESTS_PER_MINUTE: u32 = 10;
const HEALTH_REQUESTS_PER_MINUTE: u32 = 60;
const MAX_TRACKED_CLIENTS: usize = 20_000;
const MAX_CONCURRENT_REQUESTS: usize = 64;
const MAX_REQUEST_BODY_BYTES: u64 = 1_048_576;

#[derive(Clone, Copy)]
struct Bucket {
    window_started: Instant,
    requests: u32,
}

static RATE_LIMITS: OnceLock<Mutex<HashMap<IpAddr, Bucket>>> = OnceLock::new();
static CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();

fn client_ip(request: &Request<Body>) -> IpAddr {
    // The service is deployed behind Render's proxy. Only use forwarding
    // headers in that deployment; do not expose the container directly.
    request
        .headers()
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|value| value.trim().parse().ok())
        .or_else(|| {
            request
                .headers()
                .get("x-real-ip")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

fn rate_limit_exceeded(ip: IpAddr, limit: u32, now: Instant) -> bool {
    let buckets = RATE_LIMITS.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut buckets) = buckets.lock() else {
        return true;
    };

    if let Some(bucket) = buckets.get_mut(&ip) {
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

    buckets.insert(ip, Bucket { window_started: now, requests: 1 });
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
    let limit = match path {
        "/health" => HEALTH_REQUESTS_PER_MINUTE,
        "/api/auth/login" => LOGIN_REQUESTS_PER_MINUTE,
        _ => GENERAL_REQUESTS_PER_MINUTE,
    };
    if rate_limit_exceeded(client_ip(&request), limit, Instant::now()) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    let semaphore = CONCURRENCY
        .get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_REQUESTS)))
        .clone();
    let _permit = semaphore.try_acquire_owned()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::{rate_limit_exceeded, RATE_LIMITS, WINDOW};
    use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::{Duration, Instant}};

    #[test]
    fn rate_limit_blocks_after_the_configured_number_of_requests_and_resets() {
        let ip: IpAddr = "192.0.2.10".parse().unwrap();
        let now = Instant::now();
        let buckets = RATE_LIMITS.get_or_init(|| Mutex::new(HashMap::new()));
        buckets.lock().unwrap().remove(&ip);

        for _ in 0..3 {
            assert!(!rate_limit_exceeded(ip, 3, now));
        }
        assert!(rate_limit_exceeded(ip, 3, now));
        assert!(!rate_limit_exceeded(ip, 3, now + WINDOW + Duration::from_secs(1)));
    }
}
