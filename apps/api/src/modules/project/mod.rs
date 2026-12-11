pub mod handlers;
pub mod model;
pub mod repository;

use axum::{routing::{get, post}, Router};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::list::list).post(handlers::create::create))
        .route("/tags", get(handlers::list_tags::list).post(handlers::create_tag::create))
        .route("/tags/{id}", axum::routing::delete(handlers::delete_tag::delete))
        .route("/reorder", axum::routing::put(handlers::reorder::reorder))
        .route("/{id}", get(handlers::get::get).put(handlers::update::update))
        .route("/{id}/outline-versions", get(handlers::list_outline_versions::list).post(handlers::create_outline_version::create))
        .route("/{id}/outline-versions/{version}", axum::routing::put(handlers::update_outline_version::update))
        .route("/{id}/archive", post(handlers::archive::archive))
        .route("/{id}/restore", post(handlers::restore::restore))
}
