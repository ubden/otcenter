import { useMemo } from 'react'
import { useCan } from '../../api/queries'
import { groupsFor } from './pages'

/** The pages of the settings that the signed-in user may open. */
export function useGroups() {
  const admin = useCan('admin')
  const engineer = useCan('engineer')
  return useMemo(() => groupsFor((role) => (role === 'admin' ? admin : engineer)), [admin, engineer])
}
