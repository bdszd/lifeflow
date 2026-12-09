mod models;

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use sqlx::postgres::PgPoolOptions;
use std::{env, net::SocketAddr};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState { pub db: sqlx::PgPool }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "lifeflow_api=info,tower_http=info".into())
    ).init();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = PgPoolOptions::new().max_connections(5).connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&db).await?;
    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/projects", get(models::list_projects).post(models::create_project))
        .route("/api/activities", get(models::list_activities).post(models::create_activity))
        .route("/api/marks", get(models::list_marks).post(models::create_mark))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());
    let addr: SocketAddr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "LifeFlow API listening");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::OK, Json(serde_json::json!({"ok": true, "service": "lifeflow-api"})))
}
