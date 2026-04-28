import { invoke } from '@tauri-apps/api/core'
import type { SearchQuery, SearchResult, SearchFilters } from '@/types/search'

export async function searchFiles(query: SearchQuery): Promise<SearchResult[]> {
  return invoke('search_files', { query })
}

export async function getRecentFiles(
  limit?: number,
  cursor?: number,
  filters?: Partial<SearchFilters>
): Promise<SearchResult[]> {
  return invoke('get_recent_files', {
    limit,
    cursor,
    storageUnitIds: filters?.storage_unit_ids,
    fileExtensions: filters?.file_extensions,
  })
}

export async function getFolderChildren(
  fileId: number,
  limit?: number,
  cursor?: number,
  fileExtensions?: string[]
): Promise<SearchResult[]> {
  return invoke('get_folder_children', {
    fileId,
    limit,
    cursor,
    fileExtensions,
  })
}
