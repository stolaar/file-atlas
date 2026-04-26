export interface FileMetadata {
  id: number
  storage_unit_id: number
  file_path: string
  file_name: string
  file_extension: string | null
  size_bytes: number
  modified_at: string
  created_at: string | null
  is_directory: boolean
  permissions: string
  mime_type: string | null
  indexed_at: string
}
