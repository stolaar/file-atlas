import { useState, useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import * as watcherService from '@/services/watcher'
import type { WatcherStatus, StorageAvailability, FileChangeEvent } from '@/types/storage'

export function useWatcher(storageUnitId?: number) {
  const [watcherStatus, setWatcherStatus] = useState<Map<number, WatcherStatus>>(new Map())
  const [availability, setAvailability] = useState<Map<number, StorageAvailability>>(new Map())
  const [recentChanges, setRecentChanges] = useState<FileChangeEvent[]>([])
  const queryClient = useQueryClient()

  useEffect(() => {
    const unlistenStatus = listen<WatcherStatus>('watcher-status-changed', (event) => {
      setWatcherStatus((prev) => {
        const next = new Map(prev)
        next.set(event.payload.storage_unit_id, event.payload)
        return next
      })
    })

    const unlistenAvailability = listen<StorageAvailability>('storage-availability-changed', (event) => {
      setAvailability((prev) => {
        const next = new Map(prev)
        next.set(event.payload.storage_unit_id, event.payload)
        return next
      })
      queryClient.invalidateQueries({ queryKey: ['storage-units'] })
    })

    const unlistenChanges = listen<FileChangeEvent>('file-changed', (event) => {
      if (!storageUnitId || event.payload.storage_unit_id === storageUnitId) {
        setRecentChanges((prev) => [...prev, event.payload].slice(-10))
        queryClient.invalidateQueries({ queryKey: ['recent-files'] })
      }
    })

    return () => {
      unlistenStatus.then((fn) => fn())
      unlistenAvailability.then((fn) => fn())
      unlistenChanges.then((fn) => fn())
    }
  }, [queryClient, storageUnitId])

  const toggleWatcher = useMutation({
    mutationFn: ({ storageUnitId, enabled }: { storageUnitId: number; enabled: boolean }) =>
      watcherService.toggleFileWatcher(storageUnitId, enabled),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['storage-units'] })
    },
  })

  const checkAvailability = useMutation({
    mutationFn: (storageUnitId: number) => watcherService.checkStorageAvailability(storageUnitId),
  })

  return {
    watcherStatus,
    availability,
    recentChanges,
    toggleWatcher,
    checkAvailability,
  }
}
