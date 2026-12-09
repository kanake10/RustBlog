use chrono::{Duration, Utc};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{
    models::user::{CurrentUser, User},
    utils::password::{hash_password, verify_password},
};

#[derive(Clone)]
pub struct AuthService {
    db: PgPool,
}

impl AuthService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn register(
        &self,
        username: String,
        email: Option<String>,
        password: String,
    ) -> Result<User, sqlx::Error> {
        let password_hash =
            hash_password(&password).map_err(|e| sqlx::Error::Protocol(e.to_string()))?;

        sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (username, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
        )
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .fetch_one(&self.db)
        .await
    }

    pub async fn login(
        &self,
        identifier: &str,
        password: &str,
    ) -> Result<Option<(User, String)>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT *
            FROM users
            WHERE LOWER(username) = LOWER($1)
               OR LOWER(email) = LOWER($1)
            LIMIT 1
            "#,
        )
        .bind(identifier)
        .fetch_optional(&self.db)
        .await?;

        let Some(user) = user else {
            return Ok(None);
        };

        if !verify_password(password, &user.password_hash).unwrap_or(false) {
            return Ok(None);
        }

        // Remove expired sessions while we're here.
        sqlx::query("DELETE FROM sessions WHERE expires_at <= NOW()")
            .execute(&self.db)
            .await?;

        // Generate a random 256-bit token.
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);

        let token = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();

        let token_hash = Self::hash_token(&token);
        let expires_at = Utc::now() + Duration::days(7);

        sqlx::query(
            r#"
            INSERT INTO sessions (user_id, token_hash, expires_at)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(user.id)
        .bind(token_hash)
        .bind(expires_at)
        .execute(&self.db)
        .await?;

        Ok(Some((user, token)))
    }

    pub async fn validate_session(&self, token: &str) -> Result<Option<CurrentUser>, sqlx::Error> {
        let token_hash = Self::hash_token(token);

        sqlx::query_as::<_, CurrentUser>(
            r#"
            SELECT
                users.id,
                users.username,
                users.role
            FROM users
            INNER JOIN sessions
                ON sessions.user_id = users.id
            WHERE sessions.token_hash = $1
              AND sessions.expires_at > NOW()
            "#,
        )
        .bind(token_hash)
        .fetch_optional(&self.db)
        .await
    }

    pub async fn logout(&self, token: &str) -> Result<(), sqlx::Error> {
        let token_hash = Self::hash_token(token);

        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute(&self.db)
            .await?;

        Ok(())
    }

    pub async fn logout_all(&self, user_id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.db)
            .await?;

        Ok(())
    }

    fn hash_token(token: &str) -> String {
        let digest = Sha256::digest(token.as_bytes());

        digest.iter().map(|b| format!("{b:02x}")).collect()
    }
}
