import { describe, expect, it } from 'vitest'
import type { IoPoint, LiveIo } from '../../../api/types'
import { changes, curve, EVERY, extend, groups, SPAN, stretches, type Watched } from './trace'

const T0 = 1_800_000_000_000

const point = (address: string, value: number | null, more: Partial<IoPoint> = {}): IoPoint => ({
  address,
  direction: 'input',
  analog: false,
  value,
  unit: '',
  forced: null,
  function: '',
  label: '',
  holder: '',
  ...more,
})
const live = (at: number, ...points: IoPoint[]): LiveIo => ({
  read_at: at,
  report: { source: 'process_image', points },
})
type Seen = Watched & { live: LiveIo }
const watch = (values: (number | null)[], step = EVERY) =>
  values.reduce<Seen | undefined>((w, v, i) => extend(w, live(T0 + i * step, point('I0.0', v))), undefined)!

describe('collecting answers', () => {
  it('keeps the visible time and not the same answer twice', () => {
    const long = watch(Array.from({ length: 400 }, (_, i) => i % 2))
    expect(long.past.length).toBeLessThan(100)
    expect(long.past.at(-1)!.at).toBe(T0 + 399 * EVERY)
    const again = extend(long, live(T0 + 399 * EVERY, point('I0.0', 1)))
    expect(again.past).toHaveLength(long.past.length)
  })
})

describe('stretches', () => {
  it('joins equal answers and ends at the present', () => {
    const w = watch([0, 0, 1, 1, 0])
    const list = stretches(w.past, 'I0.0', w.live.read_at)
    expect(list.map((s) => s.value)).toEqual([0, 1])
    expect(list[0]!.to).toBe(list[1]!.from)
    expect(list.at(-1)!.to).toBe(1)
    // The answer of this moment has no length yet and counts from the next look on.
    expect(stretches(w.past, 'I0.0', w.live.read_at + 500).map((s) => s.value)).toEqual([0, 1, 0])
  })

  it('leaves out the time without an answer', () => {
    const w = [T0, T0 + 60_000].reduce<Watched | undefined>(
      (x, at) => extend(x, live(at, point('I0.0', 1))),
      undefined,
    )!
    const list = stretches(w.past, 'I0.0', T0 + 61_000)
    expect(list).toHaveLength(2)
    expect((list[0]!.to - list[0]!.from) * SPAN).toBeCloseTo(EVERY)
    expect(changes(list)).toBe(0)
  })

  it('does not invent a value the device did not give', () => {
    const w = watch([1, null, 1])
    expect(stretches(w.past, 'I0.0', w.live.read_at + 1000)).toHaveLength(2)
    expect(stretches(w.past, 'I9.9', w.live.read_at)).toEqual([])
  })

  it('forgets what has left the picture', () => {
    const w = watch([1, 0])
    expect(stretches(w.past, 'I0.0', T0 + SPAN * 2)).toEqual([])
  })
})

it('counts changes', () => {
  const w = watch([0, 1, 0, 0, 1, 1])
  expect(changes(stretches(w.past, 'I0.0', w.live.read_at + 1000))).toBe(3)
})

describe('curve', () => {
  it('draws steps with the highest value on top', () => {
    const list = [
      { from: 0, to: 0.5, value: 10 },
      { from: 0.5, to: 0.75, value: 20 },
      { from: 0.9, to: 1, value: 15 },
    ]
    expect(curve(list, 100, 10)).toBe('M0 10H50L50 0H75M90 5H100')
  })
  it('puts a constant value in the middle', () => {
    expect(curve([{ from: 0, to: 1, value: 7 }], 100, 10)).toBe('M0 5H100')
  })
})

it('sorts points by what they are for', () => {
  const list = [
    point('Q0.0', 1, { direction: 'output' }),
    point('GPIO1', null, { direction: 'other' }),
    point('I0.0', 0),
  ]
  expect(groups(list).map((g) => g.points[0]!.address)).toEqual(['I0.0', 'Q0.0', 'GPIO1'])
})
