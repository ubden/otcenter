import type { DeviceStatus, Event, Job, Live } from './types'

export interface Gathered {
  statuses: Map<string, DeviceStatus>
  /** The newest state of each job, in the order the jobs were first heard of. */
  jobs: Map<string, Job>
  events: Event[]
  /** What has to be asked for again. */
  stale: string[][]
  /** Something was missed, so that everything has to be asked for again. */
  resync: boolean
}

const INVENTORY = ['areas', 'devices', 'placements', 'status', 'demo', 'backups', 'watches', 'bridges']

/** Every list that live messages change. */
export const FOLLOWED = [
  ...INVENTORY,
  ...['jobs', 'events', 'ways', 'versions', 'version', 'running', 'load', 'card-images', 'screen'],
  ...['data', 'data-files', 'data-file', 'copies', 'copied'],
]

const outdated = (m: Live): string[][] => {
  switch (m.type) {
    case 'event':
      return [['events'], ...(m.data.kind.startsWith('way.') ? [['ways']] : [])]
    case 'seen':
      return [['events']]
    case 'history':
      return [['versions', m.data], ['version'], ['backups'], ['watches'], ['running', m.data], ['load', m.data]]
    case 'card_images':
      return [['card-images', m.data]]
    case 'screen':
      return [['screen', m.data]]
    case 'data':
      return [['data', m.data], ['data-files', m.data], ['data-file']]
    case 'copies':
      return [['copies'], ['copied']]
    case 'inventory':
      return INVENTORY.map((key) => [key])
    default:
      return []
  }
}

/**
 * Hundreds of devices answer within a few seconds. Their messages are put together, so that
 * the screen is drawn once for all of them and each list is asked for once.
 */
export function gather(messages: Live[]): Gathered {
  const out: Gathered = { statuses: new Map(), jobs: new Map(), events: [], stale: [], resync: false }
  const asked = new Set<string>()
  for (const m of messages) {
    if (m.type === 'status') out.statuses.set(m.data.device_id, m.data)
    if (m.type === 'job') out.jobs.set(m.data.id, m.data)
    if (m.type === 'event') out.events.push(m.data)
    if (m.type === 'resync') out.resync = true
    for (const key of outdated(m)) {
      const name = key.join('/')
      if (asked.has(name)) continue
      asked.add(name)
      out.stale.push(key)
    }
  }
  return out
}

/** Changed entries keep their place, new ones come first or last. */
export function merge<T>(old: T[], fresh: Map<string, T>, id: (x: T) => string, first = false): T[] {
  if (!fresh.size) return old
  const known = new Set(old.map(id))
  const added = [...fresh].filter(([key]) => !known.has(key)).map(([, x]) => x)
  const kept = old.map((x) => fresh.get(id(x)) ?? x)
  return first ? [...added.reverse(), ...kept] : [...kept, ...added]
}
