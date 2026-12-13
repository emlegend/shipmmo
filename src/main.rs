//! Entry point for the ship MMO backend.
//!
//! P004 implements basic application startup: a Tokio runtime starts an
//! Axum application that serves HTTP requests and can be stopped cleanly
//! with Ctrl+C.
//!
//! P005 loads the bind address and database URL from environment variables
//! (see `config` module and `.env.example`), with defaults that preserve
//! the previous hardcoded address `127.0.0.1:3000`.
//!
//! Dedicated application error types (P006) and structured tracing
//! initialization (P007) are implemented in later tasks.

mod config;

use axum::{routing::get, Router};
use tokio::net::TcpListener;

use config::Config;

/// Starts the application and serves until a shutdown signal is received.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env()?;
    let bind_addr = config.bind_addr;

    let app = Router::new().route("/", get(root_handler));

    let listener = TcpListener::bind(bind_addr).await?;
    println!("ship-mmo-backend listening on http://{bind_addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    println!("ship-mmo-backend stopped cleanly");
    Ok(())
}

/// Placeholder root handler proving that the HTTP server responds.
///
/// Real endpoints (authentication, ships, WebSocket) are added in later tasks.
async fn root_handler() -> &'static str {
    "ship-mmo-backend is running"
}

/// Waits for Ctrl+C and then lets the server shut down gracefully.
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install Ctrl+C handler");
    println!("Shutdown signal received, shutting down gracefully...");
}
