import { expect, test } from 'vitest'
import type { Event } from '../../api/types'
import { dayRows, ending, grouped, incidents } from './incidents'

let id = 0
const event = (at: number, kind: string, severity: Event['severity'], data: object = {}, device = 'a'): Event => ({
  id: ++id,
  at,
  device_id: device,
  kind,
  severity,
  data: data as Event['data'],
  acknowledged_by: null,
  acknowledged_at: null,
})
/** The server sends the newest event first. */
const from = (...events: Event[]) => incidents(events.toReversed())

test('a beginning and its end are one incident', () => {
  const [link] = from(event(1000, 'device.offline', 'fault'), event(5000, 'device.online', 'info', { after_ms: 4000 }))
  expect(link).toMatchObject({ topic: 'link', from: 1000, to: 5000, open: true })
  expect(ending(link!, undefined)).toBe('over')
})

test('a lost broker is one incident for all devices behind it', () => {
  const way = (at: number, kind: string, address: string) => ({
    ...event(at, kind, kind === 'way.lost' ? 'fault' : 'info', { way: address }),
    device_id: null,
  })
  const list = from(way(1000, 'way.lost', 'a:1883'), way(2000, 'way.lost', 'b:1883'), way(3000, 'way.back', 'a:1883'))
  expect(list.map((x) => [x.topic, x.from, x.to])).toEqual([
    ['link', 2000, null],
    ['link', 1000, 3000],
  ])
})

test('devices do not end the incidents of each other', () => {
  const list = from(
    event(1000, 'device.offline', 'fault'),
    event(2000, 'device.online', 'info', { after_ms: 500 }, 'b'),
  )
  expect(list.map((x) => [x.event.device_id, x.from, x.to])).toEqual([
    ['b', 1500, 2000],
    ['a', 1000, null],
  ])
})

test('a fault survives a lost connection only when it is reported again', () => {
  const gone = from(
    event(1000, 'device.fault', 'fault'),
    event(2000, 'device.offline', 'fault'),
    event(3000, 'device.online', 'info'),
  )
  expect(gone.at(-1)).toMatchObject({ topic: 'fault', to: 3000 })
  const still = from(
    event(1000, 'device.fault', 'fault'),
    event(2000, 'device.offline', 'fault'),
    event(3000, 'device.online', 'info'),
    event(3001, 'device.fault', 'fault'),
  )
  expect(still.filter((x) => x.topic === 'fault').map((x) => x.to)).toEqual([null, null])
})

test('without a recorded end only the device can say that it lasts', () => {
  const [x] = from(event(1000, 'device.offline', 'fault'))
  expect(ending(x!, { condition: 'offline' } as never)).toBe('lasts')
  expect(ending(x!, { condition: 'ok' } as never)).toBe('unsure')
  const [program] = from(event(1000, 'program.changed', 'warning'))
  expect(ending(program!, undefined)).toBe('moment')
})

test('repetitions stand together, different faults do not', () => {
  const fault = (at: number, code: string) => event(at, 'device.fault', 'fault', { findings: [{ code }] })
  const list = from(fault(1, 'A'), fault(2, 'B'), fault(3, 'A'), fault(4, 'A'))
  expect(grouped(list).map((g) => g.map((x) => x.from))).toEqual([[4, 3, 1], [2]])
  expect(grouped(list, 4)).toHaveLength(4)
})

test('an incident over midnight stands in both days', () => {
  const night = new Date(2026, 0, 10, 23, 0).getTime()
  const morning = new Date(2026, 0, 11, 1, 0).getTime()
  const now = new Date(2026, 0, 11, 9, 0).getTime()
  const list = from(event(night, 'device.offline', 'fault'), event(morning, 'device.online', 'info'))
  const rows = dayRows(list, night, now, 7, 0)
  expect(rows).toHaveLength(2)
  expect(rows[0]!.pieces[0]).toMatchObject({ from: rows[0]!.day, to: morning })
  expect(rows[1]!.pieces[0]).toMatchObject({ from: night, to: rows[0]!.day })
})

test('what happens at the same time gets a lane of its own', () => {
  const at = new Date(2026, 0, 11, 8, 0).getTime()
  const list = from(
    event(at, 'device.offline', 'fault'),
    event(at + 1000, 'device.fault', 'fault', {}, 'b'),
    event(at + 3_600_000, 'device.online', 'info'),
  )
  expect(dayRows(list, at, at + 7_200_000, 7, 0)[0]!.pieces.map((p) => p.lane)).toEqual([0, 1])
})
