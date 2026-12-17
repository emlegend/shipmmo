//! Authentication middleware / Axum extractor (P030).

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use sqlx::PgPool;

use super::{
    models::{AuthError, AuthenticatedUser},
    service::validate_session,
};

/// Extracts a Bearer token from the `Authorization` header.
pub fn extract_bearer_token(header_value: &str) -> Option<&str> {
    let token = header_value.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

#[async_trait]
impl FromRequestParts<PgPool> for AuthenticatedUser {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &PgPool,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(AuthError::Unauthorized)?;

        let token = extract_bearer_token(auth_header).ok_or(AuthError::Unauthorized)?;
        validate_session(state, token).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_bearer_token_parses_valid_header() {
        assert_eq!(extract_bearer_token("Bearer abc-123"), Some("abc-123"));
        assert_eq!(extract_bearer_token("Bearer   abc-123  "), Some("abc-123"));
    }

    #[test]
    fn extract_bearer_token_rejects_invalid_headers() {
        assert_eq!(extract_bearer_token("Basic abc-123"), None);
        assert_eq!(extract_bearer_token("Bearer "), None);
        assert_eq!(extract_bearer_token("Bearer"), None);
        assert_eq!(extract_bearer_token(""), None);
    }
}
