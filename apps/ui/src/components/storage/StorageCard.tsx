import { useState } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Progress } from '@/components/ui/progress'
import { Trash2, Play, Edit } from 'lucide-react'
import type { StorageUnit } from '@/types/storage'
import type { IndexingProgress } from '@/types/storage'
import { EditStorageDialog } from './EditStorageDialog'

interface StorageCardProps {
  unit: StorageUnit
  progress?: IndexingProgress
  onDelete: (id: number) => void
  onStartIndexing: (id: number) => void
}

export function StorageCard({ unit, progress, onDelete, onStartIndexing }: StorageCardProps) {
  const [isEditOpen, setIsEditOpen] = useState(false)

  const formatDate = (dateStr: string | null): string => {
    if (!dateStr) return 'Never'
    return new Date(dateStr).toLocaleString()
  }

  const getStatusBadge = () => {
    if (progress) {
      return <Badge variant="default">Indexing...</Badge>
    }
    switch (unit.status) {
      case 'active':
        return <Badge variant="secondary">Active</Badge>
      case 'paused':
        return <Badge variant="outline">Paused</Badge>
      case 'error':
        return <Badge variant="destructive">Error</Badge>
      default:
        return null
    }
  }

  const getProgressPercentage = (): number => {
    if (!progress || progress.total_files === 0) return 0
    return (progress.indexed_files / progress.total_files) * 100
  }

  return (
    <>
      <Card>
        <CardHeader>
          <div className="flex items-start justify-between">
            <div>
              <CardTitle>{unit.name}</CardTitle>
              <p className="text-sm text-muted-foreground mt-1">{unit.root_path}</p>
            </div>
            {getStatusBadge()}
          </div>
        </CardHeader>
        <CardContent>
          <div className="space-y-3">
            <div className="text-sm">
              <span className="text-muted-foreground">Connector: </span>
              <span className="font-medium">{unit.connector_type}</span>
            </div>
            <div className="text-sm">
              <span className="text-muted-foreground">Last indexed: </span>
              <span className="font-medium">{formatDate(unit.last_indexed_at)}</span>
            </div>

            {progress && (
              <div className="space-y-2">
                <Progress value={getProgressPercentage()} />
                <div className="text-xs text-muted-foreground">
                  {progress.indexed_files} / {progress.total_files} files
                </div>
              </div>
            )}

            <div className="flex gap-2 pt-2">
              <Button
                size="sm"
                onClick={() => onStartIndexing(unit.id)}
                disabled={!!progress}
              >
                <Play className="h-4 w-4 mr-2" />
                {progress ? 'Indexing...' : 'Start Indexing'}
              </Button>
              <Button
                size="sm"
                variant="outline"
                onClick={() => setIsEditOpen(true)}
                disabled={!!progress}
              >
                <Edit className="h-4 w-4 mr-2" />
                Edit
              </Button>
              <Button
                size="sm"
                variant="destructive"
                onClick={() => onDelete(unit.id)}
                disabled={!!progress}
              >
                <Trash2 className="h-4 w-4 mr-2" />
                Delete
              </Button>
            </div>
          </div>
        </CardContent>
      </Card>
      <EditStorageDialog
        unit={unit}
        isOpen={isEditOpen}
        onOpenChange={setIsEditOpen}
      />
    </>
  )
}
