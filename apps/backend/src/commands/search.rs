use tauri::State;
use sqlx::{Pool, Sqlite};
use crate::db::models::{SearchQuery, SearchResult};
use crate::search;
use crate::db::files;
use crate::error::Result;

#[tauri::command]
pub async fn search_files(
    pool: State<'_, Pool<Sqlite>>,
    query: SearchQuery,
) -> Result<Vec<SearchResult>> {
    search::search_files(&pool, query).await
}

#[tauri::command]
pub async fn get_recent_files(
    pool: State<'_, Pool<Sqlite>>,
    limit: Option<i64>,
    cursor: Option<i64>,
    storage_unit_ids: Option<Vec<i64>>,
    file_extensions: Option<Vec<String>>,
) -> Result<Vec<SearchResult>> {
    files::get_recent_files(&pool, limit.unwrap_or(50), cursor, storage_unit_ids, file_extensions).await
}

#[tauri::command]
pub async fn get_folder_children(
    pool: State<'_, Pool<Sqlite>>,
    file_id: i64,
    limit: Option<i64>,
    cursor: Option<i64>,
    file_extensions: Option<Vec<String>>,
) -> Result<Vec<SearchResult>> {
    files::get_folder_children(&pool, file_id, limit.unwrap_or(50), cursor, file_extensions).await
}
