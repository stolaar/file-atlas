import { invoke } from '@tauri-apps/api/core'

export async function startIndexing(storageUnitId: number): Promise<void> {
  console.log({ storageUnitId })
  return invoke('start_indexing', { storageUnitId: storageUnitId })
}
