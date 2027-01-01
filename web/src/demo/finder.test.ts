import { expect, test } from 'vitest'
import type { Entry } from '../api/queries'
import type { AuditEntry, Device, DiscoveryNetwork, DiscoveryStep, DriverInfo } from '../api/types'
import { hits } from '../pages/devices/finder/found'
import { rangeOf } from './finder'
import { demo } from './testing'

const it = await demo()
const devices = await it.ask<Device[]>('GET', '/devices')
type Seen = Extract<DiscoveryStep, { kind: 'device' }>

async function search(input: object) {
  const reader = (await it.ask<ReadableStream<string>>('POST', '/discovery', input)).getReader()
  let text = ''
  for (let part = await reader.read(); !part.done; part = await reader.read()) text += part.value
  const steps = text
    .trim()
    .split('\n')
    .map((l) => JSON.parse(l) as DiscoveryStep)
  expect(steps.at(-1)?.kind).toBe('finished')
  return { steps, found: steps.filter((s): s is Seen => s.kind === 'device') }
}

test('a search of the virtual plant finds what is added and what is not', async () => {
  const [network] = await it.ask<DiscoveryNetwork[]>('GET', '/discovery/networks')
  const { found, steps } = await search({ range: network!.range })
  const known = new Set(found.flatMap((d) => d.known))
  // What talks through a broker has no address of its own; the search names the broker.
  const drivers = await it.ask<DriverInfo[]>('GET', '/drivers')
  const isBehind = (d: Device) => drivers.find((i) => i.id === d.driver)?.transport === 'mqtt'
  expect(devices.filter((d) => d.driver && !isBehind(d) && !known.has(d.id)).map((d) => d.name)).toEqual([])
  const brokers = new Set(devices.filter(isBehind).map((d) => d.host))
  expect(brokers.size).toBeGreaterThan(0)
  for (const host of brokers) expect(found.find((d) => d.address === host)).toMatchObject({ ports: [1883], known: [] })
  expect(steps.filter((s) => s.kind === 'progress').at(-1)).toMatchObject({ done: 62, total: 62 })

  // Whatever says what it is stands in the library, or the visitor could not add it with a click.
  const { vendors } = await it.server.fill().then(() => it.ask<{ vendors: never[] }>('GET', '/library'))
  const entries = vendors.flatMap(({ vendor, families }: { vendor: Entry['vendor']; families: Entry['family'][] }) =>
    families.flatMap((family) => family.models.map((model) => ({ vendor, family, model }) as Entry)),
  )
  const strange = hits(
    found.filter((d) => !d.known.length && !brokers.has(d.address)),
    {},
    entries,
  )
  expect(strange.map((h) => h.entry?.model.id)).toEqual([
    'siemens.s7-300.cpu-315-2-pn-dp',
    'siemens.s7-1500.cpu-1511-1',
    'rockwell.compactlogix-5370.l24er-qb1b',
    'schneider.m221.tm221ce24t',
    undefined,
  ])
})

test('a search for a protocol leaves the others out, and the audit log names it', async () => {
  const { found } = await search({ range: '127.77.0.10-60', driver: 's7' })
  expect(found.filter((d) => d.ways.length).map((d) => d.address)).toEqual([
    '127.77.0.11',
    '127.77.0.21',
    '127.77.0.51',
  ])
  const [last] = await it.ask<AuditEntry[]>('GET', '/audit?limit=1')
  expect(last).toMatchObject({ action: 'network.search', target: '127.77.0.10-60', detail: { driver: 's7' } })
  expect((await search({ range: '192.168.0.1' })).found).toEqual([])
})

test('a range is read like the server reads it', async () => {
  const size = (text: string) => {
    const [first, last] = rangeOf(text)
    return last - first + 1
  }
  expect(['10.0.0.0/24', '10.0.0.10-50', '10.0.0.250 - 10.0.1.5', '10.0.0.7', '10.0.0.4/32'].map(size)).toEqual([
    254, 41, 12, 1, 1,
  ])
  for (const range of ['fabrika', '10.0.0.300', '10.0.0.9-3', '10.0.0.0/33'])
    expect(await it.refused('POST', '/discovery', { range }), range).toBe('422 invalid_range')
  expect(await it.refused('POST', '/discovery', { range: '10.0.0.0/8' })).toBe('422 range_too_large')
})

test('in English the found devices have English names', async () => {
  it.speaks.lang = 'en'
  const { found } = await search({ range: '127.77.0.51' })
  expect(found[0]!.ways[0]!.identity.name).toBe('Blow moulding PLC')
  it.speaks.lang = 'tr'
})
