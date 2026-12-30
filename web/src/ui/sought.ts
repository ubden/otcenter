import { fold } from '../text'

export interface Option {
  value: string
  label: string
  /** What it is called, the way somebody types it: an exact name comes before everything else. */
  names?: string[]
  /** Stands behind the label. */
  sub?: string
  /** Where it belongs. Said while searching, when what stands above it is not on the list. */
  inside?: string
  /** Other words by which it is found. */
  also?: string
  depth?: number
  strong?: boolean
}

/** With so many choices one has to look for the right one; below that the list of the browser is simpler. */
export const MANY = 50

/**
 * Where the entry that is marked stands now: a new version moves all others on while the list is open.
 * The first one, when none is marked or it is gone.
 */
export const standsAt = (list: Option[], marked: string | undefined) =>
  Math.max(
    0,
    list.findIndex((o) => o.value === marked),
  )

/**
 * What fits to the words that were typed, the best first: called exactly so, the name begins with it, the
 * words stand there, they begin there, they are somewhere inside. Equally good ones keep their order.
 */
export function sought(options: Option[], query: string): Option[] {
  const q = fold(query).trim()
  if (!q) return options
  const words = q.split(/\s+/)
  const rank = ({ names = [], label, sub, inside, also }: Option) => {
    const called = names.map(fold)
    if (called.includes(q)) return 0
    if (called.some((n) => n.startsWith(q))) return 1
    const hay = fold([...names, label, sub, inside, also].filter(Boolean).join(' '))
    if (!words.every((w) => hay.includes(w))) return
    const parts = hay.split(/\s+/)
    if (words.every((w) => parts.includes(w))) return 2
    return words.every((w) => parts.some((p) => p.startsWith(w))) ? 3 : 4
  }
  return options
    .map((option) => ({ option, by: rank(option) }))
    .filter((x) => x.by !== undefined)
    .sort((a, b) => a.by! - b.by!)
    .map((x) => x.option)
}
