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
        .fallback_service(ServeDir::new("/app/web").append_index_html_on_directories(true))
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

    async fn test_router() -> axum::Router {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL must be set for integration tests");
        let database = Database::connect(&database_url, 2)
            .await
            .expect("test database must be reachable");
        database.migrate().await.expect("SQLx migrations must succeed");
        build_router(AppState::new(database))
    }

    #[tokio::test]
    async fn sqlx_migrations_run_and_are_idempotent() {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL must be set for migration tests");
        let database = Database::connect(&database_url, 2)
            .await
            .expect("test database must be reachable");

        database.migrate().await.expect("first migration run must succeed");
        let first_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(database.pool())
            .await
            .expect("SQLx migration history must exist");
        assert_eq!(first_count, 8, "all eight checked-in migrations must run");

        database.migrate().await.expect("second migration run must succeed");
        let second_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(database.pool())
            .await
            .expect("SQLx migration history must remain available");
        assert_eq!(second_count, 8, "restarting must not rerun completed migrations");
    }

    #[tokio::test]
    async fn protected_api_rejects_missing_and_invalid_session_cookies() {
        let app = test_router().await;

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
    async fn logout_clears_cookie_without_a_valid_session() {
        let app = test_router().await;
        let response = app.oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/logout")
                .body(Body::empty())
                .unwrap()
        ).await.unwrap();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let cookie = response.headers().get("set-cookie")
            .expect("logout must always clear the session cookie")
            .to_str().unwrap();
        assert!(cookie.contains("lifeflow_session="));
        assert!(cookie.contains("Max-Age=0"));
        assert!(cookie.contains("HttpOnly"));
    }

    #[tokio::test]
    async fn health_endpoint_remains_public() {
        let app = test_router().await;
        let response = app.oneshot(
            Request::builder().uri("/health").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
