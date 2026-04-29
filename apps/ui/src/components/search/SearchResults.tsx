import { useState, useRef, useEffect, useMemo } from 'react'
import { FileItem } from './FileItem'
import { SearchFilters } from './SearchFilters'
import type { SearchFilters as SearchFiltersType } from '@/types/search'
import { useSearch, useRecentFiles, useFolderChildren } from '@/hooks/useSearch'
import { ChevronLeft, LayoutGrid, List, Loader2 } from 'lucide-react'
import { Button } from '@/components/ui/button'

interface SearchResultsProps {
  query: string
}

export function SearchResults({ query }: SearchResultsProps) {
  const [openFolderIds, setOpenFolderId] = useState<number[]>([])
  const [viewMode, setViewMode] = useState<'grid' | 'list'>('grid')
  const [filters, setFilters] = useState<Partial<SearchFiltersType>>({
    storage_unit_ids: undefined,
    file_extensions: undefined,
  })
  const loadMoreRef = useRef<HTMLDivElement>(null)

  const openFolderId = useMemo(() => {
    return openFolderIds[Math.max(openFolderIds.length - 1, 0)] ?? null;
  }, [openFolderIds])


  const searchResultsQuery = useSearch({ query }, filters, query.length > 0)
  const recentFilesQuery = useRecentFiles(filters)
  const folderChildrenQuery = useFolderChildren(openFolderId, filters.file_extensions || [])

  const searchResults = searchResultsQuery.data?.pages.flat() || []
  const recentFiles = recentFilesQuery.data?.pages.flat() || []
  const folderChildren = folderChildrenQuery.data?.pages.flat() || []

  const handleFolderClick = (fileId: number) => {
    setOpenFolderId((prev) => {
      return [...prev, fileId];
    })
  }

  const handleBack = () => {
    setOpenFolderId((prev) => {
      const copy = [...prev];
      copy.pop()
      return copy;
    })
  }

  useEffect(() => {
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries[0].isIntersecting) {
          if (!query && recentFilesQuery.hasNextPage && !recentFilesQuery.isFetchingNextPage) {
            recentFilesQuery.fetchNextPage()
          } else if (openFolderId && folderChildrenQuery.hasNextPage && !folderChildrenQuery.isFetchingNextPage) {
            folderChildrenQuery.fetchNextPage()
          } else if (query && searchResultsQuery.hasNextPage && !searchResultsQuery.isFetchingNextPage) {
            searchResultsQuery.fetchNextPage()
          }
        }
      },
      { threshold: 0.1 }
    )

    if (loadMoreRef.current) {
      observer.observe(loadMoreRef.current)
    }

    return () => observer.disconnect()
  }, [query, openFolderId, recentFilesQuery, folderChildrenQuery, searchResultsQuery])

  if (openFolderId !== null) {
    if (folderChildrenQuery.isLoading) {
      return (
        <div className="space-y-4">
          <SearchFilters filters={filters} onFiltersChange={setFilters} />
          <div className="text-center py-12 text-muted-foreground">
            Loading folder contents...
          </div>
        </div>
      )
    }

    return (
      <div className="space-y-4">
        <SearchFilters filters={filters} onFiltersChange={setFilters} />
        <div className="space-y-1">
          <div className="flex items-center justify-between mb-3">
            <Button
              variant="ghost"
              size="sm"
              onClick={handleBack}
              className="gap-2"
            >
              <ChevronLeft className="h-4 w-4" />
              Back
            </Button>
            <div className="flex gap-1">
              <Button
                variant={viewMode === 'grid' ? 'default' : 'ghost'}
                size="sm"
                onClick={() => setViewMode('grid')}
              >
                <LayoutGrid className="h-4 w-4" />
              </Button>
              <Button
                variant={viewMode === 'list' ? 'default' : 'ghost'}
                size="sm"
                onClick={() => setViewMode('list')}
              >
                <List className="h-4 w-4" />
              </Button>
            </div>
          </div>
          {folderChildren.length === 0 ? (
            <div className="text-center py-12 text-muted-foreground">
              This folder is empty
            </div>
          ) : (
            <>
              <div className="text-sm text-muted-foreground mb-3">
                {folderChildren.length} item{folderChildren.length !== 1 ? 's' : ''}
              </div>
              <div className={viewMode === 'grid' ? 'grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-5' : 'space-y-2'}>
                {folderChildren.map((result) => (
                  <FileItem
                    key={result.file.id}
                    result={result}
                    onFolderClick={handleFolderClick}
                    viewMode={viewMode}
                  />
                ))}
              </div>
              {folderChildrenQuery.hasNextPage && (
                <div ref={loadMoreRef} className="flex justify-center py-4">
                  <Button
                    variant="outline"
                    onClick={() => folderChildrenQuery.fetchNextPage()}
                    disabled={folderChildrenQuery.isFetchingNextPage}
                  >
                    {folderChildrenQuery.isFetchingNextPage ? (
                      <>
                        <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                        Loading...
                      </>
                    ) : (
                      'Load More'
                    )}
                  </Button>
                </div>
              )}
            </>
          )}
        </div>
      </div>
    )
  }

  if (!query) {
    if (recentFilesQuery.isLoading) {
      return (
        <div className="space-y-4">
          <SearchFilters filters={filters} onFiltersChange={setFilters} />
          <div className="text-center py-12 text-muted-foreground">
            Loading recent files...
          </div>
        </div>
      )
    }

    if (recentFiles.length === 0) {
      return (
        <div className="space-y-4">
          <SearchFilters filters={filters} onFiltersChange={setFilters} />
          <div className="text-center py-12 text-muted-foreground">
            No indexed files yet. Add a storage unit and start indexing.
          </div>
        </div>
      )
    }

    return (
      <div className="space-y-4">
        <SearchFilters filters={filters} onFiltersChange={setFilters} />
        <div className="space-y-1">
          <div className="flex items-center justify-between mb-3">
            <div className="text-sm text-muted-foreground">
              Recently indexed files ({recentFiles.length})
            </div>
            <div className="flex gap-1">
              <Button
                variant={viewMode === 'grid' ? 'default' : 'ghost'}
                size="sm"
                onClick={() => setViewMode('grid')}
              >
                <LayoutGrid className="h-4 w-4" />
              </Button>
              <Button
                variant={viewMode === 'list' ? 'default' : 'ghost'}
                size="sm"
                onClick={() => setViewMode('list')}
              >
                <List className="h-4 w-4" />
              </Button>
            </div>
          </div>
          <div className={viewMode === 'grid' ? 'grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4' : 'space-y-1'}>
            {recentFiles.map((result) => (
              <FileItem
                key={result.file.id}
                result={result}
                onFolderClick={handleFolderClick}
                viewMode={viewMode}
              />
            ))}
          </div>
          {recentFilesQuery.hasNextPage && (
            <div ref={loadMoreRef} className="flex justify-center py-4">
              <Button
                variant="outline"
                onClick={() => recentFilesQuery.fetchNextPage()}
                disabled={recentFilesQuery.isFetchingNextPage}
              >
                {recentFilesQuery.isFetchingNextPage ? (
                  <>
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                    Loading...
                  </>
                ) : (
                  'Load More'
                )}
              </Button>
            </div>
          )}
        </div>
      </div>
    )
  }

  if (searchResultsQuery.isLoading) {
    return (
      <div className="space-y-4">
        <SearchFilters filters={filters} onFiltersChange={setFilters} />
        <div className="text-center py-12 text-muted-foreground">
          Searching...
        </div>
      </div>
    )
  }

  if (searchResults.length === 0) {
    return (
      <div className="space-y-4">
        <SearchFilters filters={filters} onFiltersChange={setFilters} />
        <div className="text-center py-12 text-muted-foreground">
          No files found matching "{query}"
        </div>
      </div>
    )
  }

  return (
    <div className="space-y-4">
      <SearchFilters filters={filters} onFiltersChange={setFilters} />
      <div className="space-y-1">
        <div className="flex items-center justify-between mb-3">
          <div className="text-sm text-muted-foreground">
            Found {searchResults.length} result{searchResults.length !== 1 ? 's' : ''}
          </div>
          <div className="flex gap-1">
            <Button
              variant={viewMode === 'grid' ? 'default' : 'ghost'}
              size="sm"
              onClick={() => setViewMode('grid')}
            >
              <LayoutGrid className="h-4 w-4" />
            </Button>
            <Button
              variant={viewMode === 'list' ? 'default' : 'ghost'}
              size="sm"
              onClick={() => setViewMode('list')}
            >
              <List className="h-4 w-4" />
            </Button>
          </div>
        </div>
        <div className={viewMode === 'grid' ? 'grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4' : 'space-y-1'}>
          {searchResults.map((result) => (
            <FileItem
              key={result.file.id}
              result={result}
              onFolderClick={handleFolderClick}
              viewMode={viewMode}
            />
          ))}
        </div>
        {searchResultsQuery.hasNextPage && (
          <div ref={loadMoreRef} className="flex justify-center py-4">
            <Button
              variant="outline"
              onClick={() => searchResultsQuery.fetchNextPage()}
              disabled={searchResultsQuery.isFetchingNextPage}
            >
              {searchResultsQuery.isFetchingNextPage ? (
                <>
                  <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                  Loading...
                </>
              ) : (
                'Load More'
              )}
            </Button>
          </div>
        )}
      </div>
    </div>
  )
}
