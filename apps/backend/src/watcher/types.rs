use crate::db::models::FileMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum WatcherEvent {
    Created(PathBuf, FileMetadata),
    Modified(PathBuf, FileMetadata),
    Removed(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
}

#[derive(Debug, Clone)]
pub struct EventBatch {
    pub storage_unit_id: i64,
    pub creates: Vec<FileMetadata>,
    pub updates: Vec<FileMetadata>,
    pub deletes: Vec<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatcherStatus {
    pub storage_unit_id: i64,
    pub is_watching: bool,
    pub status: WatcherStatusType,
    pub last_event_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WatcherStatusType {
    Active,
    Stopped,
    Failed,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageAvailability {
    pub storage_unit_id: i64,
    pub is_available: bool,
    pub error: Option<String>,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChangeEvent {
    pub storage_unit_id: i64,
    pub event_type: FileChangeEventType,
    pub file_path: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileChangeEventType {
    Created,
    Modified,
    Removed,
    Renamed,
}
