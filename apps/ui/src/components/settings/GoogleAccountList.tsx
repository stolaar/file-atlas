import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { listGoogleAccounts, deleteGoogleAccount, validateCredentials } from '@/services/auth'
import type { GoogleAccount } from '@/types/auth'

export function GoogleAccountList() {
  const queryClient = useQueryClient()

  const { data: accounts = [], isLoading } = useQuery<GoogleAccount[]>({
    queryKey: ['googleAccounts'],
    queryFn: listGoogleAccounts,
  })

  const deleteMutation = useMutation({
    mutationFn: deleteGoogleAccount,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['googleAccounts'] })
    },
  })

  const validateMutation = useMutation({
    mutationFn: validateCredentials,
  })

  const handleDelete = async (accountId: number, email: string) => {
    if (confirm(`Are you sure you want to remove the account ${email}?`)) {
      await deleteMutation.mutateAsync(accountId)
    }
  }

  const handleTestConnection = async (accountId: number) => {
    try {
      const isValid = await validateMutation.mutateAsync(accountId)
      alert(isValid ? 'Connection successful!' : 'Connection failed!')
    } catch (err) {
      alert(`Connection test failed: ${err instanceof Error ? err.message : 'Unknown error'}`)
    }
  }

  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <p className="text-muted-foreground">Loading accounts...</p>
      </div>
    )
  }

  if (accounts.length === 0) {
    return (
      <div className="border rounded-lg p-4">
        <p className="text-muted-foreground">No Google accounts configured yet.</p>
      </div>
    )
  }

  return (
    <div className="border rounded-lg divide-y">
      {accounts.map((account) => (
        <div key={account.id} className="p-4 flex items-center justify-between">
          <div className="flex-1">
            <div className="font-medium">{account.email}</div>
            <div className="text-sm text-muted-foreground">
              Added {new Date(account.created_at).toLocaleDateString()}
            </div>
          </div>

          <div className="flex gap-2">
            <button
              onClick={() => handleTestConnection(account.id)}
              disabled={validateMutation.isPending}
              className="px-3 py-1.5 text-sm bg-secondary text-secondary-foreground rounded-md hover:bg-secondary/90 disabled:opacity-50"
            >
              Test Connection
            </button>
            <button
              onClick={() => handleDelete(account.id, account.email)}
              disabled={deleteMutation.isPending}
              className="px-3 py-1.5 text-sm bg-red-600 text-white rounded-md hover:bg-red-700 disabled:opacity-50"
            >
              Remove
            </button>
          </div>
        </div>
      ))}
    </div>
  )
}
