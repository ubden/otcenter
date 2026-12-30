import { expect, test } from 'vitest'
import type { Device, DeviceStatus, Event, EventPage } from '../../api/types'
import { startOfDay } from '../log/days'
import { dayRows, ending, type Present } from './incidents'
import { hourOf, isOf, loaded, waitingKey } from './loaded'

const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

/** The time of an event follows its number, so that a test shows both at a glance. */
const event = (id: number, kind: string, severity: Event['severity'], data: object = {}, device = 'a'): Event => ({
  id,
  at: id * HOUR,
  device_id: device,
  kind,
  severity,
  data: data as Event['data'],
  acknowledged_by: null,
  acknowledged_at: null,
})
const found = (...list: string[]) => ({ findings: list.map((code) => ({ code })) })
const fault = (id: number, code = 'E1', device = 'a') => event(id, 'device.fault', 'fault', found(code), device)
const over = (id: number, since: number, code = 'E1', device = 'a') =>
  event(id, 'device.recovered', 'info', { ...found(code), left: 0, after_ms: (id - since) * HOUR + 300 }, device)
const page = (events: Event[], waiting: Event[] = [], cut = false): EventPage => ({ events, waiting, cut })
const now = (condition: string, code: string, since: number, seen = true): Present => ({
  status: {
    condition,
    since,
    mode: 'run',
    told: { faults: [{ code, since, text: { tr: '', en: '' } }], warnings: [], mode: 'run' },
    diagnostics: seen ? [{ code, severity: 'fault' }] : [],
  } as unknown as DeviceStatus,
})

test('a deleted device takes its events along', () => {
  const list = [fault(3), fault(2, 'E1', 'gone'), { ...event(1, 'copy.lost', 'warning'), device_id: null }]
  expect(list.filter(isOf([{ id: 'a' } as Device])).map((e) => e.id)).toEqual([3, 1])
  expect(list.filter(isOf([])).map((e) => e.id)).toEqual([1])
})

test('an old alarm that nobody has seen is on the page', () => {
  const { list, oldest, missing } = loaded([page([fault(900, 'E2', 'b'), fault(800, 'E3', 'c')], [fault(5)])], true)
  expect(list.map((x) => [x.event.id, x.open])).toEqual([
    [900, true],
    [800, true],
    [5, true],
  ])
  // The time from which on everything is here is that of the pages.
  expect([oldest?.id, missing]).toEqual([800, false])
  expect(loaded([], false)).toEqual({ list: [], oldest: undefined, missing: false })
})

test('nobody claims that the end of an old alarm was not recorded: it is not loaded', () => {
  const [x] = loaded([page([], [fault(5)])], true).list
  expect(ending(x!, {})).toBe('unloaded')
  // The same trouble stands now. It is this one only when it began with it.
  expect(ending(x!, now('fault', 'E1', 5 * HOUR - 200))).toBe('lasts')
  expect(ending(x!, now('unknown', 'E1', 5 * HOUR - 200, false))).toBe('dark')
  expect(ending(x!, now('fault', 'E1', 700 * HOUR))).toBe('unloaded')
  const [gone] = loaded([page([], [event(5, 'device.offline', 'fault')])], true).list
  expect(ending(gone!, now('offline', 'E1', 5 * HOUR))).toBe('lasts')
  expect(ending(gone!, now('offline', 'E1', 700 * HOUR))).toBe('unloaded')
  // The way is lost now, but perhaps once more and not still.
  const lost = { ...event(5, 'way.lost', 'fault', { way: 'x:1883' }), device_id: null }
  const [way] = loaded([page([], [lost])], true).list
  expect(ending(way!, { ways: ['x:1883'] })).toBe('unloaded')
  // Loaded in one piece, the end would be known.
  const [whole] = loaded([page([fault(5)])], false).list
  expect(ending(whole!, {})).toBe('unsure')
})

test('an old beginning and a later end belong together only when the time says so', () => {
  const ends = (...events: Event[]) =>
    loaded([page(events, [fault(5)])], true).list.map((x) => [x.event.id, x.from / HOUR, x.to && x.to / HOUR])
  // The end is told once, at its beginning.
  expect(ends(over(900, 5), fault(800, 'E9', 'b'))).toEqual([
    [800, 800, null],
    [5, 5, 900],
  ])
  // This one began at another time, with another code or at another device.
  const other = [over(900, 600), over(900, 5, 'E2'), over(900, 5, 'E1', 'b')]
  for (const e of other) {
    const list = ends(e, fault(800, 'E9', 'c'))
    expect(list.map(([id]) => id)).toEqual([900, 800, 5])
    expect(list[2]).toEqual([5, 5, null])
  }
})

test('an old outage of a way ends with its return, which names no codes', () => {
  const way = (id: number, kind: string, severity: Event['severity'], data: object) => ({
    ...event(id, kind, severity, { way: 'x:1883', ...data }),
    device_id: null,
  })
  const lost = way(5, 'way.lost', 'fault', found('mqtt.broker'))
  const back = (since: number) => way(900, 'way.back', 'info', { after_ms: (900 - since) * HOUR })
  const ends = (e: Event) => loaded([page([e], [lost])], true).list.map((x) => [x.event.id, x.to && x.to / HOUR])
  expect(ends(back(5))).toEqual([[5, 900]])
  expect(ends(back(700))).toEqual([
    [900, 900],
    [5, null],
  ])
})

test('an older page brings what waits along at its own place', () => {
  const waiting = [fault(300), fault(5)]
  const first = page([fault(900, 'E2', 'b')], waiting, true)
  const second = page([over(400, 300), fault(300)])
  const { list, oldest, missing } = loaded([first, second], true)
  expect(list.map((x) => [x.event.id, x.to && x.to / HOUR, !!x.apart])).toEqual([
    [900, null, false],
    [300, 400, false],
    [5, null, true],
  ])
  expect([oldest?.id, missing]).toEqual([300, true])
  // With the last page nothing is missing any more.
  expect(loaded([first, page([over(400, 300), ...waiting])], false).missing).toBe(false)
})

test('nobody says that nothing waits while some may be missing', () => {
  expect([0, 1, 2].map((n) => waitingKey(n, false))).toEqual(['events_clear', 'events_waiting_one', 'events_waiting_n'])
  expect([0, 1, 2].map((n) => waitingKey(n, true))).toEqual([
    'events_waiting_unsure',
    'events_waiting_more',
    'events_waiting_more',
  ])
})

test('hours that are not loaded do not look quiet', () => {
  const noon = new Date(2026, 0, 11, 12, 0).getTime()
  const since = noon + 30 * MINUTE
  const hours = [noon - HOUR, noon, noon + HOUR]
  // Of the hour of the oldest event only a part is here.
  expect(hours.map((h) => hourOf(h, since, true))).toEqual(['unloaded', 'unloaded', 'known'])
  expect(hours.map((h) => hourOf(h, since, false))).toEqual(['before', 'known', 'known'])
  // An old alarm stands in the days that are not loaded.
  const old = { ...fault(1), at: startOfDay(noon) - 3 * DAY + 10 * HOUR }
  const { list } = loaded([page([{ ...fault(2, 'E2', 'b'), at: since }], [old])], true)
  const rows = dayRows(list, 0, noon + 6 * HOUR, 7, 0, (x) => x.from)
  expect(rows.map((r) => r.pieces.map((p) => p.x.event.id))).toEqual([[2], [], [], [1], [], [], []])
})
