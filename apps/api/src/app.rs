use axum::{middleware, routing::get, Router};
use tower_http::services::ServeDir;
use crate::{modules, modules::auth::middleware::require_auth, state::AppState};

pub fn router(state: AppState) -> Router {
    build_router(state)
}

pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .nest("/api/projects", modules::project::routes())
        .nest("/api/activities", modules::activity::routes())
        .nest("/api/marks", modules::mark::routes())
        .nest("/api/auth", modules::auth::protected_routes())
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/health", get(health))
        .nest("/api/auth", modules::auth::public_routes())
        .merge(protected)
        .fallback_service(
            ServeDir::new("/app/web").append_index_html_on_directories(true)
                .not_found_service(ServeFile::new("/app/web/index.html")),
        )
        .with_state(state)
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({"ok": true, "service": "lifeflow-api"}))
}


#[cfg(test)]
mod tests {
    use super::build_router;
    use crate::infrastructure::database::Database;
    use crate::state::AppState;
    use axum::{body::Body, http::{Request, StatusCode}};
    use tower::ServiceExt;

    async fn test_router() -> Option<axum::Router> {
        let database_url = std::env::var("TEST_DATABASE_URL").ok()?;
        let database = Database::connect(&database_url, 2).await.ok()?;
        database.migrate().await.ok()?;
        Some(build_router(AppState::new(database)))
    }

    #[tokio::test]
    async fn protected_api_rejects_missing_and_invalid_session_cookies() {
        let Some(app) = test_router().await else {
            eprintln!("skipping HTTP auth test: TEST_DATABASE_URL is not set or unavailable");
            return;
        };

        let missing = app.clone().oneshot(
            Request::builder().uri("/api/projects").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);

        let invalid = app.oneshot(
            Request::builder()
                .uri("/api/projects")
                .header("cookie", "lifeflow_session=definitely-not-a-valid-token")
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(invalid.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn health_endpoint_remains_public() {
        let Some(app) = test_router().await else {
            eprintln!("skipping HTTP health test: TEST_DATABASE_URL is not set or unavailable");
            return;
        };
        let response = app.oneshot(
            Request::builder().uri("/health").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
