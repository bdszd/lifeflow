mod app;
mod common;
mod error;
mod infrastructure;
mod modules;
mod security;
mod state;

use std::{env, net::SocketAddr};
use axum::http::{header::CONTENT_TYPE, HeaderValue, Method, StatusCode};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use infrastructure::database::Database;
use modules::auth::repository::AuthRepository;

fn parse_require_separate_database_roles(value: Option<&str>) -> Result<bool, String> {
    match value.map(str::trim) {
        None | Some("") => Ok(false),
        Some(value) if value.eq_ignore_ascii_case("true") => Ok(true),
        Some(value) if value.eq_ignore_ascii_case("false") => Ok(false),
        Some(_) => Err("REQUIRE_SEPARATE_DATABASE_ROLES must be either true or false".to_owned()),
    }
}

fn validate_database_roles(
    migration_role: &str,
    runtime_role: &str,
    require_separate_roles: bool,
) -> Result<(), String> {
    if require_separate_roles && migration_role == runtime_role {
        return Err(format!(
            "DATABASE_URL_DIRECT and DATABASE_URL must use different PostgreSQL roles when REQUIRE_SEPARATE_DATABASE_ROLES=true (both resolved to {runtime_role})"
        ));
    }
    Ok(())
}

#[cfg(unix)]
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl-C signal handler");
    };
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM signal handler")
            .recv()
            .await;
    };
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install Ctrl-C signal handler");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "lifeflow_api=info,tower_http=info".into())
    ).init();

    // Run migrations with the direct owner connection; use the pooled endpoint for app queries.
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let require_separate_roles = parse_require_separate_database_roles(
        env::var("REQUIRE_SEPARATE_DATABASE_ROLES").ok().as_deref(),
    )
    .map_err(std::io::Error::other)?;
    let direct_database_url = match env::var("DATABASE_URL_DIRECT") {
        Ok(value) => value,
        Err(_) if !require_separate_roles => database_url.clone(),
        Err(_) => {
            return Err("DATABASE_URL_DIRECT must be set when REQUIRE_SEPARATE_DATABASE_ROLES=true".into());
        }
    };

    let migration_database = Database::connect_direct(&direct_database_url, 2).await?;
    let database = if require_separate_roles {
        // Check role identity before running any migration. A misconfigured production
        // deployment must not silently run schema changes as the runtime application role.
        let runtime_database = Database::connect(&database_url, 10).await?;
        let migration_role = migration_database.current_user().await?;
        let runtime_role = runtime_database.current_user().await?;
        validate_database_roles(&migration_role, &runtime_role, true)
            .map_err(std::io::Error::other)?;
        migration_database.migrate().await?;
        migration_database.close().await;
        runtime_database
    } else {
        migration_database.migrate().await?;
        migration_database.close().await;
        Database::connect(&database_url, 10).await?
    };

    let admin_username = env::var("LIFEFLOW_ADMIN_USERNAME")
        .expect("LIFEFLOW_ADMIN_USERNAME must be set");
    let admin_password = env::var("LIFEFLOW_ADMIN_PASSWORD")
        .expect("LIFEFLOW_ADMIN_PASSWORD must be set");
    if admin_username.trim().is_empty() || admin_username.trim().len() > 64 {
        return Err("LIFEFLOW_ADMIN_USERNAME must contain 1 to 64 bytes".into());
    }
    if admin_password.len() < 12 || admin_password.len() > 1024 {
        return Err("LIFEFLOW_ADMIN_PASSWORD must contain 12 to 1024 bytes".into());
    }
    AuthRepository::new(database.clone())
        .create_initial_user(admin_username.trim(), &admin_password)
        .await
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    AuthRepository::new(database.clone()).cleanup_expired_sessions().await?;

    // Keep expired and long-revoked sessions from accumulating when nobody logs in.
    // The cleanup is idempotent, so multiple API instances may run it safely.
    let cleanup_database = database.clone();
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
    let cleanup_task = tokio::spawn(async move {
        const SESSION_CLEANUP_INTERVAL: std::time::Duration =
            std::time::Duration::from_secs(6 * 60 * 60);
        loop {
            tokio::select! {
                _ = tokio::time::sleep(SESSION_CLEANUP_INTERVAL) => {
                    match AuthRepository::new(cleanup_database.clone()).cleanup_expired_sessions().await {
                        Ok(deleted) if deleted > 0 => {
                            tracing::info!(deleted, "expired sessions cleaned up");
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::warn!(?error, "periodic session cleanup failed");
                        }
                    }
                }
                changed = shutdown_rx.changed() => {
                    if changed.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }
    });

    // Prepare the dummy Argon2 hash at startup so the first unknown-user login
    // does not pay an extra one-time hash-generation cost.
    modules::auth::handlers::initialize_dummy_password_hash();

    let allowed_origin = env::var("CORS_ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://127.0.0.1:5500".to_owned());
    let cors = CorsLayer::new()
        .allow_origin(allowed_origin.parse::<HeaderValue>()?)
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers([CONTENT_TYPE]);

    let app = app::router(state::AppState::new(database.clone()))
        .layer(axum::extract::DefaultBodyLimit::max(1_048_576))
        .layer(axum::middleware::from_fn(security::guard))
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, std::time::Duration::from_secs(30)))
        .layer(cors)
        .layer(axum::middleware::from_fn(modules::auth::middleware::require_same_origin))
        .layer(TraceLayer::new_for_http())
        .layer(axum::middleware::from_fn(security::security_headers));

    let addr: SocketAddr = if let Ok(bind_addr) = env::var("BIND_ADDR") {
        bind_addr.parse()?
    } else if let Ok(port) = env::var("PORT") {
        SocketAddr::from(([0, 0, 0, 0], port.parse::<u16>()?))
    } else {
        "127.0.0.1:8080".parse()?
    };

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "LifeFlow API listening");
    let server_result = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    // Stop background database work before closing the shared pool.
    let _ = shutdown_tx.send(true);
    if let Err(error) = cleanup_task.await {
        tracing::warn!(?error, "session cleanup task did not exit cleanly");
    }
    database.close().await;

    server_result?;
    Ok(())
}


#[cfg(test)]
mod startup_config_tests {
    use super::{parse_require_separate_database_roles, validate_database_roles};

    #[test]
    fn separate_database_roles_flag_is_parsed_strictly() {
        assert!(!parse_require_separate_database_roles(None).unwrap());
        assert!(parse_require_separate_database_roles(Some("true")).unwrap());
        assert!(!parse_require_separate_database_roles(Some("FALSE")).unwrap());
        assert!(parse_require_separate_database_roles(Some("treu")).is_err());
    }

    #[test]
    fn production_rejects_identical_migration_and_runtime_roles() {
        let error = validate_database_roles("lifeflow_app", "lifeflow_app", true)
            .expect_err("production must reject a shared database role");
        assert!(error.contains("REQUIRE_SEPARATE_DATABASE_ROLES=true"));
    }

    #[test]
    fn production_accepts_distinct_database_roles() {
        assert!(validate_database_roles("neondb_owner", "lifeflow_app", true).is_ok());
    }

    #[test]
    fn local_development_can_use_one_database_role() {
        assert!(validate_database_roles("postgres", "postgres", false).is_ok());
    }
}
