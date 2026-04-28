import { FileMetadata } from './file'

export interface SearchQuery {
  query: string
  storage_unit_ids?: number[]
  file_extensions?: string[]
  min_size?: number
  max_size?: number
  limit?: number
  cursor?: number
}

export interface SearchFilters {
  storage_unit_ids: number[]
  file_extensions: string[]
  min_size?: number
  max_size?: number
}

export interface SearchResult {
  file: FileMetadata
  storage_unit_name: string
  storage_unit_type: string
  score: number
}
