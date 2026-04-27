import { openUrl, openPath } from '@tauri-apps/plugin-opener'
import type { SearchResult } from '@/types/search'

export async function openFile(result: SearchResult): Promise<void> {
  const { file, storage_unit_type } = result

  if (file.is_directory) {
    return
  }

  switch (storage_unit_type.toLowerCase()) {
    case 'local':
      await openPath(file.file_path)
      break

    case 's3':
      openUrl(file.file_path, '_blank')
      break

    case 'google_drive':
    case 'googledrive':
    case 'gdrive':
      openUrl("https://drive.google.com/file/d/" + file.file_path + "/view")
      break

    case 'dropbox':
      openUrl(file.file_path, '_blank')
      break

    default:
      await openPath(file.file_path)
      break
  }
}
