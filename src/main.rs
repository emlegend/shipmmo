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
//! P006 defines the basic error types in the `error` module: configuration
//! errors are typed with `thiserror`, startup failures are aggregated into
//! one application error, and an HTTP error response never leaks internal
//! details to clients.
//!
//! P007 initializes structured logging with tracing (see the `logging`
//! module): startup, shutdown, and error output now go through `tracing`
//! and are controlled by the `RUST_LOG` environment variable.

mod config;
mod error;
mod logging;

use axum::{routing::get, Router};
use tokio::net::TcpListener;
use tracing::info;

use config::Config;
use error::Result;

/// Starts the application and serves until a shutdown signal is received.
///
/// Logging is initialized first (P007) so that every later message,
// including startup failures, is structured. On a startup error the full
/// message is logged and the process exits with code 1, so failed starts
/// are visible to scripts and process managers.
#[tokio::main]
async fn main() {
    logging::init_tracing();

    if let Err(err) = run().await {
        tracing::error!("startup failed: {err}");
        std::process::exit(1);
    }
}

/// Runs the server: loads configuration, binds the socket, and serves
/// requests until a shutdown signal is received.
///
/// # Errors
///
/// Returns an application error if the configuration is invalid or the
/// server cannot bind or serve.
async fn run() -> Result<()> {
    let config = Config::from_env()?;
    let bind_addr = config.bind_addr;

    let app = Router::new().route("/", get(root_handler));

    let listener = TcpListener::bind(bind_addr).await?;
    info!("ship-mmo-backend listening on http://{bind_addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("ship-mmo-backend stopped cleanly");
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
    info!("shutdown signal received, shutting down gracefully");
}
