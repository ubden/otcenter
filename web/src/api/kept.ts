import { merge } from './gather'
import type { DeviceStatus, Job } from './types'

/**
 * A list that is loaded once and that live messages keep up to date. An answer may be older than
 * a message that came while it was on its way, so those messages are kept until it is there.
 */
export function kept<T>(id: (x: T) => string, isNewer: (live: T, listed: T) => boolean, first = false) {
  const heard = new Map<string, T>()
  let loading = 0
  const hear = (old: T[] | undefined, fresh: Map<string, T>) => {
    if (loading) for (const [key, x] of fresh) heard.set(key, x)
    // The few that happened to speak are not the list: a page would take them for the whole plant.
    return old && merge(old, fresh, id, first)
  }
  return {
    /** The list as it is now, from the one before and what has just come live. */
    hear,
    /** Something that this page has begun itself. A live message may have been faster and knows more. */
    add: (old: T[] | undefined, x: T) =>
      heard.has(id(x)) || old?.some((o) => id(o) === id(x)) ? old : hear(old, new Map([[id(x), x]])),
    async load(ask: () => Promise<T[]>) {
      loading++
      try {
        const list = await ask()
        const older = list.filter((x) => heard.has(id(x)) && !isNewer(heard.get(id(x))!, x)).map(id)
        return merge(list, new Map([...heard].filter(([key]) => !older.includes(key))), id, first)
      } finally {
        if (!--loading) heard.clear()
      }
    },
  }
}

export const keptStates = kept<DeviceStatus>(
  (s) => s.device_id,
  (live, listed) => live.checked_at > listed.checked_at,
)

/** Every step of a job comes live, so what a list knows better is only that the job is over. */
export const keptJobs = kept<Job>(
  (j) => j.id,
  (live, listed) => !!live.finished_at || !listed.finished_at,
  true,
)
