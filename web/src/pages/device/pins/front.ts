import type { DeviceStatus, IoPoint, Model } from '../../../api/types'
import type { Terminals } from '../../../drawings'
import { GAP } from './trace'

/** Addresses of the inputs and outputs in the order of their lamps on the front. */
export interface Front {
  in: string[]
  out: string[]
}

/** The order of their lamps was found in no document, and nothing is printed beside them. */
const UNPROVEN = new Set(['ls.xbm.xbm-dn32h', 'siemens.s7-200-smart.cpu-sr20', 'siemens.s7-200-smart.cpu-st60'])

const written = (ranges: { start: string; count: string | number }[]) =>
  ranges.map((r) => `${r.start.trim().replace(/^%/, '').toUpperCase()}:${Number(r.count)}`).join()

/** Reads `I0.0:14, Q0.0:10` as the server does. */
const typed = (text: string) =>
  text
    .split(/[,;\n]/)
    .filter((s) => s.trim())
    .map((s) => ({ start: s.slice(0, s.lastIndexOf(':')), count: s.slice(s.lastIndexOf(':') + 1) }))

/**
 * Parts the points of a report into inputs and outputs, or gives nothing where that would be
 * a guess. Every driver reports the ranges one after the other, and the library names the
 * inputs first, so the place in the report decides and not the notation of the address.
 */
function part(points: IoPoint[], factory: Model['io'], count: { in: number; out: number }, entered: string) {
  // Nobody knows which terminals stand behind addresses that a person entered.
  if (entered.trim() && written(typed(entered)) !== written(factory)) return
  const all = count.in + count.out
  const ends = factory.map((_, i) => factory.slice(0, i + 1).reduce((sum, r) => sum + r.count, 0))
  if (!count.in || !ends.includes(count.in) || ends.at(-1) !== all || points.length !== all) return
  const [inputs, outputs] = [points.slice(0, count.in), points.slice(count.in)]
  // Some drivers cannot tell the direction from the address; those say `other`.
  if (points.some((p) => p.analog) || inputs.some((p) => p.direction === 'output')) return
  if (outputs.some((p) => p.direction === 'input')) return
  return { inputs, outputs }
}

/** Says which points are inputs and which outputs where the driver cannot, but the library does. */
export function directed(
  points: IoPoint[],
  model: Pick<Model, 'io' | 'digital_inputs' | 'digital_outputs'> | undefined,
  entered = '',
): IoPoint[] {
  if (!model || points.every((p) => p.direction !== 'other')) return points
  const count = { in: model.digital_inputs ?? 0, out: model.digital_outputs ?? 0 }
  const parts = part(points, model.io, count, entered)
  if (!parts) return points
  return [
    ...parts.inputs.map((p) => ({ ...p, direction: 'input' as const })),
    ...parts.outputs.map((p) => ({ ...p, direction: 'output' as const })),
  ]
}

/** Ties the points of a report to the lamps of the front, unless that would be a guess. */
export function frontOf(
  points: IoPoint[],
  { id, io: factory }: Pick<Model, 'id' | 'io'>,
  lamps: { in: number; out: number },
  entered = '',
): Front | undefined {
  if (UNPROVEN.has(id)) return
  // The numbers at the lamps begin at 0 in every channel; a range that does not has other numbers.
  if (factory.some((r) => r.start.includes('.') && !/\.0+$/.test(r.start))) return
  const parts = part(points, factory, lamps, entered)
  return parts && { in: parts.inputs.map((p) => p.address), out: parts.outputs.map((p) => p.address) }
}

/**
 * Whether a reading no longer tells how the device is. `waited` is the time since the last
 * answer while the page keeps asking: a request can hang, and a page that is opened again
 * begins with what it showed before.
 */
export const isOld = (readAt: number, waited: number, status?: DeviceStatus) =>
  waited > GAP || (status?.condition === 'offline' && status.checked_at > readAt)

/** The lamps that are lit now. */
export function litOn(front: Front, points: IoPoint[]): Terminals {
  const on = new Set(points.filter((p) => p.value === 1).map((p) => p.address))
  const lit = (list: string[]) => new Set(list.flatMap((address, i) => (on.has(address) ? [i] : [])))
  return { in: lit(front.in), out: lit(front.out) }
}
