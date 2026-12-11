pub mod handlers;
pub mod model;
pub mod repository;

use axum::{routing::get, Router};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::list::list).post(handlers::create::create))
        .route("/{id}", get(handlers::get::get).put(handlers::update::update).delete(handlers::delete::delete))
        .route("/{id}/restore", axum::routing::post(handlers::restore::restore))
}
