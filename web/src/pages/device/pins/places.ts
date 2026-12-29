/** Where the names of the pins stand around a board. */

export interface Spot {
  x: number
  y: number
}
export type Side = 'left' | 'right' | 'top' | 'bottom'
export interface Place {
  side: Side
  /** 0 is next to the board; the inner row of a double header comes after it. */
  lane: 0 | 1
}

/** Contacts closer than this belong to one row, in millimetres. */
const NEXT = 8
/** A row that lies deeper in the board than this gets no names beside the board. */
const DEEP = 0.4

interface Run {
  members: number[]
  /** Place across the row, and where the row begins and ends. */
  at: number
  from: number
  to: number
}

/** Rows of contacts along one axis. */
function runs(spots: Spot[], along: 'x' | 'y'): Run[] {
  const across = along === 'x' ? 'y' : 'x'
  const order = spots.map((_, i) => i).sort((a, b) => spots[a]![across] - spots[b]![across])
  const lines: number[][] = []
  for (const i of order) {
    const last = lines.at(-1)
    if (last && spots[i]![across] - spots[last[0]!]![across] < 0.6) last.push(i)
    else lines.push([i])
  }
  return lines.flatMap((line) => {
    const out: number[][] = []
    for (const i of line.sort((a, b) => spots[a]![along] - spots[b]![along])) {
      const last = out.at(-1)
      if (last && spots[i]![along] - spots[last.at(-1)!]![along] < NEXT) last.push(i)
      else out.push([i])
    }
    return out.map((members) => ({
      members,
      at: spots[members[0]!]![across],
      from: spots[members[0]!]![along],
      to: spots[members.at(-1)!]![along],
    }))
  })
}

/** Finds the side for the name of each contact, or nothing where no name fits. */
export function places(spots: Spot[], size: { width: number; height: number }): (Place | undefined)[] {
  const upright = runs(spots, 'y')
  const lying = runs(spots, 'x')
  const longest = (all: Run[], i: number) => all.find((r) => r.members.includes(i))!
  const place = (i: number): Place | undefined => {
    const [v, h] = [longest(upright, i), longest(lying, i)]
    const stands = v.members.length >= h.members.length
    const run = stands ? v : h
    if (run.members.length < 3) return
    const length = stands ? size.width : size.height
    const near = run.at < length / 2
    if ((near ? run.at : length - run.at) > length * DEEP) return
    const before = (stands ? upright : lying).filter(
      (r) =>
        r.members.length > 2 && (near ? r.at < run.at : r.at > run.at) && r.from < run.to + 1 && r.to > run.from - 1,
    )
    if (before.length > 1) return
    return { side: stands ? (near ? 'left' : 'right') : near ? 'top' : 'bottom', lane: before.length as 0 | 1 }
  }
  return spots.map((_, i) => place(i))
}

/** The smallest distance between two names that stand in the same lane, in millimetres. */
export function tightest(spots: Spot[], where: (Place | undefined)[]): number {
  const lanes = new Map<string, number[]>()
  for (const [i, p] of where.entries()) {
    if (!p) continue
    const key = p.side + p.lane
    const at = p.side === 'left' || p.side === 'right' ? spots[i]!.y : spots[i]!.x
    lanes.set(key, [...(lanes.get(key) ?? []), at])
  }
  let least = Number.POSITIVE_INFINITY
  for (const list of lanes.values()) {
    list.sort((a, b) => a - b)
    for (let i = 1; i < list.length; i++) least = Math.min(least, list[i]! - list[i - 1]!)
  }
  return least
}
