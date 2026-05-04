use crate::db::models::StorageUnit;
use crate::watcher::availability::{check_local_availability, update_availability_status};
use crate::watcher::processor::EventProcessor;
use crate::watcher::types::{WatcherEvent, WatcherStatus, WatcherStatusType};
use anyhow::{anyhow, Result};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use sqlx::{Pool, Sqlite};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tauri::{Emitter, WebviewWindow};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub struct WatcherHandle {
    _watcher: RecommendedWatcher,
    processor_handle: JoinHandle<()>,
    event_tx: mpsc::Sender<WatcherEvent>,
}

pub struct WatcherManager {
    pool: Pool<Sqlite>,
    window: Arc<WebviewWindow>,
    watchers: HashMap<i64, WatcherHandle>,
    health_check_handle: Option<JoinHandle<()>>,
}

impl WatcherManager {
    pub async fn new(pool: Pool<Sqlite>, window: Arc<WebviewWindow>) -> Result<Self> {
        Ok(Self {
            pool,
            window,
            watchers: HashMap::new(),
            health_check_handle: None,
        })
    }

    pub async fn start_all_watchers(&mut self) -> Result<()> {
        let storage_units = sqlx::query_as::<_, StorageUnit>(
            "SELECT * FROM storage_units WHERE watcher_enabled = 1 AND connector_type = 'local'"
        )
        .fetch_all(&self.pool)
        .await?;

        for unit in storage_units {
            if let Err(e) = self.start_watcher(unit.id).await {
                eprintln!("Failed to start watcher for storage unit {}: {}", unit.id, e);
            }
        }

        self.start_health_check();

        Ok(())
    }

    pub async fn start_watcher(&mut self, storage_unit_id: i64) -> Result<()> {
        if self.watchers.contains_key(&storage_unit_id) {
            return Ok(());
        }

        let storage_unit = sqlx::query_as::<_, StorageUnit>(
            "SELECT * FROM storage_units WHERE id = ?"
        )
        .bind(storage_unit_id)
        .fetch_one(&self.pool)
        .await?;

        if storage_unit.connector_type != "local" {
            return Err(anyhow!("Only local storage units support file watching"));
        }

        let is_available = check_local_availability(&storage_unit.root_path).await?;
        if !is_available {
            update_availability_status(
                &self.pool,
                storage_unit_id,
                false,
                Some("Path does not exist or is not accessible".to_string()),
            ).await?;
            return Err(anyhow!("Storage unit path is not available"));
        }

        let excluded_paths = sqlx::query_as::<_, crate::db::models::ExcludedPath>(
            "SELECT * FROM excluded_paths WHERE storage_unit_id = ?"
        )
        .bind(storage_unit_id)
        .fetch_all(&self.pool)
        .await?;

        let exclusion_patterns: Vec<String> = excluded_paths
            .iter()
            .map(|p| p.path_pattern.clone())
            .collect();

        let (event_tx, event_rx) = mpsc::channel(10000);

        let event_tx_clone = event_tx.clone();
        let root_path = storage_unit.root_path.clone();
        let exclusion_patterns_clone = exclusion_patterns.clone();

        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                use notify::EventKind;

                let should_exclude = |path_str: &str| -> bool {
                    exclusion_patterns_clone.iter().any(|pattern| {
                        glob::Pattern::new(pattern)
                            .map(|p| p.matches(path_str))
                            .unwrap_or(false)
                    })
                };

                match event.kind {
                    EventKind::Create(_) => {
                        for path in event.paths {
                            let path_str = path.to_string_lossy();
                            if should_exclude(&path_str) {
                                continue;
                            }

                            let _ = event_tx_clone.try_send(WatcherEvent::Created(
                                path.clone(),
                                crate::db::models::FileMetadata {
                                    id: 0,
                                    storage_unit_id: storage_unit_id,
                                    file_path: path_str.to_string(),
                                    file_name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                    file_extension: path.extension().map(|e| e.to_string_lossy().to_string()),
                                    size_bytes: 0,
                                    modified_at: chrono::Utc::now(),
                                    created_at: None,
                                    is_directory: path.is_dir(),
                                    permissions: "".to_string(),
                                    mime_type: None,
                                    indexed_at: chrono::Utc::now(),
                                    parent_file_path: None,
                                },
                            ));
                        }
                    }
                    EventKind::Modify(notify::event::ModifyKind::Name(_)) => {
                        if event.paths.len() == 2 {
                            let from_path = &event.paths[0];
                            let to_path = &event.paths[1];

                            let from_str = from_path.to_string_lossy();
                            let to_str = to_path.to_string_lossy();

                            if !should_exclude(&from_str) && !should_exclude(&to_str) {
                                let _ = event_tx_clone.try_send(WatcherEvent::Renamed {
                                    from: from_path.clone(),
                                    to: to_path.clone(),
                                });
                            }
                        }
                    }
                    EventKind::Modify(_) => {
                        for path in event.paths {
                            let path_str = path.to_string_lossy();
                            if should_exclude(&path_str) {
                                continue;
                            }

                            let _ = event_tx_clone.try_send(WatcherEvent::Modified(
                                path.clone(),
                                crate::db::models::FileMetadata {
                                    id: 0,
                                    storage_unit_id: storage_unit_id,
                                    file_path: path_str.to_string(),
                                    file_name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                    file_extension: path.extension().map(|e| e.to_string_lossy().to_string()),
                                    size_bytes: 0,
                                    modified_at: chrono::Utc::now(),
                                    created_at: None,
                                    is_directory: path.is_dir(),
                                    permissions: "".to_string(),
                                    mime_type: None,
                                    indexed_at: chrono::Utc::now(),
                                    parent_file_path: None,
                                },
                            ));
                        }
                    }
                    EventKind::Remove(_) => {
                        for path in event.paths {
                            let path_str = path.to_string_lossy();
                            if should_exclude(&path_str) {
                                continue;
                            }

                            let _ = event_tx_clone.try_send(WatcherEvent::Removed(path));
                        }
                    }
                    _ => {}
                }
            }
        })?;

        Self::watch_directory_selective(&mut watcher, Path::new(&root_path), &exclusion_patterns)?;

        let mut processor = EventProcessor::new(
            storage_unit_id,
            self.pool.clone(),
            self.window.clone(),
            event_rx,
        );

        let processor_handle = tokio::spawn(async move {
            if let Err(e) = processor.run().await {
                eprintln!("Event processor error: {}", e);
            }
        });

        self.watchers.insert(storage_unit_id, WatcherHandle {
            _watcher: watcher,
            processor_handle,
            event_tx,
        });

        self.window.emit("watcher-status-changed", WatcherStatus {
            storage_unit_id,
            is_watching: true,
            status: WatcherStatusType::Active,
            last_event_time: None,
        })?;

        Ok(())
    }

    pub async fn stop_watcher(&mut self, storage_unit_id: i64) -> Result<()> {
        if let Some(handle) = self.watchers.remove(&storage_unit_id) {
            handle.processor_handle.abort();

            self.window.emit("watcher-status-changed", WatcherStatus {
                storage_unit_id,
                is_watching: false,
                status: WatcherStatusType::Stopped,
                last_event_time: None,
            })?;
        }

        Ok(())
    }

    pub async fn check_all_availability(&self) -> Result<()> {
        let storage_units = sqlx::query_as::<_, StorageUnit>(
            "SELECT * FROM storage_units WHERE connector_type = 'local'"
        )
        .fetch_all(&self.pool)
        .await?;

        for unit in storage_units {
            let _ = self.check_availability(unit.id).await;
        }

        Ok(())
    }

    pub async fn check_availability(&self, storage_unit_id: i64) -> Result<bool> {
        let storage_unit = sqlx::query_as::<_, StorageUnit>(
            "SELECT * FROM storage_units WHERE id = ?"
        )
        .bind(storage_unit_id)
        .fetch_one(&self.pool)
        .await?;

        let is_available = check_local_availability(&storage_unit.root_path).await?;

        let error = if is_available {
            None
        } else {
            Some("Path does not exist or is not accessible".to_string())
        };

        update_availability_status(&self.pool, storage_unit_id, is_available, error.clone()).await?;

        self.window.emit("storage-availability-changed", serde_json::json!({
            "storage_unit_id": storage_unit_id,
            "is_available": is_available,
            "error": error,
            "checked_at": chrono::Utc::now()
        }))?;

        Ok(is_available)
    }

    fn start_health_check(&mut self) {
        let pool = self.pool.clone();
        let window = self.window.clone();

        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
            loop {
                interval.tick().await;

                let storage_units = sqlx::query_as::<_, StorageUnit>(
                    "SELECT * FROM storage_units WHERE connector_type = 'local'"
                )
                .fetch_all(&pool)
                .await;

                if let Ok(units) = storage_units {
                    for unit in units {
                        let is_available = check_local_availability(&unit.root_path).await.unwrap_or(false);

                        let error = if is_available {
                            None
                        } else {
                            Some("Path does not exist or is not accessible".to_string())
                        };

                        let _ = update_availability_status(&pool, unit.id, is_available, error.clone()).await;

                        let _ = window.emit("storage-availability-changed", serde_json::json!({
                            "storage_unit_id": unit.id,
                            "is_available": is_available,
                            "error": error,
                            "checked_at": chrono::Utc::now()
                        }));
                    }
                }
            }
        });

        self.health_check_handle = Some(handle);
    }

    pub fn get_watcher_status(&self, storage_unit_id: i64) -> WatcherStatus {
        let is_watching = self.watchers.contains_key(&storage_unit_id);
        WatcherStatus {
            storage_unit_id,
            is_watching,
            status: if is_watching {
                WatcherStatusType::Active
            } else {
                WatcherStatusType::Stopped
            },
            last_event_time: None,
        }
    }

    fn watch_directory_selective(
        watcher: &mut RecommendedWatcher,
        dir: &Path,
        exclusion_patterns: &[String],
    ) -> Result<()> {
        let should_exclude = |path_str: &str| -> bool {
            exclusion_patterns.iter().any(|pattern| {
                glob::Pattern::new(pattern)
                    .map(|p| p.matches(path_str))
                    .unwrap_or(false)
            })
        };

        if should_exclude(&dir.to_string_lossy()) {
            return Ok(());
        }

        let watch = watcher.watch(dir, RecursiveMode::NonRecursive);

        if let Err(_e) = watch {
            return Ok(());
        }

        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        let path = entry.path();
                        if !should_exclude(&path.to_string_lossy()) {
                            Self::watch_directory_selective(watcher, &path, exclusion_patterns)?;
                        }
                    }
                }
            }
        }

        Ok(())
    }
}
