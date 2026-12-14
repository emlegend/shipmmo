//! PostgreSQL connection pool (P013) and database health check query (P014).
//!
//! This module owns all SQLx pool setup. HTTP handlers never build pools or
//! connection URLs themselves; they receive a [`sqlx::PgPool`] through Axum
//! state, and database queries live here (or in later repository modules),
//! separated from HTTP handlers as required by the architecture rules.
//!
//! Memory and disk use stay small (see `AGENT.md`, Resource Efficiency
//! Rules): the pool is capped at [`MAX_CONNECTIONS`] connections with short
//! idle/acquire timeouts, and no extra infrastructure is started by this
//! module — it only connects to the PostgreSQL instance described by
//! [`PgConfig`] (P012, P021).

use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::PgPool;
use thiserror::Error;

use crate::pg_config::PgConfig;

/// Maximum number of pooled connections.
///
/// Bounded on purpose: the MVP serves about 100 concurrent players whose
/// database access is mostly the periodic persistence snapshots, so a small
/// pool is enough and keeps memory use low. Raise this only after measuring.
pub const MAX_CONNECTIONS: u32 = 5;

/// How long to wait for a free pooled connection before failing.
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

/// How long an idle connection is kept before it is closed.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

/// Errors that can occur while creating the database connection pool.
#[derive(Debug, Error)]
pub enum DbError {
    /// Creating the pool (or the initial connection) failed.
    ///
    /// The message deliberately does not include the connection URL, host,
    /// or credentials: those are internal details and must never reach
    /// logs at error level or HTTP responses. The underlying `sqlx` error
    /// is still available as the source for local debugging.
    #[error("failed to create PostgreSQL connection pool")]
    CreatePool {
        /// Why pool creation failed.
        #[source]
        source: sqlx::Error,
    },
}

/// Result type alias using [`DbError`].
pub type Result<T> = std::result::Result<T, DbError>;

/// Builds the pool options with this project's bounded settings.
///
/// Kept separate from [`create_pool`] so the settings can be unit-tested
/// without a running database.
pub fn pool_options() -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .idle_timeout(Some(IDLE_TIMEOUT))
}

/// Creates a PostgreSQL connection pool from the given configuration.
///
/// If PostgreSQL is not reachable, this returns [`DbError::CreatePool`]
/// and startup fails visibly instead of running without a database.
pub async fn create_pool(config: &PgConfig) -> Result<PgPool> {
    let url = config.connection_url();
    let options: PgConnectOptions = url
        .parse()
        .map_err(|source| DbError::CreatePool { source })?;

    pool_options()
        .connect_with(options)
        .await
        .map_err(|source| DbError::CreatePool { source })
}

/// Runs a trivial `SELECT 1` query to check that the database is reachable
/// through the pool (P014).
///
/// Returns `true` when the query succeeds, `false` when it fails. The
/// concrete error is logged server-side only; callers turn the boolean
/// into an HTTP response without leaking database details.
pub async fn check_database(pool: &PgPool) -> bool {
    match sqlx::query("SELECT 1").execute(pool).await {
        Ok(_) => true,
        Err(err) => {
            tracing::error!("database health check query failed: {err}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_options_use_bounded_settings() {
        let options = pool_options();
        // PgPoolOptions does not expose getters, so this test pins the
        // constant values the options are built from. If the constants
        // change, update this test deliberately.
        assert_eq!(MAX_CONNECTIONS, 5);
        assert_eq!(ACQUIRE_TIMEOUT, Duration::from_secs(5));
        assert_eq!(IDLE_TIMEOUT, Duration::from_secs(30));
        let _ = options;
    }

    #[test]
    fn create_pool_error_does_not_include_connection_details() {
        let err = DbError::CreatePool {
            source: sqlx::Error::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid database URL",
            )),
        };
        assert_eq!(
            err.to_string(),
            "failed to create PostgreSQL connection pool"
        );
        assert!(!err.to_string().contains("postgres://"));
    }
}
