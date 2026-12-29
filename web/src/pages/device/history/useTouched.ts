import { useMemo } from 'react'
import { useCompared } from '../../../api/queries'
import { type Moment, type Places, touchedBy } from './life'

/**
 * The places a version changed. The list of versions knows changed files only; for a file
 * with several texts the two versions are compared once `near`.
 */
export function useTouched({ v, previous }: Moment, places: Places | undefined, near: boolean) {
  const files = v.changes.files
  const several = files.some((f) => f.kind === 'changed' && places?.inside.has(f.path))
  const compared = useCompared(v.id, near && several ? previous?.id : undefined).data
  return useMemo(() => touchedBy(compared ?? files, places), [compared, files, places])
}
