use sqlx::{Pool, Sqlite};
use chrono::Utc;
use crate::db::models::{StorageUnit, CreateStorageUnit, UpdateStorageUnit, ExcludedPath, CreateExcludedPath};
use crate::error::{Result, AppError};

pub async fn list_storage_units(pool: &Pool<Sqlite>) -> Result<Vec<StorageUnit>> {
    let units = sqlx::query_as::<_, StorageUnit>(
        "SELECT * FROM storage_units ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(units)
}

pub async fn get_storage_unit(pool: &Pool<Sqlite>, id: i64) -> Result<StorageUnit> {
    let unit = sqlx::query_as::<_, StorageUnit>(
        "SELECT * FROM storage_units WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::StorageUnitNotFound(id))?;

    Ok(unit)
}

pub async fn create_storage_unit(
    pool: &Pool<Sqlite>,
    data: CreateStorageUnit,
) -> Result<StorageUnit> {
    let config = data.config
        .map(|c| serde_json::to_string(&c))
        .transpose()?
        .unwrap_or_else(|| "{}".to_string());

    let id = sqlx::query(
        "INSERT INTO storage_units (name, connector_type, root_path, config, watcher_enabled) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&data.name)
    .bind(&data.connector_type)
    .bind(&data.root_path)
    .bind(&config)
    .bind(true)
    .execute(pool)
    .await?
    .last_insert_rowid();

    get_storage_unit(pool, id).await
}

pub async fn update_storage_unit(
    pool: &Pool<Sqlite>,
    id: i64,
    data: UpdateStorageUnit,
) -> Result<StorageUnit> {
    let mut updates = Vec::new();
    let mut params: Vec<String> = Vec::new();

    if let Some(name) = &data.name {
        updates.push("name = ?");
        params.push(name.clone());
    }

    if let Some(root_path) = &data.root_path {
        updates.push("root_path = ?");
        params.push(root_path.clone());
    }

    if let Some(config) = &data.config {
        updates.push("config = ?");
        let config_str = serde_json::to_string(config)?;
        params.push(config_str);
    }

    if updates.is_empty() {
        return get_storage_unit(pool, id).await;
    }

    updates.push("updated_at = ?");
    let now = Utc::now().to_rfc3339();
    params.push(now);

    let query_str = format!(
        "UPDATE storage_units SET {} WHERE id = ?",
        updates.join(", ")
    );

    let mut query = sqlx::query(&query_str);
    for param in params {
        query = query.bind(param);
    }
    query = query.bind(id);

    query.execute(pool).await?;

    get_storage_unit(pool, id).await
}

pub async fn delete_storage_unit(pool: &Pool<Sqlite>, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM storage_units WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn update_last_indexed(pool: &Pool<Sqlite>, id: i64) -> Result<()> {
    sqlx::query("UPDATE storage_units SET last_indexed_at = ? WHERE id = ?")
        .bind(Utc::now())
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_excluded_paths(pool: &Pool<Sqlite>, storage_unit_id: i64) -> Result<Vec<ExcludedPath>> {
    let paths = sqlx::query_as::<_, ExcludedPath>(
        "SELECT * FROM excluded_paths WHERE storage_unit_id = ?"
    )
    .bind(storage_unit_id)
    .fetch_all(pool)
    .await?;

    Ok(paths)
}

pub async fn add_excluded_path(
    pool: &Pool<Sqlite>,
    data: CreateExcludedPath,
) -> Result<ExcludedPath> {
    let id = sqlx::query(
        "INSERT INTO excluded_paths (storage_unit_id, path_pattern) VALUES (?, ?)"
    )
    .bind(data.storage_unit_id)
    .bind(&data.path_pattern)
    .execute(pool)
    .await?
    .last_insert_rowid();

    let path = sqlx::query_as::<_, ExcludedPath>(
        "SELECT * FROM excluded_paths WHERE id = ?"
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(path)
}

pub async fn remove_excluded_path(pool: &Pool<Sqlite>, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM excluded_paths WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}
