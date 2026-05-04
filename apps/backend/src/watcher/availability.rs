use anyhow::Result;
use chrono::Utc;
use sqlx::{Pool, Sqlite};
use std::path::Path;

pub async fn check_local_availability(root_path: &str) -> Result<bool> {
    let path = Path::new(root_path);
    Ok(path.exists() && path.is_dir())
}

pub async fn check_gdrive_availability(_access_token: &str, _folder_id: &str) -> Result<bool> {
    Ok(true)
}

pub async fn update_availability_status(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    is_available: bool,
    error: Option<String>,
) -> Result<()> {
    let now = Utc::now();

    sqlx::query(
        "UPDATE storage_units
         SET is_available = ?, availability_error = ?, last_checked_at = ?, updated_at = ?
         WHERE id = ?"
    )
    .bind(is_available)
    .bind(error)
    .bind(now)
    .bind(now)
    .bind(storage_unit_id)
    .execute(pool)
    .await?;

    Ok(())
}
