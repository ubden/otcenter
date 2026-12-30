import { expect, test } from 'vitest'
import type { Event } from '../api/types'
import { covers, topics } from './topics'

const event = (kind: string, codes: string[] = [], more: object = {}, device_id: string | null = 'a') =>
  topics({ kind, device_id, data: { findings: codes.map((code) => ({ code })), ...more } } as unknown as Event)

test('a message goes only when everything in it is told anew', () => {
  const water = event('device.warning', ['water'])
  expect(covers(event('device.warning', ['battery']), water)).toBe(false)
  expect(covers(event('device.cleared', ['water'], { left: 1 }), water)).toBe(true)
  const both = event('device.warning', ['water', 'battery'])
  expect(covers(event('device.cleared', ['water'], { left: 1 }), both)).toBe(false)
  expect(covers(event('device.cleared', ['water'], { left: 0 }), both)).toBe(true)
  expect(covers(event('device.recovered', [], { left: 0 }), both)).toBe(false)
  expect(covers(event('device.cleared', ['water'], { left: 0 }, 'b'), water)).toBe(false)
})

test('a broken connection and a fault are two things', () => {
  const lost = event('device.offline')
  expect(covers(event('device.online'), lost)).toBe(true)
  expect(covers(event('device.fault', ['1']), lost)).toBe(false)
  expect(covers(event('device.online'), event('device.fault', ['1']))).toBe(false)
  // Two brokers fail at the same time.
  const way = (kind: string, name: string) => event(kind, [], { way: name }, null)
  expect(covers(way('way.lost', 'b:1883'), way('way.lost', 'a:1883'))).toBe(false)
  expect(covers(way('way.back', 'a:1883'), way('way.lost', 'a:1883'))).toBe(true)
})

test('what tells something of its own stays', () => {
  expect(covers(event('device.online'), event('program.changed'))).toBe(false)
  expect(covers(undefined, undefined)).toBe(false)
})
