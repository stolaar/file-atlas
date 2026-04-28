import { useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Plus, FolderOpen, X } from 'lucide-react'
import * as storageService from '@/services/storage'
import { useQueryClient, useQuery } from '@tanstack/react-query'
import { listGoogleAccounts } from '@/services/auth'
import type { GoogleAccount } from '@/types/auth'

interface AddStorageDialogProps {
  onAdd?: () => void
}

export function AddStorageDialog({ onAdd }: AddStorageDialogProps) {
  const queryClient = useQueryClient()
  const [isOpen, setIsOpen] = useState(false)
  const [connectorType, setConnectorType] = useState<'local' | 'gdrive'>('local')
  const [name, setName] = useState('')
  const [rootPath, setRootPath] = useState('')
  const [excludePatterns, setExcludePatterns] = useState<string[]>(['*/node_modules', '*/.git'])
  const [newPattern, setNewPattern] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [selectedAccountId, setSelectedAccountId] = useState<number | null>(null)
  const [selectedFolderId, setSelectedFolderId] = useState<string>('')
  const [selectedFolderName, setSelectedFolderName] = useState<string>('')

  const { data: googleAccounts = [] } = useQuery<GoogleAccount[]>({
    queryKey: ['googleAccounts'],
    queryFn: listGoogleAccounts,
    enabled: connectorType === 'gdrive',
  })

  const handleBrowse = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
    })

    if (selected && typeof selected === 'string') {
      setRootPath(selected)
      if (!name) {
        const folderName = selected.split('/').pop() || selected.split('\\').pop() || 'Storage'
        setName(folderName)
      }
    }
  }

  const handleAddPattern = () => {
    if (newPattern.trim()) {
      setExcludePatterns((prev) => [...prev, newPattern.trim()])
      setNewPattern('')
    }
  }

  const handleRemovePattern = (index: number) => {
    setExcludePatterns(excludePatterns.filter((_, i) => i !== index))
  }

  const handleSubmit = async () => {
    if (connectorType === 'local' && (!name || !rootPath)) return
    if (connectorType === 'gdrive' && (!name || !selectedAccountId)) return
    if (isSubmitting) return

    setIsSubmitting(true)
    try {
      let config = {}
      let finalRootPath = rootPath

      if (connectorType === 'gdrive') {
        config = {
          google_account_id: selectedAccountId,
          folder_id: selectedFolderId,
          folder_name: selectedFolderName,
        }
        finalRootPath = selectedFolderId
      }

      const storageUnit = await storageService.createStorageUnit({
        name,
        connector_type: connectorType,
        root_path: finalRootPath,
        config,
      })

      if (connectorType === 'local' && excludePatterns.length > 0) {
        for (const pattern of excludePatterns) {
          try {
            await storageService.addExcludedPath(storageUnit.id, pattern)
          } catch (error) {
            console.error('Failed to add excluded path:', error)
          }
        }
      }

      await queryClient.invalidateQueries({ queryKey: ['storage-units'] })

      setName('')
      setRootPath('')
      setExcludePatterns(['*/node_modules', '*/.git'])
      setNewPattern('')
      setSelectedAccountId(null)
      setSelectedFolderId('')
      setSelectedFolderName('')
      setConnectorType('local')
      setIsOpen(false)

      onAdd?.()
    } catch (error) {
      console.error('Failed to create storage unit:', error)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <Dialog open={isOpen} onOpenChange={setIsOpen}>
      <DialogTrigger asChild>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Add Storage
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Add Storage Unit</DialogTitle>
          <DialogDescription>
            Connect a local directory or Google Drive folder to index and search its files.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <label className="text-sm font-medium">Connector Type</label>
            <div className="flex gap-2">
              <button
                onClick={() => setConnectorType('local')}
                className={`flex-1 px-4 py-2 rounded-md border ${connectorType === 'local'
                  ? 'bg-primary text-primary-foreground'
                  : 'bg-background'
                  }`}
              >
                Local Storage
              </button>
              <button
                onClick={() => setConnectorType('gdrive')}
                className={`flex-1 px-4 py-2 rounded-md border ${connectorType === 'gdrive'
                  ? 'bg-primary text-primary-foreground'
                  : 'bg-background'
                  }`}
              >
                Google Drive
              </button>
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
          {connectorType === 'local' && (
            <div className="space-y-2">
              <label className="text-sm font-medium">
                Exclude Patterns
              </label>
              <div className="text-xs text-muted-foreground mb-2">
                Use patterns like "*/node_modules" to exclude folders matching the pattern
              </div>
              <div className="space-y-2">
                {excludePatterns.map((pattern, index) => (
                  <div key={index} className="flex items-center gap-2">
                    <Input value={pattern} readOnly className="flex-1" />
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => handleRemovePattern(index)}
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
                        handleAddPattern()
                      }
                    }}
                  />
                  <Button variant="outline" onClick={handleAddPattern}>
                    Add
                  </Button>
                </div>
              </div>
            </div>
          )}
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => setIsOpen(false)}>
            Cancel
          </Button>
          <Button
            onClick={handleSubmit}
            disabled={
              !name ||
              (connectorType === 'local' && !rootPath) ||
              (connectorType === 'gdrive' && !selectedAccountId)
            }
          >
            Add Storage
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
