import { expect, test } from 'vitest'
import type { Condition, Sample } from '../../api/types'
import { niceTop, seriesOf } from './response'

const sample = (at: number, latency_ms: number | null, condition: Condition = latency_ms == null ? 'offline' : 'ok') =>
  ({ at, latency_ms, condition }) as Sample
const every = (from: number, to: number, ms = 5) =>
  Array.from({ length: (to - from) / 10 }, (_, i) => sample(from + i * 10, ms))

test('a long pause breaks the line, a short one does not', () => {
  const s = seriesOf([...every(0, 300), ...every(330, 600), ...every(900, 1000)], 0, 1000, 20)
  expect(s.lines).toHaveLength(2)
  expect(s.gaps).toEqual([[590, 900]])
  expect(s.states).toEqual([
    { from: 0, to: 12, condition: 'ok' },
    { from: 18, to: 20, condition: 'ok' },
  ])
})

test('unanswered checks break the line and are marked', () => {
  const s = seriesOf(
    [...every(0, 400), ...[400, 410, 420, 430, 440].map((at) => sample(at, null)), ...every(450, 1000)],
    0,
    1000,
    20,
  )
  expect(s.lines.map((l) => l.length)).toEqual([8, 11])
  expect(s.failures).toEqual([{ from: 8, to: 9, condition: 'offline' }])
  expect(s.gaps).toEqual([])
})

test('a single slow answer stays visible beside the usual one', () => {
  const [slot] = seriesOf([sample(0, 4), sample(10, 90), sample(20, 5), sample(30, 5)], 0, 40, 1).slots
  expect(slot).toMatchObject({ mid: 5, min: 4, max: 90, checks: 4, failed: 0 })
})

test('fewer checks than steps still belong together', () => {
  const s = seriesOf([sample(0, 5), sample(100, 5), sample(200, 5, 'fault'), sample(300, 5)], 0, 300, 100)
  expect(s.lines).toHaveLength(1)
  expect(s.states.map((x) => x.condition)).toEqual(['ok', 'fault', 'ok'])
})

test('the scale ends at a round number', () => {
  expect([3, 11, 42, 180].map(niceTop)).toEqual([3, 20, 60, 200])
})
