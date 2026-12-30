import { expect, test } from 'vitest'
import { FOLLOWED, gather, merge } from './gather'
import type { DeviceStatus, Event, Job, Live } from './types'

const status = (device_id: string, checked_at: number): Live => ({
  type: 'status',
  data: { device_id, checked_at } as DeviceStatus,
})
const event = (id: number, kind = 'device.offline'): Live => ({ type: 'event', data: { id, kind } as Event })

test('of several answers of one device only the newest counts', () => {
  const { statuses } = gather([status('a', 1), status('b', 1), status('a', 2)])
  expect([...statuses.values()].map((s) => [s.device_id, s.checked_at])).toEqual([
    ['a', 2],
    ['b', 1],
  ])
})

test('every event is told, but the list is asked for once', () => {
  const { events, stale } = gather([event(1), event(2), { type: 'history', data: 'a' }, { type: 'history', data: 'b' }])
  expect(events.length).toBe(2)
  expect(stale.map((key) => key.join('/'))).toEqual([
    'events',
    'versions/a',
    'version',
    'backups',
    'watches',
    'running/a',
    'load/a',
    'versions/b',
    'running/b',
    'load/b',
  ])
})

test('the lost ways are asked for only when something about them has changed', () => {
  expect(gather([event(1)]).stale).toEqual([['events']])
  expect(gather([event(1, 'way.back'), event(2, 'way.lost')]).stale).toEqual([['events'], ['ways']])
})

test('whatever a message changes is asked for again when the connection opens', () => {
  const one = ['history', 'card_images', 'screen', 'data'].map((type) => ({ type, data: 'a' }) as Live)
  const { stale } = gather([event(1, 'way.lost'), ...one, { type: 'copies' }, { type: 'seen' }, { type: 'inventory' }])
  expect([...new Set([...stale.map(([key]) => key!), 'jobs'])].sort()).toEqual([...FOLLOWED].sort())
})

test('a gap in the messages asks for everything again', () => {
  expect(gather([status('a', 1), { type: 'resync' }]).resync).toBe(true)
  expect(gather([status('a', 1)]).resync).toBe(false)
})

test('changed entries keep their place and new ones are added', () => {
  const job = (id: string, state: string) => ({ id, state }) as unknown as Job
  const old = [job('2', 'running'), job('1', 'done')]
  const fresh = new Map([
    ['2', job('2', 'done')],
    ['3', job('3', 'queued')],
    ['4', job('4', 'queued')],
  ])
  expect(merge(old, fresh, (j) => j.id, true).map((j) => `${j.id} ${j.state}`)).toEqual([
    '4 queued',
    '3 queued',
    '2 done',
    '1 done',
  ])
  expect(merge(old, new Map(), (j) => j.id)).toBe(old)
})
