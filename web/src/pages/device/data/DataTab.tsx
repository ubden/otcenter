import { useDeviceData } from '../../../api/data'
import { type Entry, useRetry } from '../../../api/queries'
import type { Device } from '../../../api/types'
import { ErrorNote, Loading } from '../../../ui/base'
import { Invite } from './Invite'
import { Kept } from './Kept'

/** Whether a panel hands out such files, or somebody has set it up already. */
export function useOffersData(device: Device | undefined, entry: Entry | undefined) {
  const data = useDeviceData(device?.id).data
  // A series without a driver has no network.
  return !!data && (!!data.way || (!!data.panel && !!entry?.family.driver))
}

/** Recipes, alarms and history of a panel. They are no backup, so they have a page of their own. */
export function DataTab({ device, entry }: { device: Device; entry: Entry | undefined }) {
  const { data, error } = useDeviceData(device.id)
  const retry = useRetry()
  if (!data) return error ? <ErrorNote error={error} onRetry={retry} /> : <Loading className="px-0 sm:px-0" />
  return data.way ? (
    <Kept device={device} data={data} way={data.way} />
  ) : (
    <Invite device={device} entry={entry} data={data} />
  )
}
