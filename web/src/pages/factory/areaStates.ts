import type { Area, Device, DeviceStatus } from '../../api/types'
import { alarming, type Shown, shown, URGENCY } from '../../ui/attention'

export interface AreaState {
  /** Number of devices and worst state, with everything below the area. */
  n: number
  c: Shown
  /** How many devices of the area itself are in which trouble, worst first. */
  troubles: { c: Exclude<Shown, 'unknown' | 'reachable' | 'ok' | 'none'>; n: number }[]
}

const isSame = (a: AreaState, b: AreaState) =>
  a.n === b.n &&
  a.c === b.c &&
  a.troubles.length === b.troubles.length &&
  a.troubles.every((x, i) => x.c === b.troubles[i]!.c && x.n === b.troubles[i]!.n)

/**
 * The state of every area in one pass over the devices, however many areas there are. What is as `before`
 * stays the same object, so that only the areas are drawn again about which there is something new.
 */
export function areaStates(
  areas: Area[],
  devices: Device[],
  statuses: Map<string, DeviceStatus>,
  before?: Map<string, AreaState>,
): Map<string, AreaState> {
  // By area, how many devices are in which state: of its own, and with everything below it.
  const own = new Map(areas.map((a) => [a.id, URGENCY.map(() => 0)]))
  for (const d of devices) {
    const counts = own.get(d.area_id)
    if (counts) counts[URGENCY.indexOf(shown(d, statuses.get(d.id)))]! += 1
  }
  const all = new Map([...own].map(([id, counts]) => [id, [...counts]]))
  const above = new Map(areas.map((a) => [a.id, a.parent_id]))
  for (const [id, counts] of own) {
    for (let up = above.get(id); up; up = above.get(up)) {
      const sum = all.get(up)
      if (sum) for (const [i, n] of counts.entries()) sum[i]! += n
    }
  }
  let isNew = before?.size !== areas.length
  const out = new Map<string, AreaState>()
  for (const [id, counts] of own) {
    const sum = all.get(id)!
    const now: AreaState = {
      n: sum.reduce((a, b) => a + b, 0),
      c: URGENCY[sum.findIndex(Boolean)] ?? 'none',
      troubles: URGENCY.flatMap((c, i) => (alarming(c) && counts[i] ? [{ c, n: counts[i] }] : [])),
    }
    const old = before?.get(id)
    if (!old || !isSame(old, now)) isNew = true
    out.set(id, old && isSame(old, now) ? old : now)
  }
  return isNew || !before ? out : before
}
