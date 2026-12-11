pub mod handlers;
pub mod model;
pub mod repository;

use axum::{routing::post, Router};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(handlers::login))
        .route("/logout", post(handlers::logout))
}
