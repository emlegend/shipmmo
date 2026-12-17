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
//!
//! P012 adds the PostgreSQL connection parameters parsed from the `PG*`
//! environment variables (see the `pg_config` module), including hostnames
//! such as `localhost` or Docker service names.
//!
//! P013 creates the SQLx PostgreSQL connection pool at startup (see the
//! `db` module); if PostgreSQL is unreachable the server fails to start
//! instead of running without a database.
//!
//! P014 adds `GET /health`, which reports whether the database answers a
//! `SELECT 1` query through the pool.

mod auth;
mod config;
mod db;
mod error;
mod logging;
mod persistence;
mod pg_config;
mod players;
mod ships;
mod websocket;
mod world;

use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing::info;

use config::Config;
use error::Result;

/// Starts the application and serves until a shutdown signal is received.
///
/// Logging is initialized first (P007) so that every later message,
/// including startup failures, is structured. On a startup error the full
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

/// Runs the server: loads configuration, connects to PostgreSQL, binds the
/// socket, and serves requests until a shutdown signal is received.
///
/// # Errors
///
/// Returns an application error if the configuration is invalid, the
/// database pool cannot be created, or the server cannot bind or serve.
async fn run() -> Result<()> {
    let config = Config::from_env()?;
    let bind_addr = config.bind_addr;

    let pool = db::create_pool(&config.pg).await?;
    info!("connected to PostgreSQL pool");

    let world = world::WorldState::new();
    match persistence::recover_world_on_startup(&pool, &world).await {
        Ok(count) => info!("recovered {count} ship(s) from database"),
        Err(err) => tracing::warn!("startup world recovery skipped: {err}"),
    }

    let (broadcast_tx, _) = tokio::sync::broadcast::channel(64);
    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let sim_handle = tokio::spawn(world::run_simulation_loop(
        world.clone(),
        Some(broadcast_tx.clone()),
        shutdown_rx.clone(),
    ));
    let persist_handle = tokio::spawn(persistence::run_persistence_loop(
        pool.clone(),
        world.clone(),
        shutdown_rx,
    ));

    let ws_state = websocket::WsState {
        pool: pool.clone(),
        world,
        broadcast_tx,
    };

    let app = Router::new()
        .route("/", get(root_handler))
        .route("/health", get(health_handler))
        .nest("/auth", auth::router())
        .nest("/players", players::router())
        .nest("/ships", ships::router())
        .with_state(pool.clone())
        .merge(websocket::router(ws_state))
        .layer(middleware::from_fn(cors_middleware));

    let listener = TcpListener::bind(bind_addr).await?;
    info!("ship-mmo-backend listening on http://{bind_addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    let _ = shutdown_tx.send(true);
    let _ = sim_handle.await;
    let _ = persist_handle.await;

    pool.close().await;
    info!("ship-mmo-backend stopped cleanly");
    Ok(())
}

/// Adds permissive CORS headers for browser clients (including `file://` and local dev servers).
async fn cors_middleware(req: Request, next: Next) -> Response {
    let mut response = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };

    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, PATCH, DELETE, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type, Authorization"),
    );
    response
}

/// Placeholder root handler proving that the HTTP server responds.
///
/// Real endpoints (authentication, ships, WebSocket) are added in later tasks.
async fn root_handler() -> &'static str {
    "ship-mmo-backend is running"
}

/// Response body of `GET /health`.
#[derive(Serialize)]
struct HealthResponse {
    /// `"ok"` when the database answered, otherwise `"unavailable"`.
    status: &'static str,
}

/// Database health check (P014).
///
/// Runs `SELECT 1` through the pool (see `db::check_database`). Returns
/// `200 {"status":"ok"}` when PostgreSQL is reachable and
/// `503 {"status":"unavailable"}` when it is not. The response never
/// contains connection details or error text.
async fn health_handler(State(pool): State<PgPool>) -> (StatusCode, Json<HealthResponse>) {
    if db::check_database(&pool).await {
        (StatusCode::OK, Json(HealthResponse { status: "ok" }))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "unavailable",
            }),
        )
    }
}

/// Waits for Ctrl+C and then lets the server shut down gracefully.
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install Ctrl+C handler");
    info!("shutdown signal received, shutting down gracefully");
}
