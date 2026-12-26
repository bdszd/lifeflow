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
        .nest("/api/timeline-tags", modules::timeline_tag::routes())
        .nest("/api/management", modules::management::routes())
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
            .expect("SQLX migration history must exist");
        assert_eq!(first_count, 12, "all twelve checked-in migrations must run");
        let missing_management_ids: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE management_id IS NULL"
        ).fetch_one(database.pool()).await.expect("project management IDs must be queryable");
        assert_eq!(missing_management_ids, 0, "every existing project must have a management page");
        let missing_record_ids: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM management_daily_records WHERE management_id IS NULL"
        ).fetch_one(database.pool()).await.expect("daily record management IDs must be queryable");
        assert_eq!(missing_record_ids, 0, "every existing daily record must be linked to a management page");


        database.migrate().await.expect("second migration run must succeed");
        let second_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(database.pool())
            .await
            .expect("SQLX migration history must remain available");
        assert_eq!(second_count, 12, "restarting must not rerun completed migrations");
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

    #[tokio::test]
    async fn creating_duplicate_tag_returns_http_conflict() {
        use crate::modules::auth::repository::AuthRepository;
        use axum::body::to_bytes;
        use sha2::{Digest, Sha256};
        use uuid::Uuid;

        let database_url = std::env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL must be set for integration tests");
        let database = Database::connect(&database_url, 4)
            .await
            .expect("test database must be reachable");
        database.migrate().await.expect("SQLx migrations must succeed");

        let username = format!("tag-http-test-{}", Uuid::new_v4());
        let auth = AuthRepository::new(database.clone());
        auth.create_initial_user(&username, "test-password-long-enough")
            .await
            .expect("test user must be created");
        let (user_id, _, _) = auth.find_user(&username).await.unwrap().unwrap();

        let token = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let token_hash = Sha256::digest(token.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        auth.create_session(user_id, &token_hash, 1).await.unwrap();

        let app = build_router(AppState::new(database.clone()));
        let tag_name = format!("http-tag-{}", Uuid::new_v4());

        let create = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/tags")
                .header("content-type", "application/json")
                .header("cookie", format!("lifeflow_session={token}"))
                .body(Body::from(serde_json::json!({"name": tag_name}).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(create.status(), StatusCode::CREATED);
        let created_body = to_bytes(create.into_body(), usize::MAX).await.unwrap();
        let created_json: serde_json::Value = serde_json::from_slice(&created_body).unwrap();
        let tag_id = created_json["data"]["id"]
            .as_str()
            .expect("successful tag response must include its id");

        let duplicate = app.oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/tags")
                .header("content-type", "application/json")
                .header("cookie", format!("lifeflow_session={token}"))
                .body(Body::from(
                    serde_json::json!({"name": tag_name.to_uppercase()}).to_string()
                ))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(duplicate.status(), StatusCode::CONFLICT);
        let duplicate_body = to_bytes(duplicate.into_body(), usize::MAX).await.unwrap();
        let duplicate_json: serde_json::Value =
            serde_json::from_slice(&duplicate_body).unwrap();
        assert_eq!(
            duplicate_json["error"]["code"].as_str(),
            Some("tag_already_exists")
        );

        sqlx::query("DELETE FROM tags WHERE id = $1")
            .bind(Uuid::parse_str(tag_id).unwrap())
            .execute(database.pool())
            .await
            .unwrap();
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_id)
            .execute(database.pool())
            .await
            .unwrap();
    }

}
