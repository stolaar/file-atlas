use tauri::{State, Window};
use sqlx::{Pool, Sqlite};
use crate::connectors::LocalConnector;
use crate::indexing;
use crate::error::Result;

#[tauri::command]
pub async fn start_indexing(
    pool: State<'_, Pool<Sqlite>>,
    storage_unit_id: i64,
    window: Window,
) -> Result<()> {
    let connector = Box::new(LocalConnector::new());
    let pool = pool.inner().clone();

    println!("start indexing using connect ");

    tokio::spawn(async move {
        if let Err(e) = indexing::index_storage_unit(&pool, storage_unit_id, connector, window).await {
            eprintln!("Indexing error: {}", e);
        }
    });

    Ok(())
}
