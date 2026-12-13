pub mod handlers;
pub mod middleware;
pub mod model;
pub mod repository;

use axum::{routing::post, Router};
use crate::state::AppState;

pub fn public_routes() -> Router<AppState> {
    // Logout must remain reachable even when the session has expired or been revoked,
    // so the handler can always clear the browser cookie.
    Router::new()
        .route("/login", post(handlers::login))
        .route("/logout", post(handlers::logout))
}

pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .route("/me", axum::routing::get(handlers::me))
        .route("/password", axum::routing::put(handlers::change_password))
}
