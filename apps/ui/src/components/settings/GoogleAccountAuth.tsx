import { useState } from 'react'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { startGoogleOAuth, uploadServiceAccount } from '@/services/auth'
import { open } from '@tauri-apps/plugin-dialog'

export function GoogleAccountAuth() {
  const [isAuthenticating, setIsAuthenticating] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const queryClient = useQueryClient()

  const oauthMutation = useMutation({
    mutationFn: async () => {
      return await startGoogleOAuth()
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['googleAccounts'] })
      setError(null)
      setIsAuthenticating(false)
    },
    onError: (err: Error) => {
      setError(err.message)
      setIsAuthenticating(false)
    },
  })

  const uploadMutation = useMutation({
    mutationFn: async (jsonContent: string) => {
      return uploadServiceAccount(jsonContent)
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['googleAccounts'] })
      setError(null)
    },
    onError: (err: Error) => {
      setError(err.message)
    },
  })

  const handleOAuthClick = async () => {
    setIsAuthenticating(true)
    setError(null)
    try {
      await oauthMutation.mutateAsync()
    } finally {
      setIsAuthenticating(false)
    }
  }

  const handleUploadServiceAccount = async () => {
    setError(null)
    try {
      const filePath = await open({
        filters: [{ name: 'JSON', extensions: ['json'] }],
      })

      if (filePath && typeof filePath === 'string') {
        const response = await fetch(`file://${filePath}`)
        const jsonContent = await response.text()
        await uploadMutation.mutateAsync(jsonContent)
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to upload service account')
    }
  }

  return (
    <div className="border rounded-lg p-4 space-y-4">
      <h4 className="font-medium">Add Google Account</h4>

      <div className="flex gap-2">
        <button
          onClick={handleOAuthClick}
          disabled={isAuthenticating || oauthMutation.isPending}
          className="px-4 py-2 bg-primary text-primary-foreground rounded-md hover:bg-primary/90 disabled:opacity-50"
        >
          {isAuthenticating ? 'Authenticating...' : 'Authenticate with OAuth'}
        </button>

        <button
          onClick={handleUploadServiceAccount}
          disabled={uploadMutation.isPending}
          className="px-4 py-2 bg-secondary text-secondary-foreground rounded-md hover:bg-secondary/90 disabled:opacity-50"
        >
          Upload Service Account JSON
        </button>
      </div>

      {error && (
        <div className="text-sm text-red-600 dark:text-red-400">
          Error: {error}
        </div>
      )}

      {(oauthMutation.isPending || uploadMutation.isPending) && (
        <div className="text-sm text-muted-foreground">
          Processing...
        </div>
      )}
    </div>
  )
}
