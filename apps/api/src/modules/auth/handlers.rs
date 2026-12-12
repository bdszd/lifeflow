use axum::{
    body::Body,
    extract::State,
    http::{header::{COOKIE, SET_COOKIE}, HeaderMap, Response, StatusCode},
    response::IntoResponse,
    Json,
};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

use crate::{error::AppError, state::AppState};
use super::{model::{LoginRequest, LoginResponse, SessionUser}, repository::AuthRepository};

const SESSION_COOKIE: &str = "lifeflow_session";
const SESSION_LIFETIME_DAYS: i64 = 30;

fn dummy_password_hash() -> &'static str {
    static DUMMY_HASH: OnceLock<String> = OnceLock::new();
    DUMMY_HASH.get_or_init(|| {
        use argon2::{password_hash::{rand_core::OsRng, SaltString}, PasswordHasher};
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(b"lifeflow-invalid-account-dummy-password", &salt)
            .expect("Argon2 must be available to initialize the dummy login hash")
            .to_string()
    })
}

pub fn initialize_dummy_password_hash() {
    let _ = dummy_password_hash();
}

fn token_hash(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn secure_cookie() -> bool {
    std::env::var("COOKIE_SECURE")
        .map(|value| !value.eq_ignore_ascii_case("false"))
        .unwrap_or(true)
}

fn session_cookie(token: &str, max_age_seconds: i64) -> String {
    let secure = if secure_cookie() { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={token}; Path=/; Max-Age={max_age_seconds}; HttpOnly; SameSite=Lax{secure}"
    )
}

pub fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers.get(COOKIE)?.to_str().ok()?.split(';').find_map(|part| {
        let (name, value) = part.trim().split_once('=')?;
        (name == SESSION_COOKIE
            && value.len() == 64
            && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then_some(value)
    })
}

fn clear_session_cookie(response: &mut Response<Body>) {
    if let Ok(value) = session_cookie("", 0).parse() {
        response.headers_mut().insert(SET_COOKIE, value);
    }
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<LoginRequest>,
) -> Result<Response<Body>, AppError> {
    if input.username.trim().is_empty() || input.username.trim().len() > 64 || input.password.is_empty() || input.password.len() > 1024 {
        return Err(AppError::bad_request("invalid_credentials", "用户名或密码错误"));
    }
    // Use Render's managed-ingress client IP header; never trust X-Forwarded-For.
    // Limit failed credentials without locking the account by username.
    let client_ip = crate::security::login_client_ip(&headers);
    let login_attempt = crate::security::reserve_login_attempt(client_ip)
        .map_err(|retry_after| {
            if retry_after == 0 { AppError::too_many_requests() }
            else { AppError::rate_limited(retry_after) }
        })?;
    let _login_permit = crate::security::try_login_verification_permit()
        .map_err(|_| AppError::too_many_requests())?;
    let repo = AuthRepository::new(state.database);
    let username = input.username.trim();
    let user = repo.find_user(username).await?;
    let password_hash = user
        .as_ref()
        .map(|(_, password_hash, _)| password_hash.as_str())
        .unwrap_or_else(|| dummy_password_hash());
    // Always perform one Argon2 verification, including for unknown or inactive
    // accounts, so username existence is not exposed by a cheap early return.
    let password_valid = PasswordHash::new(password_hash)
        .ok()
        .is_some_and(|parsed| Argon2::default().verify_password(input.password.as_bytes(), &parsed).is_ok());
    let Some((user_id, _, is_active)) = user else {
        login_attempt.record_failure();
        return Err(AppError::unauthorized());
    };
    if !is_active || !password_valid {
        crate::security::record_login_failure(client_ip);
        return Err(AppError::unauthorized());
    }
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let access_token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let expires_at = repo.create_session(user_id, &token_hash(&access_token), SESSION_LIFETIME_DAYS).await?;

    // Startup cleanup alone is insufficient for a long-lived service. Opportunistically
    // remove expired and long-revoked sessions after successful logins as well.
    if let Err(error) = repo.cleanup_expired_sessions().await {
        tracing::warn!(?error, "expired session cleanup failed");
    }

    let mut response = Json(LoginResponse { expires_at }).into_response();
    let cookie = session_cookie(&access_token, SESSION_LIFETIME_DAYS * 24 * 60 * 60);
    response.headers_mut().insert(SET_COOKIE, cookie.parse().map_err(|_| AppError::unauthorized())?);
    Ok(response)
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response<Body>, AppError> {
    if let Some(token) = session_token(&headers) {
        AuthRepository::new(state.database)
            .revoke_session(&token_hash(token))
            .await?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    clear_session_cookie(&mut response);
    Ok(response)
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<SessionUser>, AppError> {
    let token = session_token(&headers).ok_or_else(AppError::unauthorized)?;
    let repo = AuthRepository::new(state.database);
    let user = repo.find_user_for_session(&token_hash(token)).await?
        .ok_or_else(AppError::unauthorized)?;
    Ok(Json(SessionUser { id: user.0, username: user.1 }))
}

pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<super::model::ChangePasswordRequest>,
) -> Result<Response<Body>, AppError> {
    if input.current_password.is_empty() || input.current_password.len() > 1024 {
        return Err(AppError::bad_request("invalid_current_password", "当前密码长度必须为 1 到 1024 字节"));
    }
    if input.new_password.len() < 12 || input.new_password.len() > 1024 {
        return Err(AppError::bad_request("invalid_password", "新密码长度必须为 12 到 1024 字节"));
    }
    let _login_permit = crate::security::try_login_verification_permit()
        .map_err(|_| AppError::too_many_requests())?;
    let token = session_token(&headers).ok_or_else(AppError::unauthorized)?;
    let repo = AuthRepository::new(state.database);
    let current = repo.find_user_for_session(&token_hash(token)).await?
        .ok_or_else(AppError::unauthorized)?;
    let Some((user_id, stored_hash, active)) = repo.find_user(&current.1).await? else {
        return Err(AppError::unauthorized());
    };
    if !active {
        return Err(AppError::unauthorized());
    }
    let parsed = PasswordHash::new(&stored_hash).map_err(|_| AppError::unauthorized())?;
    if Argon2::default().verify_password(input.current_password.as_bytes(), &parsed).is_err() {
        return Err(AppError::unauthorized());
    }
    use argon2::{password_hash::{rand_core::OsRng, SaltString}, PasswordHasher};
    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default().hash_password(input.new_password.as_bytes(), &salt)
        .map_err(|_| AppError::unauthorized())?.to_string();
    repo.change_password(user_id, &new_hash).await?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    clear_session_cookie(&mut response);
    Ok(response)
}


#[cfg(test)]
mod tests {
    use super::session_token;
    use axum::http::{header::COOKIE, HeaderMap, HeaderValue};

    #[test]
    fn session_cookie_is_extracted_without_exposing_bearer_tokens() {
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_static("theme=light; lifeflow_session=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef; other=value"),
        );
        assert_eq!(session_token(&headers), Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn missing_or_malformed_session_cookie_is_rejected() {
        let headers = HeaderMap::new();
        assert_eq!(session_token(&headers), None);

        for cookie in [
            "lifeflow_session=",
            "lifeflow_session=abc123",
            "lifeflow_session=zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(COOKIE, HeaderValue::from_str(cookie).unwrap());
            assert_eq!(session_token(&headers), None);
        }
    }

    #[test]
    fn session_cookie_accepts_only_64_hexadecimal_characters() {
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_static("lifeflow_session=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
        );
        assert_eq!(
            session_token(&headers),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
    }

    #[test]
    fn dummy_hash_is_stable_and_uses_the_expected_argon2_format() {
        use argon2::{Argon2, PasswordHash, PasswordVerifier};

        super::initialize_dummy_password_hash();
        let first = super::dummy_password_hash();
        let second = super::dummy_password_hash();
        assert_eq!(first, second);

        let parsed = PasswordHash::new(first).expect("dummy hash must be valid");
        assert!(Argon2::default()
            .verify_password(b"not-the-dummy-password", &parsed)
            .is_err());
    }
}
