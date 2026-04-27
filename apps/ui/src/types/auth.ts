export interface GoogleAccount {
  id: number
  email: string
  created_at: string
  updated_at: string
}

export interface GoogleDriveFolder {
  id: string
  name: string
  parent_id: string | null
}

export interface OAuthStartResponse {
  auth_url: string
  state: string
}
