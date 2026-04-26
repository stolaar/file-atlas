import { invoke } from '@tauri-apps/api/core'
import type { StorageUnit, CreateStorageUnit, UpdateStorageUnit, ExcludedPath } from '@/types/storage'

export async function listStorageUnits(): Promise<StorageUnit[]> {
  return invoke('list_storage_units')
}

export async function createStorageUnit(data: CreateStorageUnit): Promise<StorageUnit> {
  return invoke('create_storage_unit', { data })
}

export async function updateStorageUnit(id: number, data: UpdateStorageUnit): Promise<StorageUnit> {
  return invoke('update_storage_unit', { id, data })
}

export async function deleteStorageUnit(id: number): Promise<void> {
  return invoke('delete_storage_unit', { id })
}

export async function getExcludedPaths(storageUnitId: number): Promise<ExcludedPath[]> {
  return invoke('get_excluded_paths', { storageUnitId })
}

export async function addExcludedPath(storageUnitId: number, pathPattern: string): Promise<ExcludedPath> {
  return invoke('add_excluded_path', { storageUnitId, pathPattern })
}

export async function removeExcludedPath(id: number): Promise<void> {
  return invoke('remove_excluded_path', { id })
}
