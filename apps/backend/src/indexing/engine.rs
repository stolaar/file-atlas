
use sqlx::{Pool, Sqlite};
use tauri::{Window, Emitter};
use tokio::sync::mpsc;
use crate::connectors::traits::{FileEntry, StorageConnector};
use crate::db::{storage_units, files};
use crate::db::models::IndexingProgress;
use crate::error::Result;

pub async fn index_storage_unit(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    connector: Box<dyn StorageConnector>,
    window: Window,
) -> Result<()> {
    let (tx, mut rx) = mpsc::channel::<FileEntry>(1000);

    let storage_unit = storage_units::get_storage_unit(pool, storage_unit_id).await?;
    let excluded_paths = storage_units::get_excluded_paths(pool, storage_unit_id).await?;

    let exclusion_patterns: Vec<String> = excluded_paths
        .iter()
        .map(|p| p.path_pattern.clone())
        .collect();

    connector.validate().await?;

    files::delete_files_for_storage_unit(pool, storage_unit_id).await?;

    emit_progress(&window, storage_unit_id, 0, 0, "Starting indexing...").await;

    let list_task = tokio::spawn(async move {
        connector.list_files(storage_unit.root_path, &exclusion_patterns, tx).await
    });

    let mut indexed_files = 0i64;
    let mut batch = Vec::with_capacity(100);

    while let Some(file_entry) = rx.recv().await {
        batch.push(file_entry);

        if batch.len() >= 100 {
            files::insert_file_batch(pool, storage_unit_id, &batch).await?;

            indexed_files += batch.len() as i64;

            let current_path = batch.last()
                .map(|f| f.path.clone())
                .unwrap_or_default();

            emit_progress(&window, storage_unit_id, indexed_files, indexed_files, &current_path).await;
            batch.clear();
        }
    }

    if !batch.is_empty() {
        files::insert_file_batch(pool, storage_unit_id, &batch).await?;

        indexed_files += batch.len() as i64;

        let current_path = batch.last()
            .map(|f| f.path.clone())
            .unwrap_or_default();

        emit_progress(&window, storage_unit_id, indexed_files, indexed_files, &current_path).await;
    }

    list_task.await.map_err(|e| crate::error::AppError::Unknown(e.to_string()))??;

    storage_units::update_last_indexed(pool, storage_unit_id).await?;

    emit_progress(&window, storage_unit_id, indexed_files, indexed_files, "Completed").await;

    Ok(())
}

async fn emit_progress(
    window: &Window,
    storage_unit_id: i64,
    total_files: i64,
    indexed_files: i64,
    current_path: &str,
) {
    let progress = IndexingProgress {
        storage_unit_id,
        total_files,
        indexed_files,
        current_path: current_path.to_string(),
    };

    let _ = window.emit("indexing-progress", &progress);
}
