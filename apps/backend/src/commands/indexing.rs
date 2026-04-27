use tauri::{State, Window};
use sqlx::{Pool, Sqlite};
use crate::connectors::create_connector;
use crate::db::storage_units;
use crate::indexing;
use crate::error::Result;

#[tauri::command]
pub async fn start_indexing(
    pool: State<'_, Pool<Sqlite>>,
    storage_unit_id: i64,
    window: Window,
) -> Result<()> {
    let pool_clone = pool.inner().clone();

    let storage_unit = storage_units::get_storage_unit(&pool_clone, storage_unit_id).await?;

    let connector = create_connector(
        &storage_unit.connector_type,
        &storage_unit.config,
        &storage_unit.root_path,
        &pool_clone,
    ).await?;

    tokio::spawn(async move {
        if let Err(e) = indexing::index_storage_unit(&pool_clone, storage_unit_id, connector, window).await {
            eprintln!("Indexing error: {}", e);
        }
    });

    Ok(())
}
