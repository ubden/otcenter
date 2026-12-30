import { expect, test } from 'vitest'
import type { CopyTarget, DeviceStatus, Event } from '../../api/types'
import { dayRows, ending, endingsIn, endingsOf, grouped, incidents } from './incidents'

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
const status = (condition: string, codes: string[] = [], told: Partial<DeviceStatus['told']> = {}) =>
  ({
    condition,
    diagnostics: codes.map((code) => ({ code, severity: 'warning' })),
    mode: 'run',
    told: { faults: [], warnings: [], mode: 'run', ...told },
  }) as unknown as DeviceStatus
const found = (...list: string[]) => ({ findings: list.map((code) => ({ code })) })
const standing = (...list: string[]) => list.map((code) => ({ code, text: { tr: '', en: '' }, since: 1000 }))
/** The server sends the newest event first. */
const from = (...events: Event[]) => incidents(events.toReversed())

test('a beginning and its end are one incident', () => {
  const [link] = from(event(1000, 'device.offline', 'fault'), event(5000, 'device.online', 'info', { after_ms: 4000 }))
  expect(link).toMatchObject({ topic: 'link', from: 1000, to: 5000, open: true })
  expect(ending(link!, {})).toBe('over')
  // Nobody saw the end of the first one.
  const twice = from(event(1000, 'device.offline', 'fault'), event(5000, 'device.offline', 'fault'))
  expect(twice.map((x) => [x.from, x.to, !!x.blind])).toEqual([
    [5000, null, false],
    [1000, 5000, true],
  ])
})

test('a lost broker is one incident for all devices behind it', () => {
  const way = (at: number, kind: string, address: string) => ({
    ...event(at, kind, kind === 'way.lost' ? 'fault' : 'info', { way: address }),
    device_id: null,
  })
  const lost = [way(1000, 'way.lost', 'a:1883'), way(2000, 'way.lost', 'b:1883')]
  const list = from(...lost, way(3000, 'way.back', 'a:1883'))
  const ways = ['b:1883']
  expect(list.map((x) => [x.topic, x.from, x.to, ending(x, { ways })])).toEqual([
    ['link', 2000, null, 'lasts'],
    ['link', 1000, 3000, 'over'],
  ])
  // Its return was not noted.
  expect(ending(list[0]!, { ways: [] })).toBe('unsure')
  // Nobody asks there any more, so nobody saw it come back.
  const [unused] = from(...lost, way(3000, 'way.unused', 'b:1883'))
  expect([unused!.to, ending(unused!, { ways })]).toEqual([3000, 'unsure'])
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

test('a fault outlasts a lost connection until its end is told', () => {
  const dark = [event(1000, 'device.fault', 'fault', found('E1')), event(2000, 'device.offline', 'fault')]
  const back = event(3000, 'device.online', 'info')
  const still = from(...dark, back)
  expect(still.map((x) => [x.topic, x.to])).toEqual([
    ['link', 3000],
    ['fault', null],
  ])
  // Older servers did not say which one.
  for (const which of [{}, { ...found('E1'), left: 0 }]) {
    const over = from(...dark, back, event(3000, 'device.recovered', 'info', which))
    expect(over.map((x) => x.to)).toEqual([3000, 3000])
  }
  const [, fault] = from(...dark)
  const now = (condition: string, codes: string[] = [], told = standing('E1')) => ({
    status: status(condition, codes, { faults: told }),
  })
  expect(ending(fault!, now('offline'))).toBe('dark')
  expect(ending(fault!, now('fault', ['E1']))).toBe('lasts')
  // Another fault is there, and this one could not be looked for.
  expect(ending(fault!, now('fault', ['E2']))).toBe('dark')
  expect(ending(fault!, now('ok', [], []))).toBe('unsure')
  expect(ending(fault!, {})).toBe('unsure')
})

test('a second fault does not hide behind the first', () => {
  const fault = (at: number, ...list: string[]) => event(at, 'device.fault', 'fault', found(...list))
  const gone = (at: number, left: number, ...list: string[]) =>
    event(at, 'device.recovered', 'info', { ...found(...list), left })
  const list = from(fault(1000, 'E1'), fault(2000, 'E2'), gone(3000, 1, 'E1'))
  expect(list.map((x) => [x.from, x.to])).toEqual([
    [2000, null],
    [1000, 3000],
  ])
  // The end of the first was never noted, and now nothing is left.
  const late = from(fault(1000, 'E1'), fault(2000, 'E2'), gone(3000, 0, 'E2'))
  expect(late.map((x) => [x.from, x.to, !!x.blind])).toEqual([
    [2000, 3000, false],
    [1000, 3000, true],
  ])
  // The same one again.
  const again = from(fault(1000, 'E1'), fault(5000, 'E1'))
  expect(again.map((x) => [x.from, x.to, !!x.blind])).toEqual([
    [5000, null, false],
    [1000, 5000, true],
  ])
})

test('every warning has an end of its own', () => {
  const warn = (at: number, ...list: string[]) => event(at, 'device.warning', 'warning', found(...list))
  const clear = (at: number, ...list: string[]) => event(at, 'device.cleared', 'info', found(...list))
  const [leak] = from(warn(1000, 'leak'), clear(9000, 'leak'))
  expect(leak).toMatchObject({ topic: 'warning', from: 1000, to: 9000, open: true })
  const both = [warn(1000, 'leak', 'battery'), warn(2000, 'radio')]
  const ends = (...more: Event[]) => from(...both, ...more).map((x) => [x.from, x.to])
  expect(ends(clear(3000, 'leak'))).toEqual([
    [2000, null],
    [1000, null],
  ])
  expect(ends(clear(3000, 'leak'), clear(4000, 'battery'))).toEqual([
    [2000, null],
    [1000, 4000],
  ])
  // Its beginning is older than the list.
  const late = event(5000, 'device.cleared', 'info', { ...found('gas'), after_ms: 4500 })
  expect(ends(late)).toHaveLength(3)

  const [radio, wet] = from(...both)
  const now = (condition: string, codes: string[] = []) => ({
    status: status(condition, codes, { warnings: standing('leak') }),
  })
  expect(ending(wet!, now('warning', ['leak']))).toBe('lasts')
  expect(ending(radio!, now('warning', ['leak']))).toBe('unsure')
  expect(ending(wet!, now('unknown'))).toBe('dark')
  // What Zigbee2MQTT kept says how it was, not how it is.
  expect(ending(wet!, now('unknown', ['leak']))).toBe('dark')
})

test('a machine that stands still when nobody hears it may be running by now', () => {
  const [stop] = from(event(1000, 'device.mode', 'warning', { from: 'run', to: 'stop' }))
  const now = (mode: string, last: string) => ({
    status: { ...status('ok', [], { mode: last as DeviceStatus['mode'] }), mode } as DeviceStatus,
  })
  expect(ending(stop!, now('stop', 'stop'))).toBe('lasts')
  expect(ending(stop!, now('unknown', 'stop'))).toBe('dark')
  expect(ending(stop!, now('run', 'run'))).toBe('unsure')
  const change = event(2000, 'device.mode', 'warning', { from: 'stop', to: 'program' })
  expect(from(stop!.event, change).map((x) => [x.from, x.to])).toEqual([
    [2000, null],
    [1000, 2000],
  ])
})

test('without a recorded end only the device can say that it lasts', () => {
  const [x] = from(event(1000, 'device.offline', 'fault'))
  expect(ending(x!, { status: status('offline') })).toBe('lasts')
  expect(ending(x!, { status: status('ok') })).toBe('unsure')
  expect(ending(x!, {})).toBe('unsure')
  const [program] = from(event(1000, 'program.changed', 'warning'))
  expect(ending(program!, {})).toBe('moment')
})

test('repetitions stand together, different faults do not', () => {
  const fault = (at: number, code: string) => event(at, 'device.fault', 'fault', { findings: [{ code }] })
  const list = from(fault(1, 'A'), fault(2, 'B'), fault(3, 'A'), fault(4, 'A'))
  expect(grouped(list).map((g) => g.map((x) => x.from))).toEqual([[4, 3, 1], [2]])
  expect(grouped(list, 4)).toHaveLength(4)
})

test('no change of a recipe hides behind another one', () => {
  const change = (at: number) => event(at, 'data.recipe_changed', 'warning', { files: ['RECIPE/a.csv'] })
  expect(grouped(from(change(1), change(2), change(3)))).toHaveLength(3)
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

test('what has no known end reaches only as far as somebody knows', () => {
  const at = new Date(2026, 0, 11, 8, 0).getTime()
  const now = at + 30 * 3_600_000
  const list = from(event(at, 'device.fault', 'fault', found('E1')))
  const until = (x: (typeof list)[number]) => (ending(x, {}) === 'unsure' ? x.from : (x.to ?? now))
  const rows = dayRows(list, at, now, 7, 0, until)
  expect(rows.map((r) => r.pieces.length)).toEqual([0, 1])
  expect(rows[1]!.pieces[0]).toMatchObject({ from: at, to: at })
})

test('a missing second copy lasts until its place takes copies again', () => {
  const mine = (at: number, kind: string) => ({ ...event(at, kind, 'warning', { target: 'nas' }), device_id: null })
  const [open] = from(mine(1000, 'copy.lost'))
  const at = (state: CopyTarget['state']) => ({ copies: [{ id: 'nas', state } as CopyTarget] })
  expect(ending(open!, at('late'))).toBe('lasts')
  expect(ending(open!, at('ok'))).toBe('unsure')
  // The place was removed.
  expect(ending(open!, { copies: [] })).toBe('unsure')
  const [over] = from(mine(1000, 'copy.lost'), mine(5000, 'copy.back'))
  expect(ending(over!, at('ok'))).toBe('over')
})

test('a line is drawn anew once a minute only while something in it lasts', () => {
  const group = grouped(from(event(1000, 'device.fault', 'fault'), event(9000, 'device.recovered', 'info')))[0]!
  const at = new Date(2026, 11, 30, 12, 0, 10).getTime()
  const over = endingsOf(group, () => 'over', at)
  expect(endingsOf(group, () => 'over', at + 3 * 60_000)).toBe(over)
  // The day has a name in the line, and that changes at midnight.
  expect(endingsOf(group, () => 'over', at + 13 * 3_600_000)).not.toBe(over)
  const lasts = endingsOf(group, () => 'lasts', at)
  expect(endingsOf(group, () => 'lasts', at + 20_000)).toBe(lasts)
  expect(endingsOf(group, () => 'lasts', at + 60_000)).not.toBe(lasts)
  expect(endingsIn(lasts)).toEqual(['lasts'])
})

test('a device that goes and comes all day is one line', () => {
  const list = Array.from({ length: 400 }, (_, i) => [
    event(i * 1000, 'device.offline', 'fault'),
    event(i * 1000 + 500, 'device.online', 'info', { after_ms: 500 }),
  ]).flat()
  const lines = grouped(from(...list))
  expect(lines.map((g) => g.length)).toEqual([400])
})
