import { expect, test } from 'vitest'
import type { Account, Bridge, DemoDevice, Device, Role } from '../../api/types'
import { blocksOf, type DemoRow, demoRows, partOf, siftBridges, siftDemo, siftUsers } from './lists'

const numbers = Array.from({ length: 45 }, (_, i) => i + 1)

test('a long list is shown page by page', () => {
  expect(partOf(numbers, 1, 20)).toMatchObject({ at: 1, pages: 3, from: 1, to: 20, total: 45 })
  expect(partOf(numbers, 3, 20)).toMatchObject({ rows: [41, 42, 43, 44, 45], from: 41, to: 45 })
})

test('a page that does not exist is the nearest that does', () => {
  expect(partOf(numbers, 9, 20).at).toBe(3)
  for (const page of [0, -4, Number.NaN]) expect(partOf(numbers, page, 20).at).toBe(1)
  expect(partOf([], 2, 20)).toEqual({ rows: [], at: 1, pages: 1, from: 0, to: 0, total: 0 })
})

test('a long text comes in pieces and loses nothing', () => {
  const text = Array.from({ length: 250 }, (_, i) => `line ${i}`).join('\r\n')
  const blocks = blocksOf(text, 100)
  expect(blocks).toHaveLength(3)
  expect(blocks.join('\n')).toBe(text.replaceAll('\r', ''))
})

const demo = (host: string): DemoDevice => ({ host, actions: ['fault', 'clear'] })
const device = (host: string, name: string) => ({ id: name, host, name, asset_tag: `T-${name}` }) as Device

test('virtual devices stand by name, those without a device last', () => {
  const rows = demoRows(
    [demo('demo-1'), demo('demo-2'), demo('demo-3')],
    [device('demo-3', 'PLC 2'), device('demo-1', 'PLC 10'), device('10.0.0.1', 'PLC 1')],
    () => ({ kind: 'plc', state: 'ok' }),
    'tr',
  )
  expect(rows.map((r) => r.host)).toEqual(['demo-3', 'demo-1', 'demo-2'])
  expect(rows[2]).toEqual(demo('demo-2'))
})

const plant: DemoRow[] = Array.from({ length: 500 }, (_, i) => ({
  ...demo(`demo-${i}`),
  device: device(`demo-${i}`, i % 2 ? `Dolum hattı ${i}` : `Panel ${i}`),
  kind: i % 2 ? 'plc' : 'hmi',
  state: i % 10 ? 'ok' : 'fault',
}))
const all = { q: '', kind: '', state: '' }

test('search and filters narrow the virtual devices together', () => {
  expect(siftDemo(plant, all).rows).toHaveLength(500)
  expect(siftDemo(plant, { ...all, q: 'dolum HATTI 7' }).rows.every((r) => r.kind === 'plc')).toBe(true)
  expect(siftDemo(plant, { ...all, state: 'fault' }).rows).toHaveLength(50)
  expect(siftDemo(plant, { q: '', kind: 'plc', state: 'fault' }).rows).toHaveLength(0)
  expect(siftDemo(plant, { ...all, q: 'yok böyle' }).rows).toHaveLength(0)
})

test('each choice says what it would show beside the other filter', () => {
  const { states, kinds } = siftDemo(plant, { q: '', kind: 'hmi', state: 'fault' })
  expect(Object.fromEntries(states)).toEqual({ fault: 50, ok: 200 })
  expect(Object.fromEntries(kinds)).toEqual({ hmi: 50 })
})

test('the open device stays when a command takes it out of the filter', () => {
  const cleared = plant.map((r): DemoRow => (r.host === 'demo-20' ? { ...r, state: 'ok' } : r))
  const hosts = siftDemo(cleared, { ...all, state: 'fault' }, 'demo-20').rows.map((r) => r.host)
  expect(hosts).toHaveLength(50)
  expect(hosts[2]).toBe('demo-20')
})

const user = (name: string, role: Role) => ({ id: name, name, username: name.toLowerCase(), role }) as Account

test('users stand by role and name', () => {
  const users = [user('Zeki', 'operator'), user('Çiğdem', 'operator'), user('Can', 'operator'), user('Ayşe', 'admin')]
  const { rows, roles } = siftUsers(users, { q: '', role: '' }, 'tr')
  expect(rows.map((u) => u.name)).toEqual(['Ayşe', 'Can', 'Çiğdem', 'Zeki'])
  expect(Object.fromEntries(roles)).toEqual({ operator: 3, admin: 1 })
  expect(siftUsers(users, { q: 'cigdem', role: '' }, 'tr').rows).toHaveLength(1)
  expect(siftUsers(users, { q: '', role: 'admin' }, 'tr').rows.map((u) => u.name)).toEqual(['Ayşe'])
})

test('a bridge is found by its name and by its computer', () => {
  const list = [
    { id: '1', name: 'Mühendislik', host: 'PC-07' },
    { id: '2', name: 'Bakım', host: 'PC-12' },
  ] as Bridge[]
  expect(siftBridges(list, 'muhendis').map((b) => b.id)).toEqual(['1'])
  expect(siftBridges(list, 'pc-12').map((b) => b.id)).toEqual(['2'])
  expect(siftBridges(list, '')).toHaveLength(2)
})
