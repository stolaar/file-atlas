import { GoogleAccountList } from '@/components/settings/GoogleAccountList'
import { GoogleAccountAuth } from '@/components/settings/GoogleAccountAuth'

export function Settings() {
  return (
    <div className="space-y-8">
      <div>
        <h2 className="text-2xl font-bold mb-4">Settings</h2>
      </div>

      <div className="space-y-6">
        <div>
          <h3 className="text-lg font-semibold mb-4">Google Drive Accounts</h3>
          <div className="space-y-4">
            <GoogleAccountAuth />
            <GoogleAccountList />
          </div>
        </div>
      </div>
    </div>
  )
}
