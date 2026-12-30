import type { Changed } from './state'

/** Characters that nobody sees, that look like a plain space, or that turn the direction of a text. */
const HIDDEN = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}\u2800]|(?! )\p{Zs}/gu
/** Plain spaces that a page swallows. */
const LOST = /^ | $|(?<= ) /g
/** Letters that are written from right to left. */
const TURNS = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefe\u{10800}-\u{10fff}\u{1e800}-\u{1efff}]/u

const mark = (c: string) => `[U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}]`

/**
 * A path as people can read it without being misled. A panel may call a file anything, and one
 * hidden character makes `x.csv` out of `x.exe`. The server does the same in `shown` of
 * `crates/otc-server/src/panel_data.rs`.
 */
export const shownPath = (path: string) =>
  path
    .split('/')
    .map((part) => {
      const seen = part.replace(LOST, '␣').replace(HIDDEN, mark)
      // Such a name keeps its direction to itself, and its ending stays at the end.
      return TURNS.test(seen) ? `\u2066${seen}\u2069` : seen
    })
    .join('/')

/** Name and folder of a file, for showing them apart. */
export function partsOf(path: string) {
  const shown = shownPath(path)
  const at = shown.lastIndexOf('/')
  return { name: shown.slice(at + 1), folder: shown.slice(0, Math.max(0, at)) }
}

/** What an event about recipes carries. */
export interface Recipes {
  /** The same change for each of them; `null` when they differ. Older events do not say it. */
  all?: Changed['change'] | null
  changes?: Changed[]
  total?: number
}

/** What has happened to all recipes of an event. */
export function changeOf({ all, changes = [], total = 0 }: Recipes): Changed['change'] | 'mixed' {
  if (all) return all
  const kinds = [...new Set(changes.map((c) => c.change))]
  if (all === null || kinds.length > 1) return 'mixed'
  // Only the first of many are named one by one.
  return kinds.length && total <= changes.length ? kinds[0]! : 'changed'
}
