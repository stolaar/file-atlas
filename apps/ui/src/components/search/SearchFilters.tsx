import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { Checkbox } from '@/components/ui/checkbox'
import { ChevronDown, X } from 'lucide-react'
import { useStorageUnits } from '@/hooks/useStorageUnits'
import type { SearchFilters } from '@/types/search'

interface SearchFiltersProps {
  filters: Partial<SearchFilters>
  onFiltersChange: (filters: Partial<SearchFilters>) => void
}

const FILE_EXTENSION_PRESETS = [
  {
    label: 'Documents',
    extensions: ['pdf', 'doc', 'docx', 'txt', 'md', 'odt', 'rtf'],
  },
  {
    label: 'Images',
    extensions: ['jpg', 'jpeg', 'png', 'gif', 'svg', 'webp', 'bmp', 'ico'],
  },
  {
    label: 'Code',
    extensions: ['js', 'ts', 'tsx', 'jsx', 'py', 'rs', 'go', 'java', 'cpp', 'c', 'h', 'hpp'],
  },
  {
    label: 'Archives',
    extensions: ['zip', 'tar', 'gz', 'rar', '7z', 'bz2'],
  },
  {
    label: 'Media',
    extensions: ['mp4', 'mp3', 'avi', 'mkv', 'mov', 'wav', 'flac'],
  },
]

export function SearchFilters({ filters, onFiltersChange }: SearchFiltersProps) {
  const { data: storageUnits, isLoading: isLoadingStorageUnits } = useStorageUnits()
  const [customExtension, setCustomExtension] = useState('')

  const activeFilterCount =
    (filters.storage_unit_ids?.length || 0) +
    (filters.file_extensions?.length || 0)

  const handleStorageUnitToggle = (unitId: number) => {
    const currentIds = filters.storage_unit_ids || []
    const newIds = currentIds.includes(unitId)
      ? currentIds.filter(id => id !== unitId)
      : [...currentIds, unitId]

    onFiltersChange({
      ...filters,
      storage_unit_ids: newIds.length > 0 ? newIds : undefined,
    })
  }

  const handleExtensionToggle = (extension: string) => {
    const currentExts = filters.file_extensions || []
    const newExts = currentExts.includes(extension)
      ? currentExts.filter(ext => ext !== extension)
      : [...currentExts, extension]

    onFiltersChange({
      ...filters,
      file_extensions: newExts.length > 0 ? newExts : undefined,
    })
  }

  const handlePresetToggle = (extensions: string[]) => {
    const currentExts = filters.file_extensions || []
    const allSelected = extensions.every(ext => currentExts.includes(ext))

    let newExts: string[]
    if (allSelected) {
      newExts = currentExts.filter(ext => !extensions.includes(ext))
    } else {
      const uniqueExts = new Set([...currentExts, ...extensions])
      newExts = Array.from(uniqueExts)
    }

    onFiltersChange({
      ...filters,
      file_extensions: newExts.length > 0 ? newExts : undefined,
    })
  }

  const handleAddCustomExtension = () => {
    if (!customExtension.trim()) return

    const ext = customExtension.trim().toLowerCase().replace(/^\./, '')
    const currentExts = filters.file_extensions || []

    if (!currentExts.includes(ext)) {
      onFiltersChange({
        ...filters,
        file_extensions: [...currentExts, ext],
      })
    }

    setCustomExtension('')
  }

  const handleClearAll = () => {
    onFiltersChange({
      storage_unit_ids: undefined,
      file_extensions: undefined,
    })
  }

  const isPresetSelected = (extensions: string[]) => {
    const currentExts = filters.file_extensions || []
    return extensions.every(ext => currentExts.includes(ext))
  }

  return (
    <div className="flex items-center gap-2 pb-4">
      <div className="flex items-center gap-1 text-sm text-muted-foreground">
        <span>Filters</span>
        {activeFilterCount > 0 && (
          <Badge variant="secondary" className="ml-1">
            {activeFilterCount}
          </Badge>
        )}
      </div>

      <Popover>
        <PopoverTrigger asChild>
          <Button variant="outline" size="sm" className="h-8">
            Storage Units
            <ChevronDown className="ml-1 h-4 w-4" />
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-64" align="start">
          <div className="space-y-2">
            <div className="font-medium text-sm">Storage Units</div>
            {isLoadingStorageUnits ? (
              <div className="text-sm text-muted-foreground">Loading...</div>
            ) : storageUnits && storageUnits.length > 0 ? (
              <div className="space-y-2">
                {storageUnits.map((unit) => (
                  <div key={unit.id} className="flex items-center space-x-2">
                    <Checkbox
                      id={`storage-${unit.id}`}
                      checked={filters.storage_unit_ids?.includes(unit.id) || false}
                      onCheckedChange={() => handleStorageUnitToggle(unit.id)}
                    />
                    <label
                      htmlFor={`storage-${unit.id}`}
                      className="text-sm font-normal leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70 cursor-pointer"
                    >
                      {unit.name}
                    </label>
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-sm text-muted-foreground">No storage units found</div>
            )}
          </div>
        </PopoverContent>
      </Popover>

      <Popover>
        <PopoverTrigger asChild>
          <Button variant="outline" size="sm" className="h-8">
            File Types
            <ChevronDown className="ml-1 h-4 w-4" />
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-80" align="start">
          <div className="space-y-4">
            <div className="font-medium text-sm">File Types</div>

            <div className="space-y-3">
              <div className="text-sm font-medium text-muted-foreground">Presets</div>
              {FILE_EXTENSION_PRESETS.map((preset) => (
                <div key={preset.label} className="flex items-start space-x-2">
                  <Checkbox
                    id={`preset-${preset.label}`}
                    checked={isPresetSelected(preset.extensions)}
                    onCheckedChange={() => handlePresetToggle(preset.extensions)}
                  />
                  <div className="flex-1">
                    <label
                      htmlFor={`preset-${preset.label}`}
                      className="text-sm font-medium leading-none cursor-pointer"
                    >
                      {preset.label}
                    </label>
                    <div className="text-xs text-muted-foreground mt-0.5">
                      {preset.extensions.join(', ')}
                    </div>
                  </div>
                </div>
              ))}
            </div>

            {filters.file_extensions && filters.file_extensions.length > 0 && (
              <div className="space-y-2">
                <div className="text-sm font-medium text-muted-foreground">Selected</div>
                <div className="flex flex-wrap gap-1">
                  {filters.file_extensions.map((ext) => (
                    <Badge
                      key={ext}
                      variant="secondary"
                      className="cursor-pointer"
                      onClick={() => handleExtensionToggle(ext)}
                    >
                      .{ext}
                      <X className="ml-1 h-3 w-3" />
                    </Badge>
                  ))}
                </div>
              </div>
            )}

            <div className="space-y-2">
              <div className="text-sm font-medium text-muted-foreground">Custom Extension</div>
              <div className="flex gap-2">
                <input
                  type="text"
                  placeholder="e.g., txt"
                  value={customExtension}
                  onChange={(e) => setCustomExtension(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      handleAddCustomExtension()
                    }
                  }}
                  className="flex-1 h-8 px-3 py-1 text-sm border border-input bg-background rounded-md focus:outline-none focus:ring-2 focus:ring-ring"
                />
                <Button
                  size="sm"
                  onClick={handleAddCustomExtension}
                  disabled={!customExtension.trim()}
                  className="h-8"
                >
                  Add
                </Button>
              </div>
            </div>
          </div>
        </PopoverContent>
      </Popover>

      {activeFilterCount > 0 && (
        <Button
          variant="ghost"
          size="sm"
          onClick={handleClearAll}
          className="h-8"
        >
          Clear All
        </Button>
      )}
    </div>
  )
}
