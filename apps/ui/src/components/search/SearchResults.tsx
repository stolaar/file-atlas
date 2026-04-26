import { useState } from 'react'
import { FileItem } from './FileItem'
import type { SearchResult } from '@/types/search'
import { useRecentFiles, useFolderChildren } from '@/hooks/useSearch'
import { ChevronLeft, LayoutGrid, List } from 'lucide-react'
import { Button } from '@/components/ui/button'

interface SearchResultsProps {
  results: SearchResult[]
  isLoading: boolean
  query: string
}

export function SearchResults({ results, isLoading, query }: SearchResultsProps) {
  const [openFolderId, setOpenFolderId] = useState<number | null>(null)
  const [viewMode, setViewMode] = useState<'grid' | 'list'>('grid')
  const { data: recentFiles = [], isLoading: isLoadingRecent } = useRecentFiles(20)
  const { data: folderChildren = [], isLoading: isLoadingFolder } = useFolderChildren(openFolderId)

  const handleFolderClick = (fileId: number) => {
    setOpenFolderId(fileId)
  }

  const handleBack = () => {
    setOpenFolderId(null)
  }

  if (openFolderId !== null) {
    if (isLoadingFolder) {
      return (
        <div className="text-center py-12 text-muted-foreground">
          Loading folder contents...
        </div>
      )
    }

    return (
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
            <div className={viewMode === 'grid' ? 'grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4' : 'space-y-1'}>
              {folderChildren.map((result) => (
                <FileItem
                  key={result.file.id}
                  result={result}
                  onFolderClick={handleFolderClick}
                  viewMode={viewMode}
                />
              ))}
            </div>
          </>
        )}
      </div>
    )
  }

  if (!query) {
    if (isLoadingRecent) {
      return (
        <div className="text-center py-12 text-muted-foreground">
          Loading recent files...
        </div>
      )
    }

    if (recentFiles.length === 0) {
      return (
        <div className="text-center py-12 text-muted-foreground">
          No indexed files yet. Add a storage unit and start indexing.
        </div>
      )
    }

    return (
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
      </div>
    )
  }

  if (isLoading) {
    return (
      <div className="text-center py-12 text-muted-foreground">
        Searching...
      </div>
    )
  }

  if (results.length === 0) {
    return (
      <div className="text-center py-12 text-muted-foreground">
        No files found matching "{query}"
      </div>
    )
  }

  return (
    <div className="space-y-1">
      <div className="flex items-center justify-between mb-3">
        <div className="text-sm text-muted-foreground">
          Found {results.length} result{results.length !== 1 ? 's' : ''}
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
        {results.map((result) => (
          <FileItem
            key={result.file.id}
            result={result}
            onFolderClick={handleFolderClick}
            viewMode={viewMode}
          />
        ))}
      </div>
    </div>
  )
}
