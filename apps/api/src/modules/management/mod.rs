pub mod handlers;
pub mod model;
pub mod repository;

use axum::{routing::get,Router};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/managements/{management_id}/projects/{project_id}/days",get(handlers::list::list))
        .route("/managements/{management_id}/projects/{project_id}/days/{date}",get(handlers::get::get).put(handlers::save::save))
}
