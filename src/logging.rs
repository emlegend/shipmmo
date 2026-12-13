//! Structured logging initialization (tracing).
//!
//! Log output is controlled by the `RUST_LOG` environment variable, for
//! example `RUST_LOG=debug` or `RUST_LOG=ship_mmo_backend=debug,sqlx=warn`.
//! When `RUST_LOG` is unset, empty, or invalid, the default filter
//! [`DEFAULT_LOG_FILTER`] (`info`) is used, so startup always produces log
//! output and an invalid value never prevents the server from starting.

use std::env;

use tracing_subscriber::{fmt, EnvFilter};

/// Log filter used when `RUST_LOG` is unset, empty, or invalid.
pub const DEFAULT_LOG_FILTER: &str = "info";

/// Initializes the global tracing subscriber.
///
/// This must be called once, as early as possible in `main`, before any
/// code that logs. Calling it more than once has no effect after the first
/// successful initialization. A local `.env` file, when present, is loaded
/// first so that `RUST_LOG` can also be configured there; a missing `.env`
/// file is not an error, matching the configuration loading in `config`.
pub fn init_tracing() {
    // Load a local .env file when present so RUST_LOG can be set there too.
    // Real environment variables take precedence because dotenvy does not
    // overwrite existing values, and Config::from_env loading it again is
    // harmless.
    let _ = dotenvy::dotenv();

    let filter = filter_from_value(env::var("RUST_LOG").ok().as_deref());
    let _ = fmt().with_env_filter(filter).try_init();
}

/// Builds a log filter from a `RUST_LOG` value.
///
/// Unset, empty, or invalid values fall back to [`DEFAULT_LOG_FILTER`].
fn filter_from_value(value: Option<&str>) -> EnvFilter {
    match value {
        Some(value) if !value.trim().is_empty() => {
            EnvFilter::try_new(value).unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER))
        }
        _ => EnvFilter::new(DEFAULT_LOG_FILTER),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_or_empty_value_uses_default_filter() {
        assert_eq!(filter_from_value(None).to_string(), DEFAULT_LOG_FILTER);
        assert_eq!(filter_from_value(Some("")).to_string(), DEFAULT_LOG_FILTER);
        assert_eq!(
            filter_from_value(Some("   ")).to_string(),
            DEFAULT_LOG_FILTER
        );
    }

    #[test]
    fn valid_value_is_used_as_filter() {
        assert_eq!(filter_from_value(Some("debug")).to_string(), "debug");
    }

    #[test]
    fn invalid_value_falls_back_to_default_filter() {
        // `=` without a target or directive is not a valid filter.
        assert_eq!(
            filter_from_value(Some("=debug")).to_string(),
            DEFAULT_LOG_FILTER
        );
    }
}
