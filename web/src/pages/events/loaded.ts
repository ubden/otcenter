import type { Device, Event, EventPage } from '../../api/types'
import { codes, type Incident, incidents, NEAR, placeOf } from './incidents'

/** Whether `end` tells the end of `x`, whose beginning was not among the events before it. */
function isEndOf(end: Incident, x: Incident) {
  const over = codes(end.event)
  return (
    end.topic === x.topic &&
    placeOf(end.event) === placeOf(x.event) &&
    Math.abs(end.from - x.from) < NEAR &&
    // A way comes back as a whole, so its end names no codes.
    (!over.length || codes(x.event).every((c) => over.includes(c)))
  )
}

export interface Loaded {
  /** Newest first. */
  list: Incident[]
  /** The last event before which something may not be loaded. */
  oldest: Event | undefined
  /** Even more wait for somebody than the server has sent. */
  missing: boolean
}

/**
 * What the pages tell, and what waits from before them. Between the two lies a gap that is not
 * loaded. An end in the pages belongs to a beginning before the gap only when its time says so.
 */
export function loaded(pages: EventPage[], more: boolean): Loaded {
  const events = pages.flatMap((p) => p.events)
  const oldest = events.at(-1)
  const list = incidents(events)
  const ends = list.filter((x) => x.event.severity === 'info' && !x.moment)
  const joined = new Set<Incident>()
  const apart = (pages[0]?.waiting ?? [])
    // An older page has brought the others along, at their own place.
    .filter((e) => !oldest || e.id < oldest.id)
    .flatMap((e) => incidents([e]))
    .map((x): Incident => {
      const end = x.moment ? undefined : ends.find((y) => isEndOf(y, x))
      if (!end) return { ...x, apart: true }
      joined.add(end)
      return { ...x, to: end.to }
    })
  return { list: [...list.filter((x) => !joined.has(x)), ...apart], oldest, missing: more && !!pages[0]?.cut }
}

/**
 * Whether an event is of one of these devices, or of no device at all. A deleted device takes its events along
 * without a message about them: until the next news they would stay here under a wrong name and be counted.
 */
export function isOf(devices: Device[]) {
  const ids = new Set(devices.map((d) => d.id))
  return (e: Event) => !e.device_id || ids.has(e.device_id)
}

/** What may be said about what waits. While some are missing here, nobody can say that nothing does. */
export const waitingKey = (n: number, missing: boolean) =>
  missing
    ? n
      ? 'events_waiting_more'
      : 'events_waiting_unsure'
    : n > 1
      ? 'events_waiting_n'
      : n
        ? 'events_waiting_one'
        : 'events_clear'

const HOUR = 3_600_000

/**
 * Whether the hour that begins at `from` is known. `since` is the time of the oldest event that is
 * loaded. With `more` before it, an hour that is loaded only in part must not look quiet either.
 */
export const hourOf = (from: number, since: number, more: boolean) =>
  more ? (from < since ? 'unloaded' : 'known') : from + HOUR <= since ? 'before' : 'known'
