import { useQuery } from '@tanstack/react-query'
import * as searchService from '@/services/search'
import type { SearchQuery } from '@/types/search'

export function useSearch(query: SearchQuery, enabled: boolean = true) {
  return useQuery({
    queryKey: ['search', query],
    queryFn: () => searchService.searchFiles(query),
    enabled: enabled && query.query.length > 0,
    staleTime: 0,
  })
}

export function useRecentFiles(limit?: number) {
  return useQuery({
    queryKey: ['recent-files', limit],
    queryFn: () => searchService.getRecentFiles(limit),
    staleTime: 30000,
  })
}

export function useFolderChildren(fileId: number | null) {
  return useQuery({
    queryKey: ['folder-children', fileId],
    queryFn: () => searchService.getFolderChildren(fileId!),
    enabled: fileId !== null,
    staleTime: 30000,
  })
}
