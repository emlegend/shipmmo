//! PostgreSQL connection configuration.
//!
//! `PgConfig` holds the values needed to connect to PostgreSQL: host, port,
//! database name, user, and password. Values are read from the standard
//! PostgreSQL environment variables `PGHOST`, `PGPORT`, `PGDATABASE`,
//! `PGUSER`, and `PGPASSWORD`, with local-development defaults when a
//! variable is unset or empty.
//!
//! The host may be an IP address (`127.0.0.1`) or a hostname
//! (`localhost`, or a Docker Compose service name such as `postgres`).
//! The port must parse as a `u16` (0-65535). Invalid values are reported as
//! [`ConfigError::InvalidPgHost`] / [`ConfigError::InvalidPgPort`] with a
//! clear, user-facing message.

use std::net::IpAddr;

use crate::error::ConfigError;

/// Default PostgreSQL host when `PGHOST` is not set.
pub const DEFAULT_HOST: &str = "127.0.0.1";
/// Default PostgreSQL port when `PGPORT` is not set.
pub const DEFAULT_PORT: u16 = 5432;
/// Default database name when `PGDATABASE` is not set.
pub const DEFAULT_DATABASE: &str = "ship_mmo";
/// Default username when `PGUSER` is not set.
pub const DEFAULT_USER: &str = "postgres";
/// Default password when `PGPASSWORD` is not set (empty for local development).
pub const DEFAULT_PASSWORD: &str = "";

/// PostgreSQL connection parameters (P012).
///
/// Values are loaded once at startup by [`PgConfig::from_env`] and then used
/// to build the SQLx connection pool (P013).
#[derive(Debug, Clone)]
pub struct PgConfig {
    /// Host address or hostname of the PostgreSQL server.
    pub host: String,
    /// Port number on which the PostgreSQL server listens.
    pub port: u16,
    /// Name of the database to connect to.
    pub database: String,
    /// Username for the connection.
    pub user: String,
    /// Password for the connection. Never log this value.
    pub password: String,
}

impl PgConfig {
    /// Creates a configuration with all fields set to their defaults.
    pub fn new() -> Self {
        Self {
            host: DEFAULT_HOST.to_string(),
            port: DEFAULT_PORT,
            database: DEFAULT_DATABASE.to_string(),
            user: DEFAULT_USER.to_string(),
            password: DEFAULT_PASSWORD.to_string(),
        }
    }

    /// Constructs a `PgConfig` from the given fields, validating `host`.
    ///
    /// `port` is already a `u16`, so its range is already 0-65535.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidPgHost`] if `host` is neither a valid
    /// IP address nor a valid hostname.
    pub fn from_parts(
        host: impl Into<String>,
        port: u16,
        database: impl Into<String>,
        user: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<Self, ConfigError> {
        let host = host.into().trim().to_string();
        validate_host(&host)?;
        Ok(Self {
            host,
            port,
            database: database.into(),
            user: user.into(),
            password: password.into(),
        })
    }

    /// Loads the PostgreSQL configuration from environment variables.
    ///
    /// Reads `PGHOST`, `PGPORT`, `PGDATABASE`, `PGUSER`, and `PGPASSWORD`.
    /// Empty values are treated as unset and fall back to the defaults
    /// defined above.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidPgHost`] if `PGHOST` is not a valid IP
    /// address or hostname, or [`ConfigError::InvalidPgPort`] if `PGPORT`
    /// is not a valid port number (0-65535).
    pub fn from_env() -> Result<Self, ConfigError> {
        let host_value = env_or_default("PGHOST", DEFAULT_HOST);
        let port_value = env_or_default("PGPORT", &DEFAULT_PORT.to_string());
        let database_value = env_or_default("PGDATABASE", DEFAULT_DATABASE);
        let user_value = env_or_default("PGUSER", DEFAULT_USER);
        let password_value = env_or_default("PGPASSWORD", DEFAULT_PASSWORD);

        let port: u16 = parse_port(&port_value)?;

        Self::from_parts(host_value, port, database_value, user_value, password_value)
    }

    /// Returns the PostgreSQL connection URL built from these values.
    ///
    /// Format: `postgres://user:password@host:port/database`. The user and
    /// password are percent-encoded so values containing reserved characters
    /// (such as `@` or `:`) do not break the URL. The database name is used
    /// as-is, matching the values accepted elsewhere in this project.
    ///
    /// SECURITY: the returned URL contains the password. Never log it; pass
    /// it only to the database pool builder (P013).
    pub fn connection_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            percent_encode_userinfo(&self.user),
            percent_encode_userinfo(&self.password),
            self.host,
            self.port,
            self.database
        )
    }
}

impl Default for PgConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Validates a PostgreSQL host value: a valid IP address, or a valid
/// hostname (for example `localhost` or a Docker service name).
fn validate_host(value: &str) -> Result<(), ConfigError> {
    if value.trim().parse::<IpAddr>().is_ok() {
        return Ok(());
    }
    if is_valid_hostname(value) {
        return Ok(());
    }
    Err(ConfigError::InvalidPgHost {
        value: value.to_string(),
        reason: "expected an IP address or a hostname (for example 127.0.0.1 or localhost)"
            .to_string(),
    })
}

/// Returns `true` when `value` is a syntactically valid hostname:
/// dot-separated labels of letters, digits, and hyphens, each label
/// 1-63 characters and not starting or ending with a hyphen, total
/// length at most 253 characters. A single label (`localhost`,
/// `postgres`) is valid.
fn is_valid_hostname(value: &str) -> bool {
    if value.is_empty() || value.len() > 253 {
        return false;
    }
    value.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// Parses a `PGPORT` value into a port number.
fn parse_port(value: &str) -> Result<u16, ConfigError> {
    value
        .trim()
        .parse::<u16>()
        .map_err(|source| ConfigError::InvalidPgPort {
            value: value.to_string(),
            source,
        })
}

/// Percent-encodes a URL userinfo component (user or password).
///
/// Unreserved characters (`A-Z a-z 0-9 - . _ ~`) are kept as-is; every
/// other byte is encoded as `%XX`. This prevents passwords containing
/// `@`, `:`, `/`, or similar characters from corrupting the URL.
fn percent_encode_userinfo(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{:02X}", byte));
            }
        }
    }
    out
}

/// Returns the value of the environment variable `name`, or `default` when
/// the variable is unset or empty.
fn env_or_default(name: &str, default: &str) -> String {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => value,
        _ => default.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_defaults() {
        let pc = PgConfig::new();
        assert_eq!(pc.host, "127.0.0.1");
        assert_eq!(pc.port, 5432);
        assert_eq!(pc.database, "ship_mmo");
        assert_eq!(pc.user, "postgres");
        assert_eq!(pc.password, "");
    }

    #[test]
    fn from_parts_constructs_correct_values() {
        let pc = PgConfig::from_parts("192.168.1.100", 5432, "mydb", "myuser", "mypass")
            .expect("valid host");
        assert_eq!(pc.host, "192.168.1.100");
        assert_eq!(pc.port, 5432);
        assert_eq!(pc.database, "mydb");
        assert_eq!(pc.user, "myuser");
        assert_eq!(pc.password, "mypass");
    }

    #[test]
    fn from_parts_accepts_hostnames() {
        for host in ["localhost", "postgres", "db.internal"] {
            let pc =
                PgConfig::from_parts(host, 5432, "mydb", "myuser", "").expect("valid hostname");
            assert_eq!(pc.host, host);
        }
    }

    #[test]
    fn from_parts_rejects_invalid_hosts() {
        for host in ["", "not a host", "-bad-", "bad..dots", "under_score"] {
            let res = PgConfig::from_parts(host, 5432, "mydb", "myuser", "");
            assert!(
                matches!(res, Err(ConfigError::InvalidPgHost { .. })),
                "host '{host}' must be rejected"
            );
        }
    }

    #[test]
    fn from_env_reads_environment_with_defaults() {
        // With no PG* variables set, defaults must be used.
        // Note: if the developer's environment has PG* variables set,
        // this test may fail; run in isolation to be safe.
        let pc = PgConfig::from_env().expect("defaults should parse");
        assert_eq!(pc.host, DEFAULT_HOST);
        assert_eq!(pc.port, DEFAULT_PORT);
        assert_eq!(pc.database, DEFAULT_DATABASE);
        assert_eq!(pc.user, DEFAULT_USER);
        assert_eq!(pc.password, DEFAULT_PASSWORD);
    }

    #[test]
    fn connection_url_uses_all_parts() {
        let pc = PgConfig::from_parts("127.0.0.1", 5432, "ship_mmo", "postgres", "secret")
            .expect("valid host");
        assert_eq!(
            pc.connection_url(),
            "postgres://postgres:secret@127.0.0.1:5432/ship_mmo"
        );
    }

    #[test]
    fn connection_url_percent_encodes_password_and_user() {
        let pc = PgConfig::from_parts("localhost", 5433, "ship_mmo", "user@corp", "p@ss:word/")
            .expect("valid host");
        let url = pc.connection_url();
        assert!(
            url.starts_with("postgres://user%40corp:p%40ss%3Aword%2F@localhost:5433/ship_mmo"),
            "unexpected URL: {url}"
        );
        // The raw password must not appear unencoded in the URL.
        assert!(!url.contains("p@ss"));
    }
}
