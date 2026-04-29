use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub extension: Option<String>,
    pub size_bytes: i64,
    pub modified_at: DateTime<Utc>,
    pub created_at: Option<DateTime<Utc>>,
    pub is_directory: bool,
    pub permissions: String,
    pub mime_type: Option<String>,
    pub parent_file_path: Option<String>,
}

#[async_trait]
pub trait StorageConnector: Send + Sync {
    #[allow(dead_code)]
    fn connector_type(&self) -> &str;

    async fn validate(&self) -> Result<()>;

    async fn list_files(&self, root_path: String, excluded_patterns: &[String], tx: tokio::sync::mpsc::Sender<FileEntry>) -> Result<()>;

    #[allow(dead_code)]
    async fn get_file_metadata(&self, path: &str) -> Result<FileEntry>;

    fn should_exclude(&self, path: &str, patterns: &[String]) -> bool {
        patterns.iter().any(|pattern| {
            glob::Pattern::new(pattern)
                .map(|p| p.matches(path))
                .unwrap_or(false)
        })
    }
}
