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
        assert_eq!(first_count, 13, "all thirteen checked-in migrations must run");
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
        assert_eq!(second_count, 13, "restarting must not rerun completed migrations");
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


    // Ensures this integration test leaves no rows behind, even if an assertion panics.
    struct TimelineTagTestCleanup {
        pool: sqlx::PgPool,
        username: String,
        title_prefix: String,
    }

    impl Drop for TimelineTagTestCleanup {
        fn drop(&mut self) {
            let pool = self.pool.clone();
            let username = self.username.clone();
            let title_pattern = format!("{}%", self.title_prefix);
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                tokio::task::block_in_place(|| {
                    handle.block_on(async move {
                        let _ = sqlx::query("DELETE FROM timeline_tags WHERE title LIKE $1")
                            .bind(title_pattern)
                            .execute(&pool)
                            .await;
                        let _ = sqlx::query("DELETE FROM users WHERE username = $1")
                            .bind(username)
                            .execute(&pool)
                            .await;
                    });
                });
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn timeline_tags_http_api_covers_auth_crud_validation_ranges_and_pagination() {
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

        let username = format!("timeline-tag-http-test-{}", Uuid::new_v4());
        let title_prefix = format!("timeline-tag-test-{}-", Uuid::new_v4());
        let _cleanup = TimelineTagTestCleanup {
            pool: database.pool().clone(),
            username: username.clone(),
            title_prefix: title_prefix.clone(),
        };
        let auth = AuthRepository::new(database.clone());
        auth.create_initial_user(&username, "test-password-long-enough")
            .await
            .expect("test user must be created");
        let (user_id, _, _) = auth.find_user(&username).await.unwrap().unwrap();

        let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let token_hash = Sha256::digest(token.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        auth.create_session(user_id, &token_hash, 1).await.unwrap();

        let app = build_router(AppState::new(database.clone()));
        let cookie = format!("lifeflow_session={token}");

        // Timeline tags are private data and must use the same session gate as other APIs.
        let unauthorized = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

        let unauthorized_create = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(r#"{"title":"must not be created","tagged_at":"2026-12-26T09:00:00Z"}"#))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(unauthorized_create.status(), StatusCode::UNAUTHORIZED);

        let unauthorized_update = app.clone().oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/timeline-tags/{}", Uuid::new_v4()))
                .header("content-type", "application/json")
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(r#"{"title":"must not be updated","tagged_at":"2026-12-26T09:00:00Z"}"#))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(unauthorized_update.status(), StatusCode::UNAUTHORIZED);

        let unauthorized_delete = app.clone().oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/timeline-tags/{}", Uuid::new_v4()))
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(unauthorized_delete.status(), StatusCode::UNAUTHORIZED);

        let first = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": format!("  {title_prefix}first timeline note  "),
                    "content": "  first content  ",
                    "tagged_at": "2026-12-26T09:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(first.status(), StatusCode::CREATED);
        let first_body = to_bytes(first.into_body(), usize::MAX).await.unwrap();
        let first_json: serde_json::Value = serde_json::from_slice(&first_body).unwrap();
        let first_id = Uuid::parse_str(
            first_json["data"]["id"].as_str().expect("created tag must have an id")
        ).unwrap();
        assert_eq!(first_json["data"]["title"], format!("{title_prefix}first timeline note"));
        assert_eq!(first_json["data"]["content"], "first content");
        assert_eq!(first_json["data"]["tagged_at"], "2026-12-26T09:00:00Z");

        let second = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": format!("{title_prefix}second timeline note"),
                    "content": null,
                    "tagged_at": "2026-12-26T10:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(second.status(), StatusCode::CREATED);
        let second_body = to_bytes(second.into_body(), usize::MAX).await.unwrap();
        let second_json: serde_json::Value = serde_json::from_slice(&second_body).unwrap();
        let second_id = Uuid::parse_str(
            second_json["data"]["id"].as_str().expect("created tag must have an id")
        ).unwrap();
        assert!(second_json["data"]["content"].is_null());

        // The upper bound is exclusive. The next day's midnight must not leak into this day.
        let next_day = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": format!("{title_prefix}next day note"),
                    "tagged_at": "2026-12-27T00:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(next_day.status(), StatusCode::CREATED);
        drop(next_day);

        // Exercise the exact date-range + pagination contract consumed by the frontend.
        let page_one = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags?from=2026-12-26T00%3A00%3A00Z&to=2026-12-27T00%3A00%3A00Z&limit=1&offset=0")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(page_one.status(), StatusCode::OK);
        let page_one_body = to_bytes(page_one.into_body(), usize::MAX).await.unwrap();
        let page_one_json: serde_json::Value = serde_json::from_slice(&page_one_body).unwrap();
        assert_eq!(page_one_json["data"].as_array().unwrap().len(), 1);
        assert_eq!(page_one_json["data"][0]["id"], first_id.to_string());
        assert_eq!(page_one_json["data"][0]["title"], format!("{title_prefix}first timeline note"));
        assert_eq!(page_one_json["pagination"]["limit"], 1);
        assert_eq!(page_one_json["pagination"]["offset"], 0);

        let page_two = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags?from=2026-12-26T00%3A00%3A00Z&to=2026-12-27T00%3A00%3A00Z&limit=1&offset=1")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(page_two.status(), StatusCode::OK);
        let page_two_body = to_bytes(page_two.into_body(), usize::MAX).await.unwrap();
        let page_two_json: serde_json::Value = serde_json::from_slice(&page_two_body).unwrap();
        assert_eq!(page_two_json["data"].as_array().unwrap().len(), 1);
        assert_eq!(page_two_json["data"][0]["id"], second_id.to_string());
        assert_eq!(page_two_json["data"][0]["title"], format!("{title_prefix}second timeline note"));

        // Use a fresh one-second window so rows left by earlier CI runs cannot
        // contaminate this assertion (timeline_tags is a shared single-user table).
        let tied_at = chrono::DateTime::from_timestamp(chrono::Utc::now().timestamp(), 0)
            .expect("current timestamp must be representable");
        let tied_end = tied_at + chrono::Duration::seconds(1);
        let tied_at_text = tied_at.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let tied_end_text = tied_end.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let mut tied_ids = Vec::new();
        for suffix in ["tie-a", "tie-b"] {
            let tied = app.clone().oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/timeline-tags")
                    .header("content-type", "application/json")
                    .header("cookie", &cookie)
                    .header("origin", "http://127.0.0.1:5500")
                    .body(Body::from(serde_json::json!({
                        "title": format!("{title_prefix}{suffix}"),
                        "tagged_at": tied_at
                    }).to_string()))
                    .unwrap(),
            ).await.unwrap();
            assert_eq!(tied.status(), StatusCode::CREATED);
            let body = to_bytes(tied.into_body(), usize::MAX).await.unwrap();
            let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
            tied_ids.push(json["data"]["id"].as_str().unwrap().to_owned());
        }
        tied_ids.sort();

        let tied_page = app.clone().oneshot(
            Request::builder()
                .uri(format!(
                    "/api/timeline-tags?from={}&to={}&limit=10&offset=0",
                    tied_at_text.replace(':', "%3A"),
                    tied_end_text.replace(':', "%3A")
                ))
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(tied_page.status(), StatusCode::OK);
        let tied_body = to_bytes(tied_page.into_body(), usize::MAX).await.unwrap();
        let tied_json: serde_json::Value = serde_json::from_slice(&tied_body).unwrap();
        let actual_tied_ids = tied_json["data"].as_array().unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(actual_tied_ids, tied_ids);

        let reversed_range = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags?from=2026-12-27T00%3A00%3A00Z&to=2026-12-26T00%3A00%3A00Z")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(reversed_range.status(), StatusCode::BAD_REQUEST);
        let reversed_body = to_bytes(reversed_range.into_body(), usize::MAX).await.unwrap();
        let reversed_json: serde_json::Value = serde_json::from_slice(&reversed_body).unwrap();
        assert_eq!(reversed_json["error"]["code"], "invalid_time_range");

        let invalid_limit = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags?limit=101")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(invalid_limit.status(), StatusCode::BAD_REQUEST);

        let blank_title = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": "   ",
                    "tagged_at": "2026-12-26T11:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(blank_title.status(), StatusCode::BAD_REQUEST);
        let blank_body = to_bytes(blank_title.into_body(), usize::MAX).await.unwrap();
        let blank_json: serde_json::Value = serde_json::from_slice(&blank_body).unwrap();
        assert_eq!(blank_json["error"]["code"], "invalid_title");

        let too_long_content = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/timeline-tags")
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": "content boundary",
                    "content": "x".repeat(20_001),
                    "tagged_at": "2026-12-26T11:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(too_long_content.status(), StatusCode::BAD_REQUEST);

        // Update must persist all editable fields and return the canonical database row.
        let update = app.clone().oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/timeline-tags/{first_id}"))
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": format!("{title_prefix}updated timeline note"),
                    "content": "updated content",
                    "tagged_at": "2026-12-26T12:30:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(update.status(), StatusCode::OK);
        let update_body = to_bytes(update.into_body(), usize::MAX).await.unwrap();
        let update_json: serde_json::Value = serde_json::from_slice(&update_body).unwrap();
        assert_eq!(update_json["data"]["id"], first_id.to_string());
        assert_eq!(update_json["data"]["title"], format!("{title_prefix}updated timeline note"));
        assert_eq!(update_json["data"]["content"], "updated content");
        assert_eq!(update_json["data"]["tagged_at"], "2026-12-26T12:30:00Z");

        let missing_update = app.clone().oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/timeline-tags/{}", Uuid::new_v4()))
                .header("content-type", "application/json")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::from(serde_json::json!({
                    "title": "missing",
                    "tagged_at": "2026-12-26T12:00:00Z"
                }).to_string()))
                .unwrap(),
        ).await.unwrap();
        assert_eq!(missing_update.status(), StatusCode::NOT_FOUND);

        let malformed_id = app.clone().oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/timeline-tags/not-a-uuid")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(malformed_id.status(), StatusCode::BAD_REQUEST);

        let delete = app.clone().oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/timeline-tags/{first_id}"))
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(delete.status(), StatusCode::NO_CONTENT);

        let repeated_delete = app.clone().oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/timeline-tags/{first_id}"))
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(repeated_delete.status(), StatusCode::NOT_FOUND);

        let remaining = app.clone().oneshot(
            Request::builder()
                .uri("/api/timeline-tags?from=2026-12-26T00%3A00%3A00Z&to=2026-12-27T00%3A00%3A00Z")
                .header("cookie", &cookie)
                .header("origin", "http://127.0.0.1:5500")
                .body(Body::empty())
                .unwrap(),
        ).await.unwrap();
        assert_eq!(remaining.status(), StatusCode::OK);
        let remaining_body = to_bytes(remaining.into_body(), usize::MAX).await.unwrap();
        let remaining_json: serde_json::Value = serde_json::from_slice(&remaining_body).unwrap();
        let remaining_ids = remaining_json["data"].as_array().unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(remaining_ids, vec![second_id.to_string()]);

        // _cleanup removes the uniquely-prefixed rows and test account on every exit path.
    }

}
