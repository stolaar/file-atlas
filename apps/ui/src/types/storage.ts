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
