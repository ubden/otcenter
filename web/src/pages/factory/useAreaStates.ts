import { useCallback, useMemo } from 'react'
import { useDevices, useOfStatuses } from '../../api/queries'
import type { Area, Device } from '../../api/types'
import { type AreaState, areaStates } from './areaStates'

const NO_DEVICES: Device[] = []
let last: Map<string, AreaState> | undefined

/** The states of all areas. The way through the plant and the list of its sections ask for the same. */
export function useAreaStates(areas: Area[]) {
  const devices = useDevices().data ?? NO_DEVICES
  const states = useOfStatuses(
    useCallback((statuses) => (last = areaStates(areas, devices, statuses, last)), [areas, devices]),
  )
  // Without an answer about the states nobody knows how the devices are, but how many there are is known.
  return useMemo(() => states ?? areaStates(areas, devices, new Map()), [states, areas, devices])
}
