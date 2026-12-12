use axum::{
    extract::State,
    http::{Method, Request, StatusCode},
    middleware::Next,
    response::Response,
};
use sha2::{Digest, Sha256};

use crate::{modules::auth::{handlers::session_token, repository::AuthRepository}, state::AppState};

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub async fn require_auth(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = session_token(request.headers()).ok_or(StatusCode::UNAUTHORIZED)?;

    let valid = AuthRepository::new(state.database)
        .is_session_valid(&hash_token(token))
        .await
        .map_err(|error| {
            tracing::error!(?error, "session validation failed");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(next.run(request).await)
}

/// Cookie-authenticated writes must originate from the one configured frontend origin.
/// This also protects the public login endpoint against cross-site login CSRF.
fn origin_is_allowed(method: &Method, headers: &axum::http::HeaderMap, expected: &str) -> bool {
    if *method == Method::GET || *method == Method::HEAD || *method == Method::OPTIONS {
        return true;
    }

    headers
        .get(axum::http::header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|origin| origin == expected)
}

pub async fn require_same_origin(
    request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let expected = std::env::var("CORS_ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://127.0.0.1:5500".to_owned());
    if !origin_is_allowed(request.method(), request.headers(), &expected) {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(next.run(request).await)
}

#[cfg(test)]
mod origin_tests {
    use super::origin_is_allowed;
    use axum::http::{header::ORIGIN, HeaderMap, HeaderValue, Method};

    #[test]
    fn write_requires_the_exact_configured_origin() {
        let mut headers = HeaderMap::new();
        assert!(!origin_is_allowed(&Method::POST, &headers, "https://lifeflow.onrender.com"));

        headers.insert(ORIGIN, HeaderValue::from_static("https://attacker.example"));
        assert!(!origin_is_allowed(&Method::POST, &headers, "https://lifeflow.onrender.com"));

        headers.insert(ORIGIN, HeaderValue::from_static("https://lifeflow.onrender.com"));
        assert!(origin_is_allowed(&Method::POST, &headers, "https://lifeflow.onrender.com"));
    }

    #[test]
    fn safe_methods_do_not_require_an_origin_header() {
        let headers = HeaderMap::new();
        assert!(origin_is_allowed(&Method::GET, &headers, "https://lifeflow.onrender.com"));
        assert!(origin_is_allowed(&Method::HEAD, &headers, "https://lifeflow.onrender.com"));
        assert!(origin_is_allowed(&Method::OPTIONS, &headers, "https://lifeflow.onrender.com"));
    }
}
