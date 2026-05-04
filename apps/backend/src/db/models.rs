use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StorageUnit {
    pub id: i64,
    pub name: String,
    pub connector_type: String,
    pub root_path: String,
    pub config: String,
    pub last_indexed_at: Option<DateTime<Utc>>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub watcher_enabled: bool,
    pub is_available: bool,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub availability_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStorageUnit {
    pub name: String,
    pub connector_type: String,
    pub root_path: String,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStorageUnit {
    pub name: Option<String>,
    pub root_path: Option<String>,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExcludedPath {
    pub id: i64,
    pub storage_unit_id: i64,
    pub path_pattern: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExcludedPath {
    pub storage_unit_id: i64,
    pub path_pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FileMetadata {
    pub id: i64,
    pub storage_unit_id: i64,
    pub file_path: String,
    pub file_name: String,
    pub file_extension: Option<String>,
    pub size_bytes: i64,
    pub modified_at: DateTime<Utc>,
    pub created_at: Option<DateTime<Utc>>,
    pub is_directory: bool,
    pub permissions: String,
    pub mime_type: Option<String>,
    pub indexed_at: DateTime<Utc>,
    pub parent_file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub storage_unit_ids: Option<Vec<i64>>,
    pub file_extensions: Option<Vec<String>>,
    pub min_size: Option<i64>,
    pub max_size: Option<i64>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub file: FileMetadata,
    pub storage_unit_name: String,
    pub storage_unit_type: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingProgress {
    pub storage_unit_id: i64,
    pub total_files: i64,
    pub indexed_files: i64,
    pub current_path: String,
}
