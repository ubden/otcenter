import { expect, test } from 'vitest'
import type { Area, Device, DeviceStatus } from '../../api/types'
import { areaStates } from './areaStates'

const area = (id: string, parent_id: string | null) => ({ id, parent_id, name: id }) as Area
// Children listed before their parents on purpose.
const areas = [area('c', 'b'), area('b', 'a'), area('d', 'a'), area('a', null)]
const device = (id: string, area_id: string, host = '10.0.0.1') => ({ id, area_id, host, driver: 's7' }) as Device
const devices = [device('1', 'c'), device('2', 'c'), device('3', 'b'), device('4', 'a'), device('5', 'c', '')]
const states = (o: Record<string, string>) =>
  new Map(
    Object.entries(o).map(([id, condition]) => [
      id,
      { device_id: id, condition, told: { faults: [], warnings: [], mode: 'run' } } as unknown as DeviceStatus,
    ]),
  )

test('an area counts itself and everything below it, and names only its own troubles', () => {
  const now = areaStates(areas, devices, states({ 1: 'fault', 2: 'fault', 3: 'warning', 4: 'ok' }))
  expect(now.get('a')).toEqual({ n: 5, c: 'fault', troubles: [] })
  expect(now.get('b')).toEqual({ n: 4, c: 'fault', troubles: [{ c: 'warning', n: 1 }] })
  expect(now.get('c')).toEqual({ n: 3, c: 'fault', troubles: [{ c: 'fault', n: 2 }] })
  expect(now.get('d')).toEqual({ n: 0, c: 'none', troubles: [] })
})

test('only what has changed is a new object', () => {
  const first = areaStates(areas, devices, states({ 1: 'fault', 2: 'ok', 3: 'ok', 4: 'ok' }))
  expect(areaStates(areas, devices, states({ 1: 'fault', 2: 'ok', 3: 'ok', 4: 'ok' }), first)).toBe(first)
  // The worst of `b` and `a` stays, only `c` counts one more.
  const next = areaStates(areas, devices, states({ 1: 'fault', 2: 'fault', 3: 'ok', 4: 'ok' }), first)
  expect(next).not.toBe(first)
  expect(['a', 'b', 'c', 'd'].filter((id) => next.get(id) !== first.get(id))).toEqual(['c'])
  // An area that is gone, and one that is new.
  expect(areaStates(areas.slice(1), devices, states({}), next).has('c')).toBe(false)
  const more = [...areas, area('e', 'd')]
  expect(areaStates(more, devices, states({}), next).get('e')?.n).toBe(0)
})
