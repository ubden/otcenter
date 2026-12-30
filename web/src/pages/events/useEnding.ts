import { useCallback, useMemo } from 'react'
import { useCopies } from '../../api/copies'
import { useDevices, useLostWays, useStatuses } from '../../api/queries'
import { type Ending, ending, type Incident } from './incidents'

/** Tells of an incident whether it is over, from everything that is known now. */
export function useEnding(): (x: Incident) => Ending {
  const devices = useDevices().data
  const statuses = useStatuses()
  const copies = useCopies().data
  const ways = useLostWays().data
  // The last state of a device that nobody looks at any more says nothing about today.
  const watched = useMemo(() => new Set(devices?.filter((d) => d.driver && d.host).map((d) => d.id)), [devices])
  return useCallback(
    (x) => {
      const id = x.event.device_id ?? ''
      return ending(x, { status: watched.has(id) ? statuses.get(id) : undefined, copies, ways })
    },
    [watched, statuses, copies, ways],
  )
}
