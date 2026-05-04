import { useMemo, useState } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Progress } from '@/components/ui/progress'
import { Switch } from '@/components/ui/switch'
import { Label } from '@/components/ui/label'
import { Trash2, Play, Edit, CheckCircle2, AlertCircle } from 'lucide-react'
import type { StorageUnit } from '@/types/storage'
import type { IndexingProgress } from '@/types/storage'
import { EditStorageDialog } from './EditStorageDialog'
import { useWatcher } from '@/hooks/useWatcher'

interface StorageCardProps {
  unit: StorageUnit
  progress?: IndexingProgress
  onDelete: (id: number) => void
  onStartIndexing: (id: number) => void
}

export function StorageCard({ unit, progress, onDelete, onStartIndexing }: StorageCardProps) {
  const [isEditOpen, setIsEditOpen] = useState(false)
  const { toggleWatcher, recentChanges } = useWatcher(unit.id)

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

  const indexButtonText = useMemo(() => {
    if (unit.last_indexed_at) {
      return 'Re-index'
    }
    return progress ? 'Indexing...' : 'Start indexing'
  }, [progress, unit.last_indexed_at])

  return (
    <>
      <Card className="hover-lift overflow-hidden">
        <div className="absolute inset-0 bg-gradient-to-br from-primary/5 via-transparent to-accent/5 pointer-events-none opacity-0 hover:opacity-100 transition-opacity duration-500" />
        <CardHeader className="relative">
          <div className="flex items-start justify-between">
            <div className="flex-1">
              <CardTitle className="text-xl mb-2">{unit.name}</CardTitle>
              <p className="text-sm text-muted-foreground font-mono bg-muted/30 rounded-md px-2 py-1 inline-block">
                {unit.root_path}
              </p>
            </div>
            <div className="ml-4">
              {getStatusBadge()}
            </div>
          </div>
        </CardHeader>
        <CardContent className="relative">
          <div className="space-y-4">
            <div className="grid grid-cols-2 gap-3">
              <div className="text-sm p-3 rounded-lg bg-muted/30 backdrop-blur-sm border border-white/5">
                <span className="text-muted-foreground block mb-1 text-xs">Connector</span>
                <span className="font-semibold">{unit.connector_type}</span>
              </div>
              <div className="text-sm p-3 rounded-lg bg-muted/30 backdrop-blur-sm border border-white/5">
                <span className="text-muted-foreground block mb-1 text-xs">Last indexed</span>
                <span className="font-semibold">{formatDate(unit.last_indexed_at)}</span>
              </div>
            </div>

            <div className="flex items-center justify-between p-3 rounded-lg bg-muted/30 backdrop-blur-sm border border-white/5">
              <div className="flex items-center gap-2">
                {unit.is_available ? (
                  <>
                    <CheckCircle2 className="h-4 w-4 text-green-500" />
                    <span className="text-sm font-medium">Available</span>
                  </>
                ) : (
                  <>
                    <AlertCircle className="h-4 w-4 text-destructive" />
                    <span className="text-sm font-medium">Unavailable</span>
                    {unit.availability_error && (
                      <span className="text-xs text-muted-foreground">({unit.availability_error})</span>
                    )}
                  </>
                )}
              </div>
              {unit.connector_type === 'local' && (
                <div className="flex items-center gap-2">
                  <Label htmlFor={`watcher-${unit.id}`} className="text-sm cursor-pointer">
                    File Watcher
                  </Label>
                  <Switch
                    id={`watcher-${unit.id}`}
                    checked={unit.watcher_enabled}
                    disabled={!unit.is_available || !!progress}
                    onCheckedChange={(checked: boolean) => {
                      toggleWatcher.mutate({ storageUnitId: unit.id, enabled: checked })
                    }}
                  />
                </div>
              )}
            </div>

            {recentChanges.length > 0 && (
              <div className="text-xs text-muted-foreground p-2 rounded-lg bg-primary/10 border border-primary/20">
                +{recentChanges.reduce((sum, change) => sum + change.count, 0)} files updated recently
              </div>
            )}

            {progress && (
              <div className="space-y-2 p-3 rounded-lg bg-primary/10 border border-primary/20">
                <Progress value={getProgressPercentage()} className="h-2" />
                <div className="text-xs text-muted-foreground font-medium">
                  {progress.indexed_files} files indexed
                </div>
              </div>
            )}

            <div className="flex gap-2 pt-2">
              <Button
                size="sm"
                onClick={() => onStartIndexing(unit.id)}
                disabled={!!progress || !unit.is_available}
                className="flex-1"
                title={!unit.is_available ? unit.availability_error || 'Storage unavailable' : ''}
              >
                <Play className="h-4 w-4 mr-2" />
                {indexButtonText}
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
                <Trash2 className="h-4 w-4" />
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
