pub mod handlers;
pub mod middleware;
pub mod model;
pub mod repository;

use axum::{routing::post, Router};
use crate::state::AppState;

pub fn public_routes() -> Router<AppState> {
    Router::new().route("/login", post(handlers::login))
}

pub fn protected_routes() -> Router<AppState> {
    Router::new().route("/logout", post(handlers::logout)).route("/me", axum::routing::get(handlers::me))
        .route("/password", axum::routing::put(handlers::change_password))
}
