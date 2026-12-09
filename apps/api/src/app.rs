use axum::{routing::get, Router};
use crate::{modules, state::AppState};

pub fn router(state: AppState) -> Router {
    Router::new().route("/health", get(health))
        .nest("/api/projects", modules::project::routes())
        .nest("/api/activities", modules::activity::routes())
        .nest("/api/marks", modules::mark::routes())
        .with_state(state)
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({"ok": true, "service": "lifeflow-api"}))
}
