use axum::{extract::State, http::{header::AUTHORIZATION, HeaderMap, StatusCode}, Json};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};

use crate::{error::AppError, state::AppState};
use super::{model::{LoginRequest, LoginResponse, SessionUser}, repository::AuthRepository};

fn token_hash(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    if input.username.trim().is_empty() || input.username.trim().len() > 64 || input.password.is_empty() || input.password.len() > 1024 {
        return Err(AppError::bad_request("invalid_credentials", "用户名或密码错误"));
    }
    let repo = AuthRepository::new(state.database);
    let username = input.username.trim();

    // Count every attempt, including unknown usernames, before looking up the account.
    // This prevents repeated guesses against the configured account from bypassing the limit.
    if !repo.register_login_attempt(username).await? {
        return Err(AppError::too_many_requests());
    }
    let Some((user_id, password_hash, is_active)) = repo.find_user(username).await? else {
        return Err(AppError::unauthorized());
    };
    if !is_active {
        return Err(AppError::unauthorized());
    }
    let parsed = PasswordHash::new(&password_hash).map_err(|_| AppError::unauthorized())?;
    if Argon2::default().verify_password(input.password.as_bytes(), &parsed).is_err() {
        return Err(AppError::unauthorized());
    }
    repo.clear_login_attempts(username).await?;

    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let access_token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let expires_at = repo.create_session(user_id, &token_hash(&access_token), 30).await?;
    Ok(Json(LoginResponse { access_token, token_type: "Bearer", expires_at }))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let token = bearer_token(&headers).ok_or_else(AppError::unauthorized)?;
    AuthRepository::new(state.database).revoke_session(&token_hash(token)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers.get(AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<SessionUser>, AppError> {
    let token = bearer_token(&headers).ok_or_else(AppError::unauthorized)?;
    let repo = AuthRepository::new(state.database);
    let user = repo.find_user_for_session(&token_hash(token)).await?
        .ok_or_else(AppError::unauthorized)?;
    Ok(Json(SessionUser { id: user.0, username: user.1 }))
}

pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<super::model::ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    if input.new_password.len() < 12 || input.new_password.len() > 1024 {
        return Err(AppError::bad_request("invalid_password", "新密码长度必须为 12 到 1024 字节"));
    }
    let token = bearer_token(&headers).ok_or_else(AppError::unauthorized)?;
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
    Ok(StatusCode::NO_CONTENT)
}
