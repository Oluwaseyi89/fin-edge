use tokio::net::TcpListener;
use dotenvy::dotenv;
use std::net::SocketAddr;
use std::env;
use std::fs;

fn running_in_wsl() -> bool {
    #[cfg(unix)]
    {
        if let Ok(contents) = fs::read_to_string("/proc/version") {
            let lc = contents.to_lowercase();
            return lc.contains("microsoft") || lc.contains("wsl");
        }
        false
    }
    #[cfg(not(unix))]
    {
        false
    }
}
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// Use the library crate's modules from `finedge_service`.
use finedge_service::routes;

#[tokio::main]
async fn main() {
    dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Choose a sensible default host depending on environment. When running under WSL,
    // bind to 0.0.0.0 so the service is reachable from Windows host browsers.
    let host = match env::var("HOST") {
        Ok(v) => v,
        Err(_) => {
            if env::var("WSL_DISTRO_NAME").is_ok() || env::var("WSLENV").is_ok() || running_in_wsl() {
                "0.0.0.0".to_string()
            } else {
                "127.0.0.1".to_string()
            }
        }
    };

    // Parse port as integer with a safe default.
    let port: u16 = env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(4000);

    let auth_secret = env::var("AUTH_SECRET").unwrap_or_else(|_| "dev_change_me".to_string());

    // Attempt to connect to DB; if not configured, run in mock mode.
    let db = finedge_service::config::database::connect_pool().await;

    // If we have a DB pool, apply migrations from the migrations/ folder automatically.
    if let Some(pool) = db.as_ref() {
        match sqlx::migrate!("./migrations").run(pool).await {
            Ok(_) => tracing::info!("Database migrations applied successfully"),
            Err(e) => tracing::error!("Database migrations failed: {}", e),
        }
    }

    let app = routes::create_router(auth_secret, db);

    // If we appear to be running under WSL and the chosen host is loopback, prefer 0.0.0.0
    if running_in_wsl() {
        let host_is_loopback = host == "127.0.0.1" || host == "localhost" || host.starts_with("127.");
        if host_is_loopback {
            tracing::info!("Detected WSL environment; overriding host to 0.0.0.0 for cross-host access");
            // override host so Windows host can reach the service
            let host = "0.0.0.0";
            // Recompute addr with new host
            let addr: SocketAddr = format!("{}:{}", host, port).parse().expect("invalid address");
            tracing::info!(%addr, "Starting FinEdge service");
            let listener = TcpListener::bind(addr).await.expect("failed to bind address");
            axum::serve(listener, app).await.unwrap();
            return;
        }
    }

    let addr: SocketAddr = format!("{}:{}", host, port).parse().expect("invalid address");

    tracing::info!(%addr, "Starting FinEdge service");
    let listener = TcpListener::bind(addr).await.expect("failed to bind address");
    axum::serve(listener, app).await.unwrap();
}
