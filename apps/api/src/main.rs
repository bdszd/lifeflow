mod app;
mod common;
mod error;
mod infrastructure;
mod modules;
mod state;

use std::{env, net::SocketAddr};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use infrastructure::database::Database;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "lifeflow_api=info,tower_http=info".into())
    ).init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let database = Database::connect(&database_url, 10).await?;
    database.migrate().await?;

    let app = app::router(state::AppState::new(database))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    // BIND_ADDR is an explicit override for local or custom deployments.
    // Managed platforms usually provide PORT and require binding on 0.0.0.0.
    let addr: SocketAddr = if let Ok(bind_addr) = env::var("BIND_ADDR") {
        bind_addr.parse()?
    } else if let Ok(port) = env::var("PORT") {
        SocketAddr::from(([0, 0, 0, 0], port.parse::<u16>()?))
    } else {
        "127.0.0.1:8080".parse()?
    };

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "LifeFlow API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
