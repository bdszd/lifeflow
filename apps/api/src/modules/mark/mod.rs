pub mod handlers;
pub mod model;
pub mod repository;

use axum::{routing::{get, post}, Router};

use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::list::list).post(handlers::create::create))
        .route("/{id}", axum::routing::delete(handlers::delete::delete))
        .route("/{id}/restore", post(handlers::restore::restore))
}
