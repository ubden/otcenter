import type { Copied, CopyTarget } from './types'

/** Where a version or the image of a card lies a second time; `waiting` is where it still has to go. */
export interface Second {
  there: string[]
  waiting: string[]
}

/** `null` belongs to an image that no second copy takes along. */
export function secondOf(copied: Copied[], targets: CopyTarget[]) {
  const list = new Map(copied.map((c) => [c.id, new Set(c.targets)]))
  return (id: string, image = false): Second | null => {
    const at = list.get(id)
    const there = targets.filter((t) => at?.has(t.id)).map((t) => t.name)
    const waiting = targets.filter((t) => t.enabled && !at?.has(t.id) && (!image || t.images)).map((t) => t.name)
    return there.length || waiting.length ? { there, waiting } : null
  }
}

/** Splits a stream into its lines. The end of the last chunk may be half a line. */
export function lines(tell: (line: string) => void) {
  let rest = ''
  return (chunk: string) => {
    const all = (rest + chunk).split('\n')
    rest = all.pop() ?? ''
    for (const line of all) if (line.trim()) tell(line)
  }
}
