use crate::watcher::types::{EventBatch, WatcherEvent};
use anyhow::Result;
use chrono::Utc;
use sqlx::{Pool, Sqlite};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Emitter, WebviewWindow};
use tokio::sync::mpsc;
use tokio::time::Duration;

pub struct EventProcessor {
    storage_unit_id: i64,
    pool: Pool<Sqlite>,
    window: Arc<WebviewWindow>,
    event_rx: mpsc::Receiver<WatcherEvent>,
    debounce_map: HashMap<PathBuf, tokio::time::Instant>,
}

impl EventProcessor {
    pub fn new(
        storage_unit_id: i64,
        pool: Pool<Sqlite>,
        window: Arc<WebviewWindow>,
        event_rx: mpsc::Receiver<WatcherEvent>,
    ) -> Self {
        Self {
            storage_unit_id,
            pool,
            window,
            event_rx,
            debounce_map: HashMap::new(),
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut batch = EventBatch {
            storage_unit_id: self.storage_unit_id,
            creates: Vec::new(),
            updates: Vec::new(),
            deletes: Vec::new(),
            timestamp: Utc::now(),
        };

        let mut batch_timer = tokio::time::interval(Duration::from_millis(500));

        loop {
            tokio::select! {
                Some(event) = self.event_rx.recv() => {
                    self.process_event(event, &mut batch).await?;

                    if batch.creates.len() + batch.updates.len() + batch.deletes.len() >= 100 {
                        self.flush_batch(&mut batch).await?;
                    }
                }
                _ = batch_timer.tick() => {
                    if !batch.creates.is_empty() || !batch.updates.is_empty() || !batch.deletes.is_empty() {
                        self.flush_batch(&mut batch).await?;
                    }
                }
            }
        }
    }

    async fn process_event(&mut self, event: WatcherEvent, batch: &mut EventBatch) -> Result<()> {
        match event {
            WatcherEvent::Created(_path, file_entry) => {
                batch.creates.push(file_entry);
            }
            WatcherEvent::Modified(_path, file_entry) => {
                batch.updates.push(file_entry);
            }
            WatcherEvent::Removed(path) => {
                batch.deletes.push(path.to_string_lossy().to_string());
            }
            WatcherEvent::Renamed { from, to } => {
                batch.deletes.push(from.to_string_lossy().to_string());

                let to_str = to.to_string_lossy().to_string();
                batch.creates.push(crate::db::models::FileMetadata {
                    id: 0,
                    storage_unit_id: self.storage_unit_id,
                    file_path: to_str.clone(),
                    file_name: to.file_name().unwrap_or_default().to_string_lossy().to_string(),
                    file_extension: to.extension().map(|e| e.to_string_lossy().to_string()),
                    size_bytes: 0,
                    modified_at: chrono::Utc::now(),
                    created_at: None,
                    is_directory: to.is_dir(),
                    permissions: "".to_string(),
                    mime_type: None,
                    indexed_at: chrono::Utc::now(),
                    parent_file_path: None,
                });
            }
        }

        Ok(())
    }

    async fn flush_batch(&mut self, batch: &mut EventBatch) -> Result<()> {
        if !batch.creates.is_empty() || !batch.updates.is_empty() {
            let mut all_files = batch.creates.clone();
            all_files.extend(batch.updates.clone());

            crate::db::files::insert_file_batch_metadata(&self.pool, &all_files).await?;
        }

        if !batch.deletes.is_empty() {
            crate::db::files::delete_files_by_paths(&self.pool, self.storage_unit_id, &batch.deletes).await?;
        }

        let total_count = batch.creates.len() + batch.updates.len() + batch.deletes.len();
        if total_count > 0 {
            self.window.emit("file-changed", serde_json::json!({
                "storage_unit_id": self.storage_unit_id,
                "event_type": "modified",
                "file_path": "",
                "count": total_count
            }))?;
        }

        batch.creates.clear();
        batch.updates.clear();
        batch.deletes.clear();
        batch.timestamp = Utc::now();

        Ok(())
    }
}
