import { gaps } from '../../api/gaps'
import type { Event, EventPage } from '../../api/types'
import type { From } from '../log/usePages'

/** So many are asked for after news. More at once are rare, and then the whole page is asked for. */
export const NEWS = 50

/** Up to which gap in the messages the events of a page were followed. */
const read = new WeakMap<EventPage, number>()

const waits = (e: Event) => e.severity !== 'info' && !e.acknowledged_at

/**
 * The `count` events before the event `before`, out of what is here already. An event never changes, except
 * that somebody says to have seen it. `newest` names all that still wait before that place, so one that is
 * not among them any more has to be asked for: who has seen it, and when, is not known here.
 */
function known(pages: EventPage[], newest: EventPage, before: number, count: number, size: number) {
  const all = pages.flatMap((p) => p.events)
  const at = all.findIndex((e) => e.id === before)
  if (at < 0) return
  const found = all.slice(at + 1, at + 1 + count)
  const isAll = pages.at(-1)!.events.length < size
  if (found.length < count && !isAll) return
  const waiting = new Set(newest.waiting.map((e) => e.id))
  return found.some((e) => waits(e) && !waiting.has(e.id)) ? undefined : found
}

/**
 * Reads a page of the record of events. After news only the newest events are asked for, and joined to
 * those that are here: somebody who looks far back has a dozen pages open, and each of them moves on.
 */
export async function reread(
  ask: (limit: number, before?: number) => Promise<EventPage>,
  size: number,
  from: From<EventPage> | undefined,
  pages: EventPage[] = [],
): Promise<EventPage> {
  const now = gaps()
  const join = async (): Promise<EventPage | undefined> => {
    if (!pages.length || pages.some((p) => read.get(p) !== now)) return
    if (from) {
      const events = known(pages, from.newest, from.before, size, size)
      // None at all: the person asks for what was never read.
      return events?.length ? { events, waiting: [], cut: false } : undefined
    }
    const newest = await ask(NEWS)
    const last = newest.events.at(-1)
    if (newest.events.length < NEWS || !last) return newest
    // With more that wait than the server names, a short answer says less than a whole page.
    const rest = newest.cut ? undefined : known(pages, newest, last.id, size - NEWS, size)
    return rest && { ...newest, events: [...newest.events, ...rest] }
  }
  const page = (await join()) ?? (await ask(size, from?.before))
  read.set(page, now)
  return page
}
