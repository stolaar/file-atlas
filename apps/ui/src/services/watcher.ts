import { invoke } from '@tauri-apps/api/core'
import type { WatcherStatus } from '@/types/storage'

export async function toggleFileWatcher(storageUnitId: number, enabled: boolean): Promise<void> {
  return invoke('toggle_file_watcher', { storageUnitId, enabled })
}

export async function checkStorageAvailability(storageUnitId: number): Promise<boolean> {
  return invoke('check_storage_availability', { storageUnitId })
}

export async function getWatcherStatus(storageUnitId: number): Promise<WatcherStatus> {
  return invoke('get_watcher_status', { storageUnitId })
}
