import type { Condition, Sample } from '../api/types'
import type { World } from './world'

const HOUR = 3_600_000
/** Points of the curve, however long its time is. */
const POINTS = 288

/** The same answer for the same moment, so that the curve does not jump when it is asked for again. */
function wave(at: number, seed: number) {
  const x = Math.sin(at * 0.00731 + seed) * 43_758.5453
  return x - Math.floor(x)
}

const sum = (id: string) => [...id].reduce((n, c) => n + c.charCodeAt(0), 0)

/** How long a device takes for an answer: its usual time and, now and then, much longer. Milliseconds. */
export function answerTime(id: string, at: number): number {
  const seed = sum(id)
  const rare = wave(at, seed * 7)
  return 2 + (seed % 7) + Math.round(wave(at, seed) * 4) + (rare > 0.96 ? Math.round(rare * 18) : 0)
}

/** Answer times of the past. They are made up, but the gaps are where the events say that nobody answered. */
export function samples(world: World, id: string, hours: number): Sample[] {
  const d = world.device(id)
  const now = world.status.get(id)
  if (!now) return []
  const step = (hours * HOUR) / POINTS
  const end = Date.now()
  const from = Math.max(end - hours * HOUR, d.created_at)
  const turns = world.events
    .filter((e) => e.device_id === id && /^device\.(offline|online)$/.test(e.kind))
    .map((e) => ({ at: e.at, isGone: e.kind === 'device.offline' }))
  const good: Condition = now.condition === 'offline' ? 'ok' : now.condition
  const out: Sample[] = []
  for (let at = Math.ceil(from / step) * step; at <= end; at += step) {
    // The newest first, so the first one before the moment decides.
    const isGone = turns.find((t) => t.at <= at)?.isGone ?? false
    out.push({
      at: Math.round(at),
      condition: isGone ? 'offline' : good,
      latency_ms: isGone ? null : answerTime(id, at),
    })
  }
  return out
}
