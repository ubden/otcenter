import type { Area } from '../../api/types'

/** Areas in tree order with their depth, for lists and selects. */
export function areaOptions(areas: Area[], parent: string | null = null, depth = 0): { area: Area; depth: number }[] {
  return areas
    .filter((a) => a.parent_id === parent)
    .flatMap((area) => [{ area, depth }, ...areaOptions(areas, area.id, depth + 1)])
}

/** The way from the plant down to an area, both included. */
export function trail(areas: Area[], id: string): Area[] {
  const area = areas.find((a) => a.id === id)
  if (!area) return []
  return [...(area.parent_id ? trail(areas, area.parent_id) : []), area]
}

/** The area itself and everything below it. */
export function within(areas: Area[], id: string): Set<string> {
  const out = new Set([id])
  // Parents come before children only by chance, so repeat until nothing is added.
  for (let grown = true; grown; ) {
    grown = false
    for (const a of areas) {
      if (a.parent_id && out.has(a.parent_id) && !out.has(a.id)) {
        out.add(a.id)
        grown = true
      }
    }
  }
  return out
}
