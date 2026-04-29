import { Badge } from '@/components/ui/badge'
import {
  File,
  Folder,
  FileCode,
  FileText,
  FileImage,
  FileVideo,
  FileAudio,
  FileArchive,
  Database,
  FileSpreadsheet,
  FileJson,
  Settings,
  HardDrive,
  Cloud
} from 'lucide-react'
import type { SearchResult } from '@/types/search'
import { openFile } from '@/services/fileOpen'

interface FileItemProps {
  result: SearchResult
  onFolderClick?: (fileId: number) => void
  viewMode?: 'grid' | 'list'
}

export function FileItem({ result, onFolderClick, viewMode = 'list' }: FileItemProps) {
  const { file, storage_unit_name, storage_unit_type } = result

  const formatSize = (bytes: number): string => {
    if (bytes === 0) return '0 B'
    const k = 1024
    const sizes = ['B', 'KB', 'MB', 'GB']
    const i = Math.floor(Math.log(bytes) / Math.log(k))
    return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`
  }

  const formatDate = (dateStr: string): string => {
    return new Date(dateStr).toLocaleDateString()
  }

  const getFileIcon = (extension: string | null) => {
    if (!extension) return { Icon: File, color: 'text-gray-500' }

    const ext = extension.toLowerCase()

    const iconMap: Record<string, { Icon: typeof File; color: string }> = {
      js: { Icon: FileCode, color: 'text-yellow-500' },
      lua: { Icon: FileCode, color: 'text-blue-500' },
      jsx: { Icon: FileCode, color: 'text-yellow-500' },
      ts: { Icon: FileCode, color: 'text-blue-500' },
      tsx: { Icon: FileCode, color: 'text-blue-500' },
      py: { Icon: FileCode, color: 'text-blue-600' },
      java: { Icon: FileCode, color: 'text-orange-600' },
      cpp: { Icon: FileCode, color: 'text-blue-700' },
      c: { Icon: FileCode, color: 'text-blue-700' },
      go: { Icon: FileCode, color: 'text-cyan-500' },
      rs: { Icon: FileCode, color: 'text-orange-500' },
      rb: { Icon: FileCode, color: 'text-red-500' },
      php: { Icon: FileCode, color: 'text-purple-500' },
      html: { Icon: FileCode, color: 'text-orange-500' },
      css: { Icon: FileCode, color: 'text-blue-400' },
      scss: { Icon: FileCode, color: 'text-pink-500' },
      json: { Icon: FileJson, color: 'text-yellow-600' },
      xml: { Icon: FileCode, color: 'text-orange-400' },
      yaml: { Icon: FileCode, color: 'text-red-400' },
      yml: { Icon: FileCode, color: 'text-red-400' },
      md: { Icon: FileText, color: 'text-gray-600' },
      txt: { Icon: FileText, color: 'text-gray-600' },
      pdf: { Icon: FileText, color: 'text-red-600' },
      doc: { Icon: FileText, color: 'text-blue-600' },
      docx: { Icon: FileText, color: 'text-blue-600' },
      png: { Icon: FileImage, color: 'text-green-500' },
      jpg: { Icon: FileImage, color: 'text-green-500' },
      jpeg: { Icon: FileImage, color: 'text-green-500' },
      gif: { Icon: FileImage, color: 'text-green-500' },
      svg: { Icon: FileImage, color: 'text-purple-500' },
      webp: { Icon: FileImage, color: 'text-green-500' },
      mp4: { Icon: FileVideo, color: 'text-purple-600' },
      avi: { Icon: FileVideo, color: 'text-purple-600' },
      mov: { Icon: FileVideo, color: 'text-purple-600' },
      mkv: { Icon: FileVideo, color: 'text-purple-600' },
      mp3: { Icon: FileAudio, color: 'text-pink-600' },
      wav: { Icon: FileAudio, color: 'text-pink-600' },
      flac: { Icon: FileAudio, color: 'text-pink-600' },
      zip: { Icon: FileArchive, color: 'text-yellow-700' },
      rar: { Icon: FileArchive, color: 'text-yellow-700' },
      '7z': { Icon: FileArchive, color: 'text-yellow-700' },
      tar: { Icon: FileArchive, color: 'text-yellow-700' },
      gz: { Icon: FileArchive, color: 'text-yellow-700' },
      sql: { Icon: Database, color: 'text-orange-600' },
      db: { Icon: Database, color: 'text-orange-600' },
      sqlite: { Icon: Database, color: 'text-orange-600' },
      csv: { Icon: FileSpreadsheet, color: 'text-green-600' },
      xlsx: { Icon: FileSpreadsheet, color: 'text-green-600' },
      xls: { Icon: FileSpreadsheet, color: 'text-green-600' },
      config: { Icon: Settings, color: 'text-gray-600' },
      env: { Icon: Settings, color: 'text-gray-600' },
      toml: { Icon: Settings, color: 'text-gray-600' },
      ini: { Icon: Settings, color: 'text-gray-600' },
    }

    return iconMap[ext] || { Icon: File, color: 'text-gray-500' }
  }

  const getStorageIcon = (storageType: string) => {
    if (storageType === 'gdrive') {
      return { Icon: Cloud, color: 'text-blue-400' }
    }
    return { Icon: HardDrive, color: 'text-gray-400' }
  }

  const handleClick = () => {
    if (file.is_directory && onFolderClick) {
      onFolderClick(file.id)
    }
  }

  const handleOpenFile = async (e: React.MouseEvent) => {
    e.stopPropagation()
    if (!file.is_directory) {
      try {
        await openFile(result)
      } catch (error) {
        console.error('Failed to open file:', error)
      }
    }
  }

  const handleDoubleClick = () => {
    if (!file.is_directory) {
      handleOpenFile({ stopPropagation: () => {} } as React.MouseEvent)
    }
  }

  const { Icon, color } = file.is_directory
    ? { Icon: Folder, color: 'text-blue-500' }
    : getFileIcon(file.file_extension)

  const storageIcon = getStorageIcon(storage_unit_type)

  if (viewMode === 'grid') {
    return (
      <div
        className={`group flex flex-col items-center p-5 hover:bg-accent/30 rounded-xl transition-all duration-300 border border-white/5 backdrop-blur-sm hover:border-primary/30 hover:shadow-xl hover:shadow-primary/10 hover:-translate-y-1 ${
          file.is_directory && onFolderClick ? 'cursor-pointer' : ''
        } ${!file.is_directory ? 'cursor-pointer' : ''}`}
        onClick={handleClick}
        onDoubleClick={handleDoubleClick}
      >
        <div className="relative mb-4">
          <div
            className="cursor-pointer transition-transform duration-300 group-hover:scale-110 p-3 rounded-lg bg-gradient-to-br from-background/50 to-background/30 shadow-lg"
            onClick={!file.is_directory ? handleOpenFile : undefined}
          >
            <Icon className={`h-12 w-12 ${color}`} />
          </div>
          <div className="absolute -top-1 -right-1 p-1 rounded-full bg-background/90 border border-white/10 shadow-sm">
            <storageIcon.Icon className={`h-3 w-3 ${storageIcon.color}`} />
          </div>
        </div>
        <div className="w-full text-center space-y-2">
          <div className="flex items-center justify-center gap-2 flex-wrap">
            <h3 className="font-medium truncate max-w-full">{file.file_name}</h3>
            {file.file_extension && (
              <Badge variant="outline" className="text-xs">
                {file.file_extension}
              </Badge>
            )}
          </div>
          <div className="text-xs text-muted-foreground font-medium">
            {formatSize(file.size_bytes)}
          </div>
        </div>
      </div>
    )
  }

  return (
    <div
      className={`group flex items-start gap-4 p-4 hover:bg-accent/30 rounded-xl transition-all duration-300 border border-white/5 backdrop-blur-sm hover:border-primary/30 hover:shadow-lg hover:shadow-primary/5 ${
        file.is_directory && onFolderClick ? 'cursor-pointer' : ''
      } ${!file.is_directory ? 'cursor-pointer' : ''}`}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
    >
      <div className="relative mt-1">
        <div
          className="cursor-pointer transition-transform duration-300 group-hover:scale-110 p-2 rounded-lg bg-gradient-to-br from-background/50 to-background/30"
          onClick={!file.is_directory ? handleOpenFile : undefined}
        >
          <Icon className={`h-6 w-6 ${color}`} />
        </div>
        <div className="absolute -top-0.5 -right-0.5 p-0.5 rounded-full bg-background/90 border border-white/10 shadow-sm">
          <storageIcon.Icon className={`h-2.5 w-2.5 ${storageIcon.color}`} />
        </div>
      </div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2 mb-1">
          <h3 className="font-semibold truncate">{file.file_name}</h3>
          {file.file_extension && (
            <Badge variant="outline" className="text-xs">
              {file.file_extension}
            </Badge>
          )}
        </div>
        <p className="text-sm text-muted-foreground truncate mb-2">{file.file_path}</p>
        <div className="flex items-center gap-3 text-xs text-muted-foreground">
          <div className="flex items-center gap-1.5">
            <storageIcon.Icon className={`h-3 w-3 ${storageIcon.color}`} />
            <span className="font-medium">{storage_unit_name}</span>
          </div>
          <span className="opacity-50">•</span>
          <span>{formatSize(file.size_bytes)}</span>
          <span className="opacity-50">•</span>
          <span>{formatDate(file.modified_at)}</span>
          <span className="opacity-50">•</span>
          <span>{file.permissions}</span>
        </div>
      </div>
    </div>
  )
}
