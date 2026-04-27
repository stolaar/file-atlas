import { useState } from 'react'
import { Layout } from '@/components/layout/Layout'
import { SearchBar } from '@/components/search/SearchBar'
import { SearchResults } from '@/components/search/SearchResults'
import { StorageList } from '@/components/storage/StorageList'
import { AddStorageDialog } from '@/components/storage/AddStorageDialog'
import { Settings } from '@/pages/Settings'
import { useStorageUnits, useDeleteStorageUnit } from '@/hooks/useStorageUnits'
import { useSearch } from '@/hooks/useSearch'
import { useIndexing } from '@/hooks/useIndexing'
import type { SearchQuery } from '@/types/search'

function App() {
  const [searchQuery, setSearchQuery] = useState<SearchQuery>({
    query: '',
    limit: 100,
  })
  const [activeTab, setActiveTab] = useState<'search' | 'storage' | 'settings'>('search')

  const { data: storageUnits = [], isLoading: isLoadingUnits } = useStorageUnits()
  const deleteStorageUnit = useDeleteStorageUnit()
  const { progress, startIndexing } = useIndexing()

  const { data: searchResults = [], isLoading: isSearching } = useSearch(
    searchQuery,
    activeTab === 'search' && searchQuery.query.length > 0
  )

  const handleSearch = (query: string) => {
    setSearchQuery({ ...searchQuery, query })
  }

  const handleStartIndexing = (storageUnitId: number) => {
    startIndexing.mutate(storageUnitId)
  }

  const handleDeleteStorage = (id: number) => {
    if (confirm('Are you sure you want to delete this storage unit?')) {
      deleteStorageUnit.mutate(id)
    }
  }

  return (
    <Layout>
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div className="flex gap-2">
            <button
              className={`px-4 py-2 rounded-md ${
                activeTab === 'search'
                  ? 'bg-primary text-primary-foreground'
                  : 'bg-secondary text-secondary-foreground'
              }`}
              onClick={() => setActiveTab('search')}
            >
              Search
            </button>
            <button
              className={`px-4 py-2 rounded-md ${
                activeTab === 'storage'
                  ? 'bg-primary text-primary-foreground'
                  : 'bg-secondary text-secondary-foreground'
              }`}
              onClick={() => setActiveTab('storage')}
            >
              Storage Units
            </button>
            <button
              className={`px-4 py-2 rounded-md ${
                activeTab === 'settings'
                  ? 'bg-primary text-primary-foreground'
                  : 'bg-secondary text-secondary-foreground'
              }`}
              onClick={() => setActiveTab('settings')}
            >
              Settings
            </button>
          </div>
          {activeTab === 'storage' && (
            <AddStorageDialog />
          )}
        </div>

        {activeTab === 'search' ? (
          <div className="space-y-6">
            <SearchBar onSearch={handleSearch} />
            <SearchResults
              results={searchResults}
              isLoading={isSearching}
              query={searchQuery.query}
            />
          </div>
        ) : activeTab === 'storage' ? (
          <div>
            {isLoadingUnits ? (
              <div className="text-center py-12 text-muted-foreground">
                Loading storage units...
              </div>
            ) : (
              <StorageList
                units={storageUnits}
                progress={progress}
                onDelete={handleDeleteStorage}
                onStartIndexing={handleStartIndexing}
              />
            )}
          </div>
        ) : (
          <Settings />
        )}
      </div>
    </Layout>
  )
}

export default App
