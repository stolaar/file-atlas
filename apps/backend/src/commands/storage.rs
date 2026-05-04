use tauri::State;
use sqlx::{Pool, Sqlite};
use crate::db::{storage_units, models::{StorageUnit, CreateStorageUnit, UpdateStorageUnit, ExcludedPath, CreateExcludedPath}};
use crate::error::Result;
use crate::watcher::WatcherManager;
use std::sync::Arc;
use tokio::sync::RwLock;

#[tauri::command]
pub async fn list_storage_units(pool: State<'_, Pool<Sqlite>>) -> Result<Vec<StorageUnit>> {
    storage_units::list_storage_units(&pool).await
}

#[tauri::command]
pub async fn create_storage_unit(
    pool: State<'_, Pool<Sqlite>>,
    manager: State<'_, Arc<RwLock<WatcherManager>>>,
    data: CreateStorageUnit,
) -> Result<StorageUnit> {
    let unit = storage_units::create_storage_unit(&pool, data).await?;

    if unit.watcher_enabled && unit.connector_type == "local" {
        let mut mgr = manager.write().await;
        let _ = mgr.start_watcher(unit.id).await;
    }

    Ok(unit)
}

#[tauri::command]
pub async fn update_storage_unit(
    pool: State<'_, Pool<Sqlite>>,
    id: i64,
    data: UpdateStorageUnit,
) -> Result<StorageUnit> {
    storage_units::update_storage_unit(&pool, id, data).await
}

#[tauri::command]
pub async fn delete_storage_unit(
    pool: State<'_, Pool<Sqlite>>,
    manager: State<'_, Arc<RwLock<WatcherManager>>>,
    id: i64,
) -> Result<()> {
    let mut mgr = manager.write().await;
    let _ = mgr.stop_watcher(id).await;

    storage_units::delete_storage_unit(&pool, id).await
}

#[tauri::command]
pub async fn get_excluded_paths(
    pool: State<'_, Pool<Sqlite>>,
    storage_unit_id: i64,
) -> Result<Vec<ExcludedPath>> {
    storage_units::get_excluded_paths(&pool, storage_unit_id).await
}

#[tauri::command]
pub async fn add_excluded_path(
    pool: State<'_, Pool<Sqlite>>,
    storage_unit_id: i64,
    path_pattern: String,
) -> Result<ExcludedPath> {
    let data = CreateExcludedPath {
        storage_unit_id,
        path_pattern,
    };
    storage_units::add_excluded_path(&pool, data).await
}

#[tauri::command]
pub async fn remove_excluded_path(
    pool: State<'_, Pool<Sqlite>>,
    id: i64,
) -> Result<()> {
    storage_units::remove_excluded_path(&pool, id).await
}
