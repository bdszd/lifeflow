mod app;
mod error;
mod modules;
mod state;

use sqlx::postgres::PgPoolOptions;
use std::{env, net::SocketAddr};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "lifeflow_api=info,tower_http=info".into())).init();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new().max_connections(10).connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    let app = app::router(state::AppState::new(pool))
        .layer(CorsLayer::permissive()).layer(TraceLayer::new_for_http());
    let addr: SocketAddr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "LifeFlow API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
