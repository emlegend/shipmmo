//! Authentication business logic (P024, P027, P029, P031).

use chrono::{Duration, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use super::{
    models::{
        AuthError, AuthenticatedUser, LoginRequest, LoginResponse, RegisterRequest,
        RegisterResponse,
    },
    password::{hash_password, verify_password},
};

/// Minimum allowed password length.
const MIN_PASSWORD_LENGTH: usize = 8;

/// Default session lifetime in days.
const SESSION_TTL_DAYS: i64 = 7;

/// Normalizes and validates an email address.
fn normalize_email(raw: &str) -> Result<String, AuthError> {
    let trimmed = raw.trim().to_lowercase();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(AuthError::InvalidEmail);
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return Err(AuthError::InvalidEmail);
    }
    Ok(trimmed)
}

/// Registers a new user account (P024).
///
/// Validates the email and password, hashes the password with Argon2,
/// and inserts the user into PostgreSQL. Duplicate emails return
/// [`AuthError::EmailAlreadyExists`].
pub async fn register_user(
    pool: &PgPool,
    req: RegisterRequest,
) -> Result<RegisterResponse, AuthError> {
    let email = normalize_email(&req.email)?;
    if req.password.len() < MIN_PASSWORD_LENGTH {
        return Err(AuthError::WeakPassword);
    }

    let password_hash = hash_password(&req.password)?;

    let result =
        sqlx::query("INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id, email")
            .bind(&email)
            .bind(&password_hash)
            .fetch_one(pool)
            .await;

    match result {
        Ok(row) => {
            let id: Uuid = row.try_get("id")?;
            let email: String = row.try_get("email")?;
            let default_name = email.split('@').next().unwrap_or("Captain");
            sqlx::query("INSERT INTO player_profiles (user_id, name) VALUES ($1, $2)")
                .bind(id)
                .bind(default_name)
                .execute(pool)
                .await?;
            Ok(RegisterResponse { id, email })
        }
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(AuthError::EmailAlreadyExists)
        }
        Err(err) => Err(AuthError::Database(err)),
    }
}

/// Authenticates a user and creates a new session (P027, P029).
pub async fn login_user(pool: &PgPool, req: LoginRequest) -> Result<LoginResponse, AuthError> {
    let email = normalize_email(&req.email).map_err(|_| AuthError::InvalidCredentials)?;

    let row = sqlx::query("SELECT id, password_hash FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    let user_id: Uuid = row.try_get("id")?;
    let password_hash: String = row.try_get("password_hash")?;

    let valid = verify_password(&req.password, &password_hash)?;
    if !valid {
        return Err(AuthError::InvalidCredentials);
    }

    create_session(pool, user_id).await
}

/// Generates a unique session token and stores it in `sessions` (P029).
pub async fn create_session(pool: &PgPool, user_id: Uuid) -> Result<LoginResponse, AuthError> {
    let token = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::days(SESSION_TTL_DAYS);

    sqlx::query("INSERT INTO sessions (user_id, token, expires_at) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(&token)
        .bind(expires_at)
        .execute(pool)
        .await?;

    Ok(LoginResponse { token, expires_at })
}

/// Validates a session token against active, non-expired rows in `sessions` (P030).
pub async fn validate_session(pool: &PgPool, token: &str) -> Result<AuthenticatedUser, AuthError> {
    let row = sqlx::query("SELECT user_id FROM sessions WHERE token = $1 AND expires_at > now()")
        .bind(token)
        .fetch_optional(pool)
        .await?
        .ok_or(AuthError::Unauthorized)?;

    let user_id: Uuid = row.try_get("user_id")?;
    Ok(AuthenticatedUser {
        user_id,
        session_token: token.to_string(),
    })
}

/// Invalidates a session token on logout (P031).
pub async fn logout_user(pool: &PgPool, token: &str) -> Result<(), AuthError> {
    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_email_trims_and_lowercases() {
        assert_eq!(
            normalize_email("  Captain@Example.COM ").unwrap(),
            "captain@example.com"
        );
    }

    #[test]
    fn normalize_email_rejects_invalid_addresses() {
        assert!(matches!(normalize_email(""), Err(AuthError::InvalidEmail)));
        assert!(matches!(
            normalize_email("not-an-email"),
            Err(AuthError::InvalidEmail)
        ));
        assert!(matches!(
            normalize_email("@example.com"),
            Err(AuthError::InvalidEmail)
        ));
        assert!(matches!(
            normalize_email("user@localhost"),
            Err(AuthError::InvalidEmail)
        ));
    }
}
