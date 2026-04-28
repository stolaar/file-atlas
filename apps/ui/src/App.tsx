import { useState } from 'react'
import { Layout } from '@/components/layout/Layout'
import { SearchBar } from '@/components/search/SearchBar'
import { SearchResults } from '@/components/search/SearchResults'
import { StorageList } from '@/components/storage/StorageList'
import { AddStorageDialog } from '@/components/storage/AddStorageDialog'
import { Settings } from '@/pages/Settings'
import { useStorageUnits, useDeleteStorageUnit } from '@/hooks/useStorageUnits'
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
      <div className="space-y-8">
        <div className="flex items-center justify-between">
          <div className="flex gap-2 p-1 bg-muted/30 backdrop-blur-sm rounded-xl border border-white/10">
            <button
              className={`px-6 py-3 rounded-lg font-medium transition-all duration-300 ${
                activeTab === 'search'
                  ? 'bg-primary text-primary-foreground shadow-lg shadow-primary/25 scale-[1.02]'
                  : 'text-muted-foreground hover:text-foreground hover:bg-accent/30'
              }`}
              onClick={() => setActiveTab('search')}
            >
              Search
            </button>
            <button
              className={`px-6 py-3 rounded-lg font-medium transition-all duration-300 ${
                activeTab === 'storage'
                  ? 'bg-primary text-primary-foreground shadow-lg shadow-primary/25 scale-[1.02]'
                  : 'text-muted-foreground hover:text-foreground hover:bg-accent/30'
              }`}
              onClick={() => setActiveTab('storage')}
            >
              Storage Units
            </button>
            <button
              className={`px-6 py-3 rounded-lg font-medium transition-all duration-300 ${
                activeTab === 'settings'
                  ? 'bg-primary text-primary-foreground shadow-lg shadow-primary/25 scale-[1.02]'
                  : 'text-muted-foreground hover:text-foreground hover:bg-accent/30'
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
            <SearchResults query={searchQuery.query} />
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
