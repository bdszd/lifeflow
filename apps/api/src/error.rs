use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Serialize;

#[derive(Debug)]
pub enum AppError { Database(sqlx::Error), BadRequest(String) }
#[derive(Serialize)]
struct ErrorBody { error: String }
impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self { Self::Database(value) }
}
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Database(error) => {
                tracing::error!(?error, "database operation failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_owned())
            }
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
