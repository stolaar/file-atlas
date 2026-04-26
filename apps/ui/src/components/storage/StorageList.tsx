import { StorageCard } from './StorageCard'
import type { StorageUnit, IndexingProgress } from '@/types/storage'

interface StorageListProps {
  units: StorageUnit[]
  progress: Map<number, IndexingProgress>
  onDelete: (id: number) => void
  onStartIndexing: (id: number) => void
}

export function StorageList({ units, progress, onDelete, onStartIndexing }: StorageListProps) {
  if (units.length === 0) {
    return (
      <div className="text-center py-12 text-muted-foreground">
        No storage units configured. Add one to get started.
      </div>
    )
  }

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
      {units.map((unit) => (
        <StorageCard
          key={unit.id}
          unit={unit}
          progress={progress.get(unit.id)}
          onDelete={onDelete}
          onStartIndexing={onStartIndexing}
        />
      ))}
    </div>
  )
}
