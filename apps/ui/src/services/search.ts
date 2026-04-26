import { invoke } from '@tauri-apps/api/core'
import type { SearchQuery, SearchResult } from '@/types/search'

export async function searchFiles(query: SearchQuery): Promise<SearchResult[]> {
  return invoke('search_files', { query })
}

export async function getRecentFiles(limit?: number): Promise<SearchResult[]> {
  return invoke('get_recent_files', { limit })
}

export async function getFolderChildren(fileId: number): Promise<SearchResult[]> {
  return invoke('get_folder_children', { fileId })
}
