pub mod handler;
pub mod model;
pub mod repository;
use axum::{routing::get, Router};
use crate::state::AppState;
pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(handler::list).post(handler::create))
}
