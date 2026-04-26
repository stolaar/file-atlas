import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import * as storageService from '@/services/storage'
import type { CreateStorageUnit } from '@/types/storage'

export function useStorageUnits() {
  return useQuery({
    queryKey: ['storage-units'],
    queryFn: storageService.listStorageUnits,
  })
}

export function useCreateStorageUnit() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateStorageUnit) => storageService.createStorageUnit(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['storage-units'] })
    },
  })
}

export function useDeleteStorageUnit() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: number) => storageService.deleteStorageUnit(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['storage-units'] })
    },
  })
}

export function useExcludedPaths(storageUnitId: number) {
  return useQuery({
    queryKey: ['excluded-paths', storageUnitId],
    queryFn: () => storageService.getExcludedPaths(storageUnitId),
    enabled: !!storageUnitId,
  })
}

export function useAddExcludedPath() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ storageUnitId, pathPattern }: { storageUnitId: number; pathPattern: string }) =>
      storageService.addExcludedPath(storageUnitId, pathPattern),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: ['excluded-paths', variables.storageUnitId] })
    },
  })
}

export function useRemoveExcludedPath() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id }: { id: number; storageUnitId: number }) =>
      storageService.removeExcludedPath(id),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: ['excluded-paths', variables.storageUnitId] })
    },
  })
}
