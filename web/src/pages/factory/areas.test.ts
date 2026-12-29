import { expect, test } from 'vitest'
import type { Area } from '../../api/types'
import { matches } from '../../text'
import { areaOptions, trail, within } from './areas'

const area = (id: string, parent_id: string | null) => ({ id, parent_id, name: id }) as Area
// Children listed before their parents on purpose.
const areas = [area('c', 'b'), area('b', 'a'), area('d', 'a'), area('a', null)]

test('areas come in tree order', () => {
  expect(areaOptions(areas).map((x) => `${x.depth}${x.area.id}`)).toEqual(['0a', '1b', '2c', '1d'])
})

test('an area contains itself and everything below it', () => {
  expect([...within(areas, 'b')].sort()).toEqual(['b', 'c'])
  expect(within(areas, 'a').size).toBe(4)
})

test('the way to an area starts at the plant', () => {
  expect(trail(areas, 'c').map((a) => a.id)).toEqual(['a', 'b', 'c'])
})

test('search ignores case and Turkish letters', () => {
  expect(matches('dolum hatti', 'Dolum Hattı')).toBe(true)
  expect(matches('IŞIK', 'ışık kulesi')).toBe(true)
  expect(matches('istanbul', 'İSTANBUL')).toBe(true)
  expect(matches('315 siemens', 'Siemens', null, 'CPU 315-2')).toBe(true)
  expect(matches('delta', 'Siemens')).toBe(false)
})
