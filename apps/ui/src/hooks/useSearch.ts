import { useInfiniteQuery } from '@tanstack/react-query'
import * as searchService from '@/services/search'
import type { SearchQuery, SearchFilters } from '@/types/search'

export function useSearch(query: SearchQuery, filters: Partial<SearchFilters>, enabled: boolean = true) {
  return useInfiniteQuery({
    queryKey: ['search', query, filters],
    queryFn: ({ pageParam }: { pageParam: number | undefined }) => searchService.searchFiles({
      ...query,
      storage_unit_ids: filters.storage_unit_ids,
      file_extensions: filters.file_extensions,
      cursor: pageParam,
      limit: 50
    }),
    getNextPageParam: (lastPage) => {
      if (lastPage.length < 50) return undefined
      return lastPage[lastPage.length - 1].file.id
    },
    initialPageParam: undefined as number | undefined,
    enabled: enabled && query.query.length > 0,
    staleTime: 0,
  })
}

export function useRecentFiles(filters: Partial<SearchFilters>) {
  return useInfiniteQuery({
    queryKey: ['recent-files', filters],
    queryFn: ({ pageParam }: { pageParam: number | undefined }) => searchService.getRecentFiles(50, pageParam, filters),
    getNextPageParam: (lastPage) => {
      if (lastPage.length < 50) return undefined
      return lastPage[lastPage.length - 1].file.id
    },
    initialPageParam: undefined as number | undefined,
    staleTime: 30000,
  })
}

export function useFolderChildren(fileId: number | null, fileExtensions: string[]) {
  return useInfiniteQuery({
    queryKey: ['folder-children', fileId, fileExtensions],
    queryFn: ({ pageParam }: { pageParam: number | undefined }) => searchService.getFolderChildren(fileId!, 50, pageParam, fileExtensions),
    getNextPageParam: (lastPage) => {
      if (lastPage.length < 50) return undefined
      return lastPage[lastPage.length - 1].file.id
    },
    initialPageParam: undefined as number | undefined,
    enabled: fileId !== null,
    staleTime: 30000,
  })
}
