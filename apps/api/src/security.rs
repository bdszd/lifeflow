use std::sync::{Arc, OnceLock};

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

static CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();
static LOGIN_CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();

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
/// Once those are externalized, this policy can be tightened by removing
/// unsafe-inline from script-src and style-src.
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
            "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'",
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
    use super::apply_security_headers;
    use axum::http::HeaderMap;

    #[test]
    fn baseline_security_headers_are_present() {
        let mut headers = HeaderMap::new();
        apply_security_headers(&mut headers, false);

        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(headers["x-frame-options"], "DENY");
        assert_eq!(headers["referrer-policy"], "strict-origin-when-cross-origin");
        assert_eq!(headers["permissions-policy"], "camera=(), geolocation=(), microphone=()");
        assert!(headers["content-security-policy"].to_str().unwrap().contains("frame-ancestors 'none'"));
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
