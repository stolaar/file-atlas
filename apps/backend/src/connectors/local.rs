use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::path::Path;
use walkdir::WalkDir;
use crate::connectors::traits::{StorageConnector, FileEntry};
use crate::error::{Result, AppError};

pub struct LocalConnector;

impl LocalConnector {
    pub fn new() -> Self {
        Self
    }

    fn get_permissions(metadata: &std::fs::Metadata) -> String {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = metadata.permissions().mode();
            format!(
                "{}{}{}",
                if mode & 0o400 != 0 { "r" } else { "-" },
                if mode & 0o200 != 0 { "w" } else { "-" },
                if mode & 0o100 != 0 { "x" } else { "-" }
            )
        }
        #[cfg(not(unix))]
        {
            if metadata.permissions().readonly() {
                "r--".to_string()
            } else {
                "rw-".to_string()
            }
        }
    }

    fn get_mime_type(path: &Path) -> Option<String> {
        if path.is_dir() {
            return Some("inode/directory".to_string());
        }

        tree_magic_mini::from_filepath(path)
            .map(|s| s.to_string())
    }

    fn path_to_file_entry(path: &Path) -> Result<FileEntry> {
        let metadata = std::fs::metadata(path)?;

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_string());

        let modified_at = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| DateTime::from_timestamp(d.as_secs() as i64, 0))
            .ok()
            .flatten()
            .unwrap_or_else(|| Utc::now());

        let created_at = metadata
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| DateTime::from_timestamp(d.as_secs() as i64, 0));

        let parent_file_path = path.parent()
            .map(|p| p.to_string_lossy().to_string());

        Ok(FileEntry {
            path: path.to_string_lossy().to_string(),
            name,
            extension,
            size_bytes: metadata.len() as i64,
            modified_at,
            created_at,
            is_directory: metadata.is_dir(),
            permissions: Self::get_permissions(&metadata),
            mime_type: Self::get_mime_type(path),
            parent_file_path,
        })
    }
}

#[async_trait]
impl StorageConnector for LocalConnector {
    fn connector_type(&self) -> &str {
        "local"
    }

    async fn validate(&self) -> Result<()> {
        Ok(())
    }

    async fn list_files(&self, root_path: String, excluded_patterns: &[String], tx: tokio::sync::mpsc::Sender<FileEntry>) -> Result<()> {
        let patterns = excluded_patterns.to_vec();
        let root_owned = root_path.clone();

        let root = Path::new(&root_path);

        if !root.exists() {
            return Err(AppError::ConnectorValidation(
                format!("Path does not exist: {}", root_path)
            ));
        }

        if !root.is_dir() {
            return Err(AppError::ConnectorValidation(
                format!("Path is not a directory: {}", root_path)
            ));
        }

        tokio::task::spawn_blocking(move || {
            let connector = LocalConnector::new();
            let root = Path::new(&root_owned);

            for entry in WalkDir::new(root)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| {
                    !connector.should_exclude(&e.path().to_string_lossy(), &patterns)
                })
            {
                match LocalConnector::path_to_file_entry(entry.path()) {
                    Ok(file_entry) => {
                        if tx.blocking_send(file_entry).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("Error processing {}: {}", entry.path().display(), e);
                    }
                }
            }
        })
        .await
        .map_err(|e| AppError::ConnectorValidation(format!("Task join error: {}", e)))?;

        Ok(())
    }

    async fn get_file_metadata(&self, path: &str) -> Result<FileEntry> {
        Self::path_to_file_entry(Path::new(path))
    }
}
