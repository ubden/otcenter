import { expect, test } from 'vitest'
import { tickLabel, ticks } from './time'

const local = (...parts: [number, number, number, number?, number?]) => new Date(...parts).getTime()

test('a day is divided at round hours, midnight carries the date', () => {
  const list = ticks(local(2026, 11, 28, 9, 7), local(2026, 11, 29, 9, 7), 8)
  expect(list.map((x) => tickLabel(x, 'en-GB'))).toEqual([
    '12:00',
    '15:00',
    '18:00',
    '21:00',
    '29 Dec',
    '03:00',
    '06:00',
    '09:00',
  ])
})

test('a long life is divided into months and years', () => {
  const list = ticks(local(2025, 9, 14), local(2026, 11, 29), 6)
  expect(list.map((x) => tickLabel(x, 'en-GB'))).toEqual(['2026', 'Apr', 'Jul', 'Oct'])
  expect(ticks(local(2010, 0, 1), local(2026, 0, 1), 4).length).toBeGreaterThan(0)
})
