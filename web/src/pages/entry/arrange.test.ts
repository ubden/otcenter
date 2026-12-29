import { expect, test } from 'vitest'
import { arrange } from './arrange'
import { DEMO } from './demo'

const height = (rails: { height: number }[]) => rails.reduce((sum, r) => sum + r.height, 0)
const areas = (n: number) => Array.from({ length: n }, (_, i) => ({ key: `${i}`, name: `${i}`, devices: [] }))

test('the rails never need more room than the wall has', () => {
  for (const room of [
    { w: 830, h: 560 },
    { w: 390, h: 170 },
  ])
    for (const rails of [DEMO, areas(3), areas(40), [...areas(40), ...DEMO]])
      expect(height(arrange(rails, room).rails)).toBeLessThanOrEqual(room.h + 0.01)
})

test('areas that find no place are counted', () => {
  const { rails, hidden } = arrange(areas(40), { w: 830, h: 560 })
  expect(rails.length + hidden).toBe(40)
  expect(hidden).toBeGreaterThan(0)
})

test('a small wall carries all devices on one rail', () => {
  const { rails } = arrange([...areas(2), ...DEMO], { w: 390, h: 170 })
  expect(rails.map((r) => r.rail.devices.length)).toEqual([7])
})
