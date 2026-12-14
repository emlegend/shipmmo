//! Application error types.
//!
//! This module follows the convention from `AGENT.md`: module-level errors
//! are defined with `thiserror` so their messages and causes stay explicit,
//! and one top-level [`AppError`] aggregates them for startup code and HTTP
//! handlers.
//!
//! Currently the errors needed at startup exist: configuration errors
//! (from `config` and `pg_config`, P005/P012), database pool errors
//! (from `db`, P013), and I/O errors from binding or serving the HTTP
//! server (P004). Authentication and gameplay error variants are added by
//! their own later tasks.

use std::io;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use crate::db::DbError;

/// Errors that can occur while loading configuration from the environment.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// The `HOST` value is not a valid IP address.
    #[error("invalid HOST value '{value}': expected an IP address")]
    InvalidHost {
        /// The invalid value read from the environment.
        value: String,
        /// Why the value could not be parsed.
        #[source]
        source: std::net::AddrParseError,
    },

    /// The `PORT` value is not a valid port number.
    #[error("invalid PORT value '{value}': expected a number between 0 and 65535")]
    InvalidPort {
        /// The invalid value read from the environment.
        value: String,
        /// Why the value could not be parsed.
        #[source]
        source: std::num::ParseIntError,
    },

    /// The `PGHOST` value is neither a valid IP address nor a valid hostname.
    #[error("invalid PGHOST value '{value}': {reason}")]
    InvalidPgHost {
        /// The invalid value read from the environment.
        value: String,
        /// Why the value was rejected.
        reason: String,
    },

    /// The `PGPORT` value is not a valid port number.
    #[error("invalid PGPORT value '{value}': expected a number between 0 and 65535")]
    InvalidPgPort {
        /// The invalid value read from the environment.
        value: String,
        /// Why the value could not be parsed.
        #[source]
        source: std::num::ParseIntError,
    },
}

/// Top-level application error returned by startup code and HTTP handlers.
///
/// The `#[from]` attributes let callers use `?` directly: a [`ConfigError`],
/// a [`DbError`], or an [`io::Error`] converts into an `AppError`
/// automatically.
#[derive(Debug, Error)]
pub enum AppError {
    /// Configuration could not be loaded. Fatal at startup.
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Creating the PostgreSQL connection pool failed. Fatal at startup.
    #[error(transparent)]
    Database(#[from] DbError),

    /// An I/O operation (for example binding the server socket) failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
}

/// Result type alias using [`AppError`].
pub type Result<T> = std::result::Result<T, AppError>;

impl AppError {
    /// Returns the HTTP status code for this error.
    ///
    /// All current variants are internal failures, so they map to
    /// `500 Internal Server Error`. Later tasks add variants (for example
    /// validation or not-found errors) with their own status codes.
    pub fn status_code(&self) -> StatusCode {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

impl IntoResponse for AppError {
    /// Converts the error into an HTTP response.
    ///
    /// The full error detail is logged through tracing on the server only;
    /// the client receives a generic message so internal details
    /// (file paths, addresses, parse failures) are never leaked.
    fn into_response(self) -> Response {
        tracing::error!("application error: {self}");
        (self.status_code(), "Internal server error").into_response()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    fn invalid_port() -> ConfigError {
        ConfigError::InvalidPort {
            value: "abc".to_string(),
            source: "abc".parse::<u16>().expect_err("abc is not a valid port"),
        }
    }

    fn invalid_pg_port() -> ConfigError {
        ConfigError::InvalidPgPort {
            value: "abc".to_string(),
            source: "abc"
                .parse::<u16>()
                .expect_err("abc is not a valid pg port"),
        }
    }

    fn invalid_pg_host() -> ConfigError {
        ConfigError::InvalidPgHost {
            value: "not a host".to_string(),
            reason: "expected an IP address or a hostname".to_string(),
        }
    }

    fn create_pool_error() -> DbError {
        DbError::CreatePool {
            source: sqlx::Error::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid database URL",
            )),
        }
    }

    #[test]
    fn config_error_display_keeps_user_facing_message() {
        assert_eq!(
            invalid_port().to_string(),
            "invalid PORT value 'abc': expected a number between 0 and 65535"
        );
    }

    #[test]
    fn config_error_keeps_parse_error_as_source() {
        assert!(invalid_port().source().is_some());
    }

    #[test]
    fn pg_config_error_display_keeps_user_facing_message() {
        assert_eq!(
            invalid_pg_port().to_string(),
            "invalid PGPORT value 'abc': expected a number between 0 and 65535"
        );
    }

    #[test]
    fn pg_config_error_keeps_parse_error_as_source() {
        assert!(invalid_pg_port().source().is_some());
    }

    #[test]
    fn pg_host_error_display_includes_value_and_reason() {
        assert_eq!(
            invalid_pg_host().to_string(),
            "invalid PGHOST value 'not a host': expected an IP address or a hostname"
        );
    }

    #[test]
    fn app_error_wraps_config_error_transparently() {
        let err: AppError = invalid_port().into();
        assert_eq!(
            err.to_string(),
            "invalid PORT value 'abc': expected a number between 0 and 65535"
        );
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn app_error_wraps_pg_config_error_transparently() {
        let err: AppError = invalid_pg_port().into();
        assert_eq!(
            err.to_string(),
            "invalid PGPORT value 'abc': expected a number between 0 and 65535"
        );
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn app_error_wraps_pg_host_error_transparently() {
        let err: AppError = invalid_pg_host().into();
        assert_eq!(
            err.to_string(),
            "invalid PGHOST value 'not a host': expected an IP address or a hostname"
        );
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn app_error_wraps_database_error_transparently() {
        let db_err = create_pool_error();
        assert!(db_err.source().is_some());
        let err: AppError = db_err.into();
        assert_eq!(
            err.to_string(),
            "failed to create PostgreSQL connection pool"
        );
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn app_error_from_io_error_is_internal_server_error() {
        let err: AppError = io::Error::new(io::ErrorKind::AddrInUse, "already in use").into();
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert!(err.to_string().contains("already in use"));
    }
}
