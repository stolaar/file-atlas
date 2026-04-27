use crate::error::{AppError, Result};
use chrono::{Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct GoogleAccount {
    pub id: i64,
    pub email: String,
    pub encrypted_credentials: String,
    pub created_at: String,
    pub updated_at: String,
}

pub async fn list_accounts(pool: &SqlitePool) -> Result<Vec<GoogleAccount>> {
    let accounts = sqlx::query_as::<_, GoogleAccount>(
        "SELECT id, email, encrypted_credentials, created_at, updated_at FROM google_accounts ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    Ok(accounts)
}

pub async fn get_account(pool: &SqlitePool, id: i64) -> Result<GoogleAccount> {
    let account = sqlx::query_as::<_, GoogleAccount>(
        "SELECT id, email, encrypted_credentials, created_at, updated_at FROM google_accounts WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(|_| AppError::NotFound(format!("Google account with id {} not found", id)))?;

    Ok(account)
}

pub async fn create_account(
    pool: &SqlitePool,
    email: &str,
    encrypted_credentials: &str,
) -> Result<i64> {
    let now = Utc::now().to_rfc3339();

    let result = sqlx::query(
        "INSERT INTO google_accounts (email, encrypted_credentials, created_at, updated_at) VALUES (?, ?, ?, ?)",
    )
    .bind(email)
    .bind(encrypted_credentials)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

pub async fn delete_account(pool: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM google_accounts WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn update_credentials(
    pool: &SqlitePool,
    id: i64,
    encrypted_credentials: &str,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE google_accounts SET encrypted_credentials = ?, updated_at = ? WHERE id = ?",
    )
    .bind(encrypted_credentials)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
