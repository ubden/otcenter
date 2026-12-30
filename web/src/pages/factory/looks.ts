import type { Device, DeviceStatus } from '../../api/types'
import { type Lamps, lampsFrom } from '../../drawings'
import { shown } from '../../ui/attention'

/** Whether a device looks the same in both states: its mark and its lamps, not how fast it answered. */
export function looksSame(d: Device, a: DeviceStatus | undefined, b: DeviceStatus | undefined) {
  if (a === b) return true
  const [x, y] = [lampsFrom(a), lampsFrom(b)]
  return shown(d, a) === shown(d, b) && (Object.keys(x) as (keyof Lamps)[]).every((k) => x[k] === y[k])
}

export type Looks = (DeviceStatus | undefined)[]

/**
 * The states of some devices, in their order, as far as a drawing shows them. Most answers only took
 * a little longer than the one before, and then nothing here changes and nothing is drawn again.
 */
export function keeping(devices: Device[]) {
  let last: Looks = []
  return (statuses: Map<string, DeviceStatus>): Looks => {
    const now = devices.map((d, i) => {
      const s = statuses.get(d.id)
      return last[i] && looksSame(d, last[i], s) ? last[i] : s
    })
    if (now.length !== last.length || now.some((s, i) => s !== last[i])) last = now
    return last
  }
}
