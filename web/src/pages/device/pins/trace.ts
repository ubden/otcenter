import type { IoPoint, LiveIo } from '../../../api/types'

/** How often a device is asked while somebody looks, and how long its answers stay visible. */
export const EVERY = 2_000
export const SPAN = 120_000
/** After this time without an answer nothing is known about the signals. */
export const GAP = EVERY * 3.5

/** One answer of the device. */
export interface Sample {
  at: number
  values: Record<string, number | null>
}

/** The newest answer with the ones before it, and why there is no newer one. */
export interface Watched {
  live?: LiveIo
  past: Sample[]
  error?: unknown
}

export function extend(before: Watched | undefined, live: LiveIo): Watched & { live: LiveIo } {
  const values = Object.fromEntries(live.report.points.map((p) => [p.address, p.value]))
  // The server hands the same answer to everybody who asks within a moment.
  const kept = (before?.past ?? []).filter((s) => s.at > live.read_at - SPAN - GAP && s.at < live.read_at)
  return { live, past: [...kept, { at: live.read_at, values }] }
}

/** A stretch with one value; places are shares of the visible time, 0 is the oldest. */
export interface Stretch {
  from: number
  to: number
  value: number
}

export function stretches(past: Sample[], address: string, now: number): Stretch[] {
  const place = (at: number) => Math.min(1, Math.max(0, 1 - (now - at) / SPAN))
  const out: Stretch[] = []
  let end = Number.NEGATIVE_INFINITY
  for (const [i, s] of past.entries()) {
    const value = s.values[address]
    if (value == null) continue
    const next = past[i + 1]?.at ?? now
    const until = next - s.at <= GAP ? next : s.at + EVERY
    if (until <= now - SPAN || until <= s.at) continue
    const last = out.at(-1)
    if (last && last.value === value && s.at === end) last.to = place(until)
    else out.push({ from: place(s.at), to: place(until), value })
    end = until
  }
  return out
}

/** How often the signal was seen to change. */
export const changes = (list: Stretch[]) => list.filter((s, i) => i > 0 && list[i - 1]!.value !== s.value).length

/** A line for analog values in a box of `width` by `height`, high values on top. */
export function curve(list: Stretch[], width: number, height: number): string {
  const values = list.map((s) => s.value)
  const [low, high] = [Math.min(...values), Math.max(...values)]
  const y = (v: number) => (high === low ? height / 2 : height - ((v - low) / (high - low)) * height)
  const n = (v: number) => Number(v.toFixed(1))
  return list
    .map((s, i) => {
      const joined = i > 0 && list[i - 1]!.to === s.from
      return `${joined ? 'L' : 'M'}${n(s.from * width)} ${n(y(s.value))}H${n(s.to * width)}`
    })
    .join('')
}

export interface Group {
  direction: IoPoint['direction']
  points: IoPoint[]
}

/** Inputs, then outputs, then pins that serve another purpose. */
export const groups = (points: IoPoint[]): Group[] =>
  (['input', 'output', 'other'] as const)
    .map((direction) => ({ direction, points: points.filter((p) => p.direction === direction) }))
    .filter((g) => g.points.length)
