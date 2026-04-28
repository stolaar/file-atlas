import { useState, useEffect, useCallback } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { FolderOpen, X } from 'lucide-react'
import * as storageService from '@/services/storage'
import { useQueryClient, useQuery } from '@tanstack/react-query'
import { listGoogleAccounts } from '@/services/auth'
import type { GoogleAccount } from '@/types/auth'
import type { StorageUnit, ExcludedPath } from '@/types/storage'

interface EditStorageDialogProps {
  unit: StorageUnit
  isOpen: boolean
  onOpenChange: (open: boolean) => void
  onUpdate?: () => void
}

export function EditStorageDialog({ unit, isOpen, onOpenChange, onUpdate }: EditStorageDialogProps) {
  const queryClient = useQueryClient()
  const connectorType = unit.connector_type as 'local' | 'gdrive'
  const [name, setName] = useState(unit.name)
  const [rootPath, setRootPath] = useState(unit.root_path)
  const [excludePatterns, setExcludePatterns] = useState<ExcludedPath[]>([])
  const [newPattern, setNewPattern] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [isLoadingPatterns, setIsLoadingPatterns] = useState(false)
  const [selectedAccountId, setSelectedAccountId] = useState<number | null>(null)
  const [selectedFolderId, setSelectedFolderId] = useState<string>('')
  const [selectedFolderName, setSelectedFolderName] = useState<string>('')

  const { data: googleAccounts = [] } = useQuery<GoogleAccount[]>({
    queryKey: ['googleAccounts'],
    queryFn: listGoogleAccounts,
    enabled: connectorType === 'gdrive',
  })

  const loadExcludePatterns = useCallback(async () => {
    setIsLoadingPatterns(true)
    try {
      const patterns = await storageService.getExcludedPaths(unit.id)
      setExcludePatterns(patterns)
    } catch (error) {
      console.error('Failed to load excluded paths:', error)
    } finally {
      setIsLoadingPatterns(false)
    }
  }, [unit.id])

  useEffect(() => {
    if (isOpen) {
      setName(unit.name)
      setRootPath(unit.root_path)

      if (connectorType === 'gdrive') {
        try {
          const config = JSON.parse(unit.config)
          setSelectedAccountId(config.google_account_id || null)
          setSelectedFolderId(config.folder_id || '')
          setSelectedFolderName(config.folder_name || '')
        } catch (error) {
          console.error('Failed to parse config:', error)
        }
      } else {
        loadExcludePatterns()
      }
    }
  }, [isOpen, unit.id, unit.name, unit.root_path, unit.config, connectorType, loadExcludePatterns])

  const handleBrowse = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
    })

    if (selected && typeof selected === 'string') {
      setRootPath(selected)
    }
  }

  const handleAddPattern = async (value?: string) => {
    if (value?.trim() || newPattern.trim()) {
      console.log("val or new pat", value, newPattern)
      try {
        const pattern = await storageService.addExcludedPath(unit.id, value?.trim() || newPattern.trim())
        setExcludePatterns((prev) => [...prev, pattern])
        setNewPattern('')
        await queryClient.invalidateQueries({ queryKey: ['storage-units'] })
      } catch (error) {
        console.error('Failed to add excluded path:', error)
      }
    }
  }

  const handleRemovePattern = async (id: number) => {
    try {
      await storageService.removeExcludedPath(id)
      setExcludePatterns(excludePatterns.filter((p) => p.id !== id))
      await queryClient.invalidateQueries({ queryKey: ['storage-units'] })
    } catch (error) {
      console.error('Failed to remove excluded path:', error)
    }
  }

  const handleSubmit = async () => {
    if (!name || isSubmitting) return
    if (connectorType === 'local' && !rootPath) return
    if (connectorType === 'gdrive' && !selectedAccountId) return

    setIsSubmitting(true)
    try {
      const updates: { name?: string; root_path?: string; config?: Record<string, unknown> } = {}

      if (name !== unit.name) {
        updates.name = name
      }

      if (connectorType === 'local') {
        if (rootPath !== unit.root_path) {
          updates.root_path = rootPath
        }
      } else if (connectorType === 'gdrive') {
        const currentConfig = JSON.parse(unit.config)
        const newConfig = {
          google_account_id: selectedAccountId,
          folder_id: selectedFolderId,
          folder_name: selectedFolderName,
        }

        if (
          currentConfig.google_account_id !== selectedAccountId ||
          currentConfig.folder_id !== selectedFolderId ||
          currentConfig.folder_name !== selectedFolderName
        ) {
          updates.config = newConfig
        }

        if (selectedFolderId !== unit.root_path) {
          updates.root_path = selectedFolderId
        }
      }

      if (Object.keys(updates).length > 0) {
        await storageService.updateStorageUnit(unit.id, updates)
      }

      await queryClient.invalidateQueries({ queryKey: ['storage-units'] })

      onOpenChange(false)
      onUpdate?.()
    } catch (error) {
      console.error('Failed to update storage unit:', error)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <Dialog open={isOpen} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Edit Storage Unit</DialogTitle>
          <DialogDescription>
            Update the storage unit settings and manage excluded paths.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <label className="text-sm font-medium">Connector Type</label>
            <div className="px-3 py-2 border rounded-md bg-muted text-sm">
              {connectorType === 'local' ? 'Local Storage' : 'Google Drive'}
            </div>
          </div>

          <div className="space-y-2">
            <label htmlFor="name" className="text-sm font-medium">
              Name
            </label>
            <Input
              id="name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="My Documents"
            />
          </div>

          {connectorType === 'local' ? (
            <>
              <div className="space-y-2">
                <label htmlFor="path" className="text-sm font-medium">
                  Directory Path
                </label>
                <div className="flex gap-2">
                  <Input
                    id="path"
                    value={rootPath}
                    onChange={(e) => setRootPath(e.target.value)}
                    placeholder="/path/to/directory"
                    readOnly
                  />
                  <Button variant="outline" onClick={handleBrowse}>
                    <FolderOpen className="h-4 w-4" />
                  </Button>
                </div>
              </div>

              <div className="space-y-2">
                <label className="text-sm font-medium">
                  Exclude Patterns
                </label>
                <div className="text-xs text-muted-foreground mb-2">
                  Use patterns like "*/node_modules" to exclude folders matching the pattern
                </div>
                {isLoadingPatterns ? (
                  <div className="text-sm text-muted-foreground">Loading patterns...</div>
                ) : (
                  <div className="space-y-2">
                    {excludePatterns.map((pattern) => (
                      <div key={pattern.id} className="flex items-center gap-2">
                        <Input value={pattern.path_pattern} readOnly className="flex-1" />
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => handleRemovePattern(pattern.id)}
                        >
                          <X className="h-4 w-4" />
                        </Button>
                      </div>
                    ))}
                    <div className="flex gap-2">
                      <Input
                        value={newPattern}
                        onChange={(e) => setNewPattern(e.target.value)}
                        placeholder="*/.cache"
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') {
                            handleAddPattern(e.currentTarget.value)
                          }
                        }}
                      />
                      <Button variant="outline" onClick={() => handleAddPattern()}>
                        Add
                      </Button>
                    </div>
                  </div>
                )}
              </div>
            </>
          ) : (
            <>
              <div className="space-y-2">
                <label htmlFor="account" className="text-sm font-medium">
                  Google Account
                </label>
                {googleAccounts.length === 0 ? (
                  <div className="text-sm text-muted-foreground">
                    No Google accounts configured. Please go to Settings to add one.
                  </div>
                ) : (
                  <select
                    id="account"
                    value={selectedAccountId || ''}
                    onChange={(e) => setSelectedAccountId(Number(e.target.value))}
                    className="w-full px-3 py-2 border rounded-md"
                  >
                    <option value="">Select an account</option>
                    {googleAccounts.map((account) => (
                      <option key={account.id} value={account.id}>
                        {account.email}
                      </option>
                    ))}
                  </select>
                )}
              </div>

              <div className="space-y-2">
                <label htmlFor="folderId" className="text-sm font-medium">
                  Folder ID
                </label>
                <Input
                  id="folderId"
                  value={selectedFolderId}
                  onChange={(e) => setSelectedFolderId(e.target.value)}
                  placeholder="1rhzHuLM5m1dfIUFnP-aqj4m0oHXlIcJJ"
                />
              </div>

              <div className="space-y-2">
                <label htmlFor="folderName" className="text-sm font-medium">
                  Folder Name
                </label>
                <Input
                  id="folderName"
                  value={selectedFolderName}
                  onChange={(e) => setSelectedFolderName(e.target.value)}
                  placeholder="My Drive"
                />
              </div>
            </>
          )}
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button
            onClick={handleSubmit}
            disabled={
              !name ||
              (connectorType === 'local' && !rootPath) ||
              (connectorType === 'gdrive' && !selectedAccountId) ||
              isSubmitting
            }
          >
            Update Storage
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
