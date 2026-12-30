import type { LiveIo, Model } from '../api/types'
import { guestPins } from './guest'
import type { Plant } from './plant'
import { pins } from './recorded'
import { Refusal } from './refusal'
import type { World } from './world'

/** What the terminals of a device show now. */
export async function liveIo(world: World, plant: Plant, id: string, model: () => Promise<Model | undefined>) {
  const d = world.device(id)
  const now = Date.now()
  if (!d.host || !d.driver) throw new Refusal(409, 'not_monitored')
  if (plant.isAway(id)) throw new Refusal(502, 'device_timeout', 'device did not answer in time')
  if (!plant.isOurs(id)) {
    const points = guestPins(d, await model(), now)
    if (!points) throw new Refusal(409, 'io_unknown')
    return { read_at: now, report: { source: 'process_image', points } } satisfies LiveIo
  }
  const { pace, of } = await pins()
  const its = of[id]!
  if ('error' in its) throw new Refusal(its.error.status, its.error.code, its.error.detail)
  const { condition, mode } = world.status.get(id) ?? {}
  // A CPU that stands switches its outputs off, and so does a relay that is too hot.
  const isStill = mode === 'stop' || mode === 'program' || (condition === 'fault' && d.driver === 'shelly')
  const frame = its.frames[Math.floor(now / pace) % its.frames.length] ?? []
  const points = its.points.map((p, i) => {
    const isOff = isStill && (p.direction === 'output' || p.address.endsWith('.apower'))
    return { ...p, value: isOff ? 0 : (frame[i] ?? null) }
  })
  return { read_at: now, report: { source: its.source, points } } satisfies LiveIo
}
