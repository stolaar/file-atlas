import { invoke } from '@tauri-apps/api/core'
import type { GoogleAccount } from '@/types/auth'

export async function startGoogleOAuth(): Promise<number> {
  return invoke<number>('start_google_oauth')
}

export async function completeGoogleOAuth(code: string): Promise<number> {
  return invoke<number>('complete_google_oauth', { code })
}

export async function validateCredentials(accountId: number): Promise<boolean> {
  return invoke<boolean>('validate_google_credentials', { accountId })
}

export async function uploadServiceAccount(jsonContent: string): Promise<number> {
  return invoke<number>('upload_service_account', { jsonContent })
}

export async function listGoogleAccounts(): Promise<GoogleAccount[]> {
  return invoke<GoogleAccount[]>('list_google_accounts')
}

export async function deleteGoogleAccount(accountId: number): Promise<void> {
  return invoke<void>('delete_google_account', { accountId })
}
