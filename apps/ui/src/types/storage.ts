export interface StorageUnit {
  id: number
  name: string
  connector_type: string
  root_path: string
  config: string
  last_indexed_at: string | null
  status: 'active' | 'paused' | 'error'
  created_at: string
  updated_at: string
  watcher_enabled: boolean
  is_available: boolean
  last_checked_at: string | null
  availability_error: string | null
}

export interface CreateStorageUnit {
  name: string
  connector_type: string
  root_path: string
  config?: Record<string, unknown>
}

export interface UpdateStorageUnit {
  name?: string
  root_path?: string
  config?: Record<string, unknown>
}

export interface ExcludedPath {
  id: number
  storage_unit_id: number
  path_pattern: string
  created_at: string
}

export interface IndexingProgress {
  storage_unit_id: number
  total_files: number
  indexed_files: number
  current_path: string
}

export interface WatcherStatus {
  storage_unit_id: number
  is_watching: boolean
  status: 'active' | 'stopped' | 'failed' | 'unavailable'
  last_event_time: string | null
}

export interface StorageAvailability {
  storage_unit_id: number
  is_available: boolean
  error: string | null
  checked_at: string
}

export interface FileChangeEvent {
  storage_unit_id: number
  event_type: 'created' | 'modified' | 'removed' | 'renamed'
  file_path: string
  count: number
}
