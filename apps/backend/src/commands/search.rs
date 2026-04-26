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
) -> Result<Vec<SearchResult>> {
    files::get_recent_files(&pool, limit.unwrap_or(20)).await
}

#[tauri::command]
pub async fn get_folder_children(
    pool: State<'_, Pool<Sqlite>>,
    file_id: i64,
) -> Result<Vec<SearchResult>> {
    files::get_folder_children(&pool, file_id).await
}
