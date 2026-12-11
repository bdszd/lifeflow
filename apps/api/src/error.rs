use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Serialize;

#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    BadRequest { code: &'static str, message: String },
    NotFound { code: &'static str, message: String },
    Unauthorized,
    TooManyRequests,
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

    pub fn unauthorized() -> Self { Self::Unauthorized }
    pub fn too_many_requests() -> Self { Self::TooManyRequests }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFound { code, message: message.into() }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Database(error) => {
                tracing::error!(?error, "database operation failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error".to_owned(), "internal server error".to_owned())
            }
            Self::BadRequest { code, message } => (StatusCode::BAD_REQUEST, code.to_owned(), message),
            Self::NotFound { code, message } => (StatusCode::NOT_FOUND, code.to_owned(), message),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized".to_owned(), "用户名或密码错误，或会话已失效".to_owned()),
            Self::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "too_many_requests".to_owned(), "登录尝试过于频繁，请 15 分钟后再试".to_owned()),
        };
        (status, Json(ApiErrorBody {
            error: ApiErrorDetail { code, message }
        })).into_response()
    }
}
