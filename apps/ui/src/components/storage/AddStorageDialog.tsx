import { useState } from 'react'
// @ts-ignore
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
import { useQueryClient } from '@tanstack/react-query'

interface AddStorageDialogProps {
  onAdd?: () => void
}

export function AddStorageDialog({ onAdd }: AddStorageDialogProps) {
  const queryClient = useQueryClient()
  const [isOpen, setIsOpen] = useState(false)
  const [name, setName] = useState('')
  const [rootPath, setRootPath] = useState('')
  const [excludePatterns, setExcludePatterns] = useState<string[]>(['*/node_modules', '*/.git'])
  const [newPattern, setNewPattern] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)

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
    if (name && rootPath && !isSubmitting) {
      setIsSubmitting(true)
      try {
        const storageUnit = await storageService.createStorageUnit({
          name,
          connector_type: 'local',
          root_path: rootPath,
        })

        console.log("excluded patterns", excludePatterns, excludePatterns.length)
        if (excludePatterns.length > 0) {
          for (const pattern of excludePatterns) {
            try {
              console.log("add pattern")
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
        setIsOpen(false)

        onAdd?.()
      } catch (error) {
        console.error('Failed to create storage unit:', error)
      } finally {
        setIsSubmitting(false)
      }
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
            Connect a local directory to index and search its files.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-4 py-4">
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
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => setIsOpen(false)}>
            Cancel
          </Button>
          <Button onClick={handleSubmit} disabled={!name || !rootPath}>
            Add Storage
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
