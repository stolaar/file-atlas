import { useState, useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import * as indexingService from '@/services/indexing'
import type { IndexingProgress } from '@/types/storage'

export function useIndexing() {
  const [progress, setProgress] = useState<Map<number, IndexingProgress>>(new Map())
  const queryClient = useQueryClient()

  useEffect(() => {
    const unlisten = listen<IndexingProgress>('indexing-progress', (event) => {
      setProgress((prev) => {
        const next = new Map(prev)
        next.set(event.payload.storage_unit_id, event.payload)
        return next
      })

      if (event.payload.indexed_files === event.payload.total_files) {
        queryClient.invalidateQueries({ queryKey: ['storage-units'] })
      }
      if (event.payload.current_path === "Completed") {
        setProgress(new Map());
      }
    })

    return () => {
      unlisten.then((fn) => fn())
    }
  }, [queryClient])

  const startIndexing = useMutation({
    mutationFn: (storageUnitId: number) => indexingService.startIndexing(storageUnitId),
  })

  return {
    progress,
    startIndexing,
  }
}
