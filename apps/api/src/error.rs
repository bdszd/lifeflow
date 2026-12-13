use axum::{http::{header::RETRY_AFTER, HeaderValue, StatusCode}, response::{IntoResponse, Response}, Json};
use serde::Serialize;

#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    BadRequest { code: &'static str, message: String },
    Conflict { code: &'static str, message: String },
    NotFound { code: &'static str, message: String },
    Unauthorized,
    TooManyRequests,
    RateLimited { retry_after_seconds: u64 },
}

#[derive(Debug, Serialize)]
pub struct ApiErrorDetail {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub error: ApiErrorDetail,
}

impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self { Self::Database(value) }
}

impl AppError {
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::BadRequest { code, message: message.into() }
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict { code, message: message.into() }
    }

    pub fn unauthorized() -> Self { Self::Unauthorized }
    pub fn too_many_requests() -> Self { Self::TooManyRequests }
    pub fn rate_limited(retry_after_seconds: u64) -> Self {
        Self::RateLimited { retry_after_seconds }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFound { code, message: message.into() }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, retry_after) = match self {
            Self::Database(error) => {
                tracing::error!(?error, "database operation failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error".to_owned(), "internal server error".to_owned(), None)
            }
            Self::BadRequest { code, message } => (StatusCode::BAD_REQUEST, code.to_owned(), message, None),
            Self::Conflict { code, message } => (StatusCode::CONFLICT, code.to_owned(), message, None),
            Self::NotFound { code, message } => (StatusCode::NOT_FOUND, code.to_owned(), message, None),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized".to_owned(), "用户名或密码错误，或会话已失效".to_owned(), None),
            Self::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "service_busy".to_owned(), "登录验证资源暂时繁忙，请稍后重试".to_owned(), None),
            Self::RateLimited { retry_after_seconds } => (
                StatusCode::TOO_MANY_REQUESTS,
                "login_rate_limited".to_owned(),
                "登录尝试次数已达到限制，请在指定时间后重试".to_owned(),
                Some(retry_after_seconds),
            ),
        };
        let mut response = (status, Json(ApiErrorBody {
            error: ApiErrorDetail { code, message }
        })).into_response();
        if let Some(seconds) = retry_after
            && let Ok(value) = HeaderValue::from_str(&seconds.to_string())
        {
            response.headers_mut().insert(RETRY_AFTER, value);
        }
        response
    }
}
