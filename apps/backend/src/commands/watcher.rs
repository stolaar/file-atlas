use crate::watcher::types::{WatcherStatus, WatcherStatusType};
use crate::watcher::WatcherManager;
use sqlx::{Pool, Sqlite};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[tauri::command]
pub async fn toggle_file_watcher(
    pool: State<'_, Pool<Sqlite>>,
    manager: State<'_, Arc<RwLock<WatcherManager>>>,
    storage_unit_id: i64,
    enabled: bool,
) -> Result<(), String> {
    sqlx::query("UPDATE storage_units SET watcher_enabled = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(enabled)
        .bind(storage_unit_id)
        .execute(pool.inner())
        .await
        .map_err(|e| e.to_string())?;

    let mut manager = manager.write().await;

    if enabled {
        manager.start_watcher(storage_unit_id)
            .await
            .map_err(|e| e.to_string())?;
    } else {
        manager.stop_watcher(storage_unit_id)
            .await
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn check_storage_availability(
    manager: State<'_, Arc<RwLock<WatcherManager>>>,
    storage_unit_id: i64,
) -> Result<bool, String> {
    let manager = manager.read().await;
    manager.check_availability(storage_unit_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_watcher_status(
    manager: State<'_, Arc<RwLock<WatcherManager>>>,
    storage_unit_id: i64,
) -> Result<WatcherStatus, String> {
    let manager = manager.read().await;
    Ok(manager.get_watcher_status(storage_unit_id))
}
