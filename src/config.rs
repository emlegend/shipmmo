//! Application configuration.
//!
//! Configuration is read from environment variables at startup. If a local
//! `.env` file exists in the working directory, its values are loaded first
//! (see `.env.example` for the available variables). Variables that are not
//! set, or are empty, fall back to the defaults defined in this module.
//!
//! The defaults preserve the behavior from P004, where the server was bound
//! to `127.0.0.1:3000`. PostgreSQL connection details are managed by
//! [`PgConfig`] (`src/pg_config.rs`, P012); the `DATABASE_URL` here is kept
//! for compatibility and is not connected yet (the connection is P013).
//!
//! Invalid `HOST`/`PORT` values are reported as [`ConfigError`] (defined in
//! the `error` module, P006).

use std::env;
use std::net::{IpAddr, SocketAddr};

use crate::error::ConfigError;
use crate::pg_config::PgConfig;

/// Default host the server binds to when `HOST` is not set.
pub const DEFAULT_HOST: &str = "127.0.0.1";

/// Default port the server binds to when `PORT` is not set.
pub const DEFAULT_PORT: u16 = 3000;

/// Default database URL when `DATABASE_URL` is not set.
///
/// This is a local-development placeholder matching the PostgreSQL setup
/// introduced later (P021). It is not a secret and must be overridden
/// outside local development.
pub const DEFAULT_DATABASE_URL: &str = "postgres://postgres:postgres@localhost:5432/ship_mmo";

/// Runtime configuration for the backend.
///
/// Values are loaded once at startup by [`Config::from_env`] and then passed
/// to the parts of the application that need them.
#[derive(Debug, Clone)]
pub struct Config {
    /// Address the HTTP server binds to, built from `HOST` and `PORT`.
    pub bind_addr: SocketAddr,
    /// PostgreSQL connection URL from `DATABASE_URL`.
    pub database_url: String,
    /// PostgreSQL connection parameters read from the `PG*` variables (P012).
    pub pg: PgConfig,
}

impl Config {
    /// Loads the configuration from environment variables.
    ///
    /// Supported variables:
    ///
    /// - `HOST`: IP address to bind to (default: [`DEFAULT_HOST`]).
    /// - `PORT`: Port to bind to (default: [`DEFAULT_PORT`]).
    /// - `DATABASE_URL`: PostgreSQL URL (default: [`DEFAULT_DATABASE_URL`]).
    /// - `PGHOST`, `PGPORT`, `PGDATABASE`, `PGUSER`, `PGPASSWORD`:
    ///   PostgreSQL connection parameters (see [`PgConfig::from_env`]).
    ///
    /// A local `.env` file in the working directory is loaded first when it
    /// exists; a missing `.env` file is not an error. Variables that are set
    /// but empty are treated as unset.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidHost`] if `HOST` is not a valid IP
    /// address, [`ConfigError::InvalidPort`] if `PORT` is not a valid port
    /// number (0-65535), or the corresponding `PgConfig` errors.
    pub fn from_env() -> Result<Self, ConfigError> {
        // Load a local .env file when present. Real environment variables
        // take precedence because dotenvy does not overwrite existing values.
        let _ = dotenvy::dotenv();

        let host_value = env_or_default("HOST", DEFAULT_HOST);
        let port_value = env_or_default("PORT", &DEFAULT_PORT.to_string());
        let database_url = env_or_default("DATABASE_URL", DEFAULT_DATABASE_URL);

        let host = parse_host(&host_value)?;
        let port = parse_port(&port_value)?;
        let pg = PgConfig::from_env()?;

        Ok(Self {
            bind_addr: SocketAddr::new(host, port),
            database_url,
            pg,
        })
    }
}

/// Returns the value of the environment variable `name`, or `default` when
/// the variable is unset or empty.
fn env_or_default(name: &str, default: &str) -> String {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => value,
        _ => default.to_string(),
    }
}

/// Parses a `HOST` value into an IP address.
fn parse_host(value: &str) -> Result<IpAddr, ConfigError> {
    value
        .trim()
        .parse::<IpAddr>()
        .map_err(|source| ConfigError::InvalidHost {
            value: value.to_string(),
            source,
        })
}

/// Parses a `PORT` value into a port number.
fn parse_port(value: &str) -> Result<u16, ConfigError> {
    value
        .trim()
        .parse::<u16>()
        .map_err(|source| ConfigError::InvalidPort {
            value: value.to_string(),
            source,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_host_accepts_ipv4_addresses() {
        assert_eq!(
            parse_host("127.0.0.1").expect("valid IPv4 address"),
            "127.0.0.1".parse::<IpAddr>().expect("literal parses")
        );
        assert_eq!(
            parse_host("0.0.0.0").expect("valid IPv4 address"),
            "0.0.0.0".parse::<IpAddr>().expect("literal parses")
        );
    }

    #[test]
    fn parse_host_rejects_invalid_values() {
        assert!(parse_host("not-an-ip").is_err());
        assert!(parse_host("").is_err());
    }

    #[test]
    fn parse_port_accepts_valid_ports() {
        assert_eq!(parse_port("3000").expect("valid port"), 3000);
        assert_eq!(parse_port("8080").expect("valid port"), 8080);
    }

    #[test]
    fn parse_port_rejects_invalid_values() {
        assert!(parse_port("abc").is_err());
        assert!(parse_port("99999").is_err());
        assert!(parse_port("-1").is_err());
        assert!(parse_port("").is_err());
    }

    #[test]
    fn defaults_match_previous_hardcoded_bind_address() {
        let host = parse_host(DEFAULT_HOST).expect("default host parses");
        assert_eq!(host, "127.0.0.1".parse::<IpAddr>().expect("literal parses"));
        assert_eq!(DEFAULT_PORT, 3000);
    }
}
