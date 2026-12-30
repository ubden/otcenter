import type { Device, Diagnostic, IoPoint, IoRange, Model } from '../api/types'
import type { Health } from './recorded'
import { wordsIn } from './words'
import type { World } from './world'

/** Said about every device that the visitor adds: nobody is asked, not even when the address exists. */
const MADE_UP: Diagnostic = {
  severity: 'info',
  code: 'DEMO',
  text: { tr: wordsIn('tr').madeUp, en: wordsIn('en').madeUp },
}

/** A device of the visitor answers like the one in the virtual plant that speaks the same protocol. */
export function guest(world: World, d: Pick<Device, 'driver'>): { health: Health; like: string } {
  const twin = world.base.devices.find((x) => x.driver === d.driver)
  const its = world.base.status.find((s) => s.device_id === twin?.id)
  return {
    like: twin?.id ?? '',
    health: {
      condition: its && its.condition !== 'reachable' ? 'ok' : 'reachable',
      mode: its?.mode ?? 'unknown',
      error_kind: null,
      error_text: null,
      diagnostics: [MADE_UP],
      metrics: its?.metrics ?? [],
    },
  }
}

/** Reads `I0.0:14, Q0.0:10` as the server does. */
export function ranges(text: string): IoRange[] {
  const parts = text.split(/[,;\n]/).filter((s) => s.trim())
  return parts.map((s) => {
    const at = s.lastIndexOf(':')
    return { start: s.slice(0, at < 0 ? undefined : at).trim(), count: at < 0 ? 1 : Number(s.slice(at + 1)) }
  })
}

/** Counts on from an address, in the way of counting that its maker has. */
function addresses({ start, count }: IoRange, driver: string, model: string): string[] {
  const [, letters = '', digits = ''] = /^%?([^\d]*)(.*)$/.exec(start) ?? []
  const all = Array.from({ length: Math.min(Math.max(0, count || 0), 256) }, (_, i) => i)
  const dot = digits.lastIndexOf('.')
  if (dot >= 0) {
    const [word, bit] = [digits.slice(0, dot), digits.slice(dot + 1)]
    const size = driver === 'fins' ? 16 : 8
    return all.map((i) => {
      const n = Number(bit) + i
      const last = Number(word.split('.').at(-1)) + Math.floor(n / size)
      const before = word.split('.').slice(0, -1)
      return `${letters}${[...before, last].join('.')}.${String(n % size).padStart(bit.length, '0')}`
    })
  }
  const isOctal = driver === 'delta-dvp' || (driver === 'slmp' && /\bfx/i.test(model))
  const base = isOctal ? 8 : driver === 'slmp' || driver === 'xgt' ? 16 : 10
  const first = Number.parseInt(digits, base) || 0
  return all.map((i) => letters + (first + i).toString(base).toUpperCase().padStart(digits.length, '0'))
}

/** A filling station that takes sixteen steps for a bottle, as in the simulators. */
function station(step: number) {
  const place = step % 16
  const [arrives, leaves] = [place < 4, place > 11]
  const count = Math.floor(step / 16) % 24
  const inputs = [
    ...[true, true, arrives && place > 1, place > 3 && place < 13, place > 9 && !leaves, leaves && place > 13],
    ...[false, false, ...Array.from({ length: 8 }, (_, i) => ((count >> i) & 1) === 1)],
  ]
  return { inputs, outputs: [arrives || leaves, !arrives && !leaves, place === 11, false, true] }
}

const OUTPUT = /^%?(Q|Y|DO|CO|AQ|OUT|CIO100)/i

/** The inputs and outputs of a device that the visitor has added, or nothing when no addresses are known. */
export function guestPins(d: Device, model: Model | undefined, now: number): IoPoint[] | undefined {
  const typed = d.options.io?.trim()
  const list = typed ? ranges(typed) : (model?.io ?? [])
  if (!list.length) return undefined
  const { inputs, outputs } = station(Math.floor(now / 500))
  const seen = { input: 0, output: 0 }
  // The library names the inputs of a model first. What somebody has typed only has its letters.
  const factory = typed ? undefined : model?.digital_inputs
  return list.flatMap((range) => {
    return addresses(range, d.driver ?? '', d.model_id).map((address): IoPoint => {
      const isOutput = factory ? seen.input >= factory : OUTPUT.test(range.start)
      const direction = isOutput ? 'output' : 'input'
      const on = (direction === 'output' ? outputs : inputs)[seen[direction]++] ?? false
      return {
        address,
        direction,
        analog: false,
        value: Number(on),
        unit: '',
        forced: null,
        function: '',
        label: '',
        holder: '',
      }
    })
  })
}
