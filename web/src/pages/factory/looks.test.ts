import { expect, test } from 'vitest'
import type { Device, DeviceStatus } from '../../api/types'
import { keeping } from './looks'

const device = (id: string) => ({ id, host: '10.0.0.1', driver: 's7' }) as Device
const state = (device_id: string, latency_ms: number, condition = 'ok', mode = 'run', diagnostics: unknown[] = []) =>
  [
    device_id,
    { device_id, latency_ms, condition, mode, diagnostics, told: { faults: [], warnings: [], mode: 'run' } },
  ] as unknown as [string, DeviceStatus]

test('an answer that only took longer changes nothing', () => {
  const choose = keeping([device('a'), device('b'), device('c')])
  const first = choose(new Map([state('a', 1), state('b', 1)]))
  expect(first.map((s) => s?.latency_ms)).toEqual([1, 1, undefined])
  expect(choose(new Map([state('a', 9), state('b', 9)]))).toBe(first)

  const stopped = choose(new Map([state('a', 9), state('b', 9, 'ok', 'stop')]))
  expect(stopped).not.toBe(first)
  expect([stopped[0] === first[0], stopped[1]?.mode]).toEqual([true, 'stop'])
  expect(choose(new Map([state('a', 9, 'fault'), state('b', 9, 'ok', 'stop')]))[0]?.condition).toBe('fault')
  // The first word of a device, and one that is gone.
  expect(choose(new Map([state('c', 3)])).map((s) => s?.device_id)).toEqual([undefined, undefined, 'c'])
  expect(keeping([])(new Map())).toEqual([])
})
