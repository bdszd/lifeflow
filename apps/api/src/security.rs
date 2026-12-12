use std::sync::{Arc, OnceLock};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use tokio::sync::Semaphore;

const MAX_CONCURRENT_REQUESTS: usize = 64;
const MAX_REQUEST_BODY_BYTES: u64 = 1_048_576;

static CONCURRENCY: OnceLock<Arc<Semaphore>> = OnceLock::new();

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
