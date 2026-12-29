/** Geometry of a plan. All lengths are millimetres unless a name says pixels. */

export interface Rect {
  x: number
  y: number
  w: number
  h: number
}

/** A line on which edges or centres of devices meet. */
export interface Guide {
  axis: 'x' | 'y'
  at: number
  from: number
  to: number
}

export type Direction = 'left' | 'right' | 'up' | 'down'

const GRID = 10
/** Lines that differ by less than this are the same line. */
const SAME = 0.5

export const boundsOf = (list: Rect[]): Rect => {
  const x = Math.min(...list.map((r) => r.x))
  const y = Math.min(...list.map((r) => r.y))
  return {
    x,
    y,
    w: Math.max(...list.map((r) => r.x + r.w)) - x,
    h: Math.max(...list.map((r) => r.y + r.h)) - y,
  }
}

/** Both edges and the centre of a rectangle along one axis. */
const lines = (start: number, length: number) => [start, start + length / 2, start + length] as const

/** The shortest way to a line of another device, or to the grid when none is within reach. */
function pull(start: number, length: number, others: { start: number; length: number }[], reach: number) {
  const mine = lines(start, length)
  let best: number | undefined
  for (const o of others) {
    for (const [i, at] of lines(o.start, o.length).entries()) {
      const way = at - mine[i]!
      if (Math.abs(way) <= Math.min(reach, Math.abs(best ?? Infinity))) best = way
    }
  }
  return best ?? Math.round(start / GRID) * GRID - start
}

/** How far a moved rectangle has to go to line up with others, and where it then does. */
export function snap(moved: Rect, others: Rect[], reach: number): { dx: number; dy: number; guides: Guide[] } {
  const dx = pull(
    moved.x,
    moved.w,
    others.map((o) => ({ start: o.x, length: o.w })),
    reach,
  )
  const dy = pull(
    moved.y,
    moved.h,
    others.map((o) => ({ start: o.y, length: o.h })),
    reach,
  )
  const r = { ...moved, x: moved.x + dx, y: moved.y + dy }
  const guides: Guide[] = []
  const meet = (axis: 'x' | 'y', mine: readonly number[], theirs: readonly number[], o: Rect) => {
    for (const [i, at] of mine.entries()) {
      if (Math.abs(theirs[i]! - at) > SAME) continue
      const [from, to] =
        axis === 'x'
          ? [Math.min(r.y, o.y), Math.max(r.y + r.h, o.y + o.h)]
          : [Math.min(r.x, o.x), Math.max(r.x + r.w, o.x + o.w)]
      const known = guides.find((g) => g.axis === axis && Math.abs(g.at - at) <= SAME)
      if (known) {
        known.from = Math.min(known.from, from)
        known.to = Math.max(known.to, to)
      } else guides.push({ axis, at, from, to })
    }
  }
  for (const o of others) {
    meet('x', lines(r.x, r.w), lines(o.x, o.w), o)
    meet('y', lines(r.y, r.h), lines(o.y, o.h), o)
  }
  return { dx, dy, guides }
}

const centre = (r: Rect) => ({ x: r.x + r.w / 2, y: r.y + r.h / 2 })

export const distance = (a: Rect, b: Rect) => {
  const [p, q] = [centre(a), centre(b)]
  return Math.hypot(p.x - q.x, p.y - q.y)
}

/** Row by row, as one reads. Devices whose centres are about level count as one row. */
export function inReadingOrder<T extends { rect: Rect }>(list: T[]): T[] {
  const rows: T[][] = []
  for (const item of list.toSorted((a, b) => centre(a.rect).y - centre(b.rect).y)) {
    const row = rows.at(-1)
    const first = row?.[0]
    if (row && first && centre(item.rect).y - centre(first.rect).y < Math.max(first.rect.h, item.rect.h) / 2)
      row.push(item)
    else rows.push([item])
  }
  return rows.flatMap((row) => row.sort((a, b) => a.rect.x - b.rect.x))
}

/** The nearest device in a direction; at the edge of the plan the next or previous one. */
export function neighbour<T extends { id: string; rect: Rect }>(ordered: T[], id: string, to: Direction) {
  const index = ordered.findIndex((x) => x.id === id)
  const from = ordered[index]
  if (!from) return ordered[0]
  const a = centre(from.rect)
  let best: T | undefined
  let near = Infinity
  for (const x of ordered) {
    const b = centre(x.rect)
    const [dx, dy] = [b.x - a.x, b.y - a.y]
    const [ahead, aside] = to === 'left' ? [-dx, dy] : to === 'right' ? [dx, dy] : to === 'up' ? [-dy, dx] : [dy, dx]
    if (x === from || ahead <= 0 || Math.abs(aside) > ahead) continue
    // Something straight ahead comes before something nearer but aside.
    const far = ahead + 2 * Math.abs(aside)
    if (far < near) {
      near = far
      best = x
    }
  }
  const by = to === 'left' || to === 'up' ? -1 : 1
  return best ?? ordered[(index + by + ordered.length) % ordered.length]
}

/** Places for devices without one, in rows below what is already there. */
export function lineUp(sizes: { w: number; h: number }[], taken: Rect[]): { x: number; y: number }[] {
  const LEFT = 80
  const RIGHT = 1600
  let x = LEFT
  let y = taken.length ? Math.ceil((Math.max(...taken.map((r) => r.y + r.h)) + 60) / GRID) * GRID : LEFT
  let tallest = 0
  return sizes.map(({ w, h }) => {
    if (x > RIGHT) {
      x = LEFT
      y += tallest + 110
      tallest = 0
    }
    const spot = { x, y }
    x += Math.max(w, 160) + 70
    tallest = Math.max(tallest, h)
    return spot
  })
}

/** 1, 2 or 5 times a power of ten: the shortest such length that is at least `pixels` long. */
export function roundLength(zoom: number, pixels: number): number {
  const wanted = pixels / zoom
  const power = 10 ** Math.floor(Math.log10(wanted))
  return power * ([1, 2, 5, 10].find((n) => n * power >= wanted) ?? 10)
}

/** Pixels: a name under a device, as wide as its text roughly is. */
const LINE = 18
const LETTER = 6.6
const WIDEST = 190
/** Pixels: the round mark on a device in trouble. */
const MARK = 24

/**
 * Names that would cover a more important name at this zoom. `list` has the most
 * important first. A device in trouble has its state on a second line and a mark on its corner,
 * from `far` away on its middle. The names of the others must not lie on that either.
 */
export function crowded(
  list: { id: string; name: string; rect: Rect; state?: string }[],
  zoom: number,
  far = false,
): Set<string> {
  const hidden = new Set<string>()
  const cells = new Map<string, (Rect & { id: string })[]>()
  const around = ({ x, y, w, h }: Rect) => {
    const keys: string[] = []
    for (let cx = Math.floor(x / WIDEST); cx <= Math.floor((x + w) / WIDEST); cx++)
      for (let cy = Math.floor(y / LINE); cy <= Math.floor((y + h) / LINE); cy++) keys.push(`${cx}|${cy}`)
    return keys
  }
  const take = (r: Rect & { id: string }) => {
    for (const k of around(r)) cells.set(k, [...(cells.get(k) ?? []), r])
  }
  for (const { id, rect, state } of list) {
    if (!state) continue
    const x = (far ? rect.x + rect.w / 2 : rect.x + rect.w) * zoom - MARK / 2
    const y = (far ? rect.y + rect.h / 2 : rect.y) * zoom - MARK / 2
    take({ id, x, y, w: MARK, h: MARK })
  }
  for (const { id, name, rect, state = '' } of list) {
    const w = Math.min(WIDEST, Math.max(name.length, state.length) * LETTER + 14)
    const h = state ? 2 * LINE : LINE
    const x = (rect.x + rect.w / 2) * zoom - w / 2
    const y = (rect.y + rect.h) * zoom
    const covers = around({ x, y, w, h }).some((k) =>
      cells.get(k)?.some((o) => o.id !== id && x < o.x + o.w && x + w > o.x && y < o.y + o.h && y + h > o.y),
    )
    if (covers) hidden.add(id)
    else take({ id, x, y, w, h })
  }
  return hidden
}
