import { expect, test } from 'vitest'
import type { Entry } from '../../../api/queries'
import type { FoundWay } from '../../../api/types'
import { type Found, hintsOf, hitFor, hits, nameOf, settingsOfHit, sorted } from './found'

const entry = (vendor: string, family: string, model: string, order_code: string, driver: string): Entry =>
  ({
    vendor: { id: vendor.toLowerCase(), name: vendor, former_names: [] },
    family: { id: family, driver, driver_options: {}, other_drivers: [] },
    model: { id: model, name: model, order_code },
  }) as unknown as Entry

const s315 = entry('Siemens', 's7-300', 'CPU 315-2 PN/DP', '6ES7 315-2EH14-0AB0', 's7')
const s317 = entry('Siemens', 's7-300', 'CPU 317-2 PN/DP', '6ES7 317-2EK14-0AB0', 's7')
const s1200 = entry('Siemens', 's7-1200', 'CPU 1214C', '6ES7 214-1AG40-0XB0', 's7')
const dop = entry('Delta', 'dop-100', 'DOP-107BV', 'DOP-107BV', 'ping')
const all = [s315, s317, s1200, dop]

const way = (driver: string, identity: object = {}, more: Partial<FoundWay> = {}): FoundWay => ({
  driver,
  port: null,
  options: {},
  identity: { vendor: null, model: null, order_code: null, name: null, ...identity } as FoundWay['identity'],
  asks_password: false,
  ...more,
})
const at = (last: number, ways: FoundWay[], more: Partial<Found> = {}): Found => ({
  address: `192.168.0.${last}`,
  mac: null,
  maker: null,
  vendor: null,
  ways,
  ports: [],
  is_this_computer: false,
  known: [],
  ...more,
})
const cpu = (last: number, e: Entry, more?: Partial<FoundWay>) =>
  at(last, [way('s7', { vendor: 'Siemens', order_code: e.model.order_code, name: `Hat ${last}` }, more)])

test('the model that is looked for comes first, then its family and its vendor', () => {
  const found = [
    at(9, [way('s7')]),
    at(20, [], { vendor: 'siemens', maker: 'Siemens' }),
    cpu(100, s315),
    cpu(3, s1200),
    cpu(4, s317),
    cpu(11, s315),
    at(5, [way('ping')], { vendor: 'delta', maker: 'Delta Electronics' }),
  ]
  const list = hits(found, { entry: s315, driver: 's7' }, all)
  expect(list.map((h) => [h.found.address.slice(10), h.fit])).toEqual([
    ['11', 'model'],
    ['100', 'model'],
    ['4', 'family'],
    ['3', 'vendor'],
    ['20', 'maker'],
    ['9', 'answers'],
    ['5', 'other'],
  ])
  const { first, others } = sorted(list, { entry: s315 })
  expect([first.length, others.length]).toEqual([6, 1])
})

test('a panel that only answers a ping is told by its network card', () => {
  const found = [
    at(2, [way('ping')]),
    at(3, [way('ping')], { vendor: 'delta', maker: 'Delta Electronics' }),
    at(4, [way('ping')], { is_this_computer: true }),
  ]
  const wanted = { entry: dop, driver: 'ping' }
  const { first, others } = sorted(hits(found, wanted, all), wanted)
  expect(first.map((h) => [h.found.address, h.fit])).toEqual([['192.168.0.3', 'maker']])
  expect(others).toHaveLength(1)
  // Without a hint nobody hides anything.
  const plain = sorted(hits(found.slice(0, 1), wanted, all), wanted)
  expect([plain.first.length, plain.others.length]).toEqual([1, 0])
})

test('where nobody speaks the chosen protocol, the others do not pass for a result', () => {
  const found = [at(2, [way('modbus')]), at(3, [way('ping')])]
  const wanted = { entry: s315, driver: 's7' }
  const list = hits(found, wanted, all)
  expect(sorted(list, wanted)).toEqual({ first: [], others: list })
  // Whoever asks for all devices sees them.
  expect(sorted(list, wanted, true)).toEqual({ first: list, others: [] })
})

test('this computer is shown when the device runs on it', () => {
  const found = [at(2, [way('node-red'), way('ping')], { is_this_computer: true })]
  expect(hits(found, { driver: 'node-red' }, all)).toHaveLength(1)
  expect(hits(found, { driver: 'ping' }, all)).toHaveLength(0)
  expect(hits(found, {}, all)).toHaveLength(0)
})

test('behind a broker only the broker is of use, not the board of the same maker', () => {
  const found = [
    at(4, [way('esphome', { vendor: 'Siemens' })], { vendor: 'siemens' }),
    at(9, [way('tasmota-mqtt')], { vendor: 'delta', ports: [1883] }),
  ]
  const list = hits(found, { entry: s315, driver: 'tasmota-mqtt', isBehindBroker: true }, all)
  expect(list.map((h) => [h.found.address.slice(10), h.fit])).toEqual([
    ['9', 'answers'],
    ['4', 'other'],
  ])
})

test('a model that was chosen by hand takes only a way in that it has', () => {
  const [hit] = hits([at(3, [way('modbus'), way('s7', {}, { options: { slot: '1' } })])], {}, all)
  expect(hit!.way!.driver).toBe('modbus')
  expect(hitFor(hit!, s315).way!.driver).toBe('s7')
  const now = { driver: 'ping', options: {}, port: null }
  expect(settingsOfHit(hitFor(hit!, dop), now)).toEqual({ host: '192.168.0.3', ...now })
})

test('a search for anything begins with what names itself', () => {
  const found = [
    at(1, []),
    at(2, [way('modbus')], { vendor: 'delta' }),
    at(3, [way('fins', { model: 'CP1L' })]),
    cpu(4, s317),
  ]
  const list = hits(found, {}, all)
  expect(list.map((h) => h.found.address.slice(10))).toEqual(['4', '3', '2', '1'])
  expect(list[0]!.entry).toBe(s317)
  expect(nameOf(list[0]!)).toBe('Hat 4')
})

test('what is in the plant already stands last', () => {
  const known = { known: ['x'] }
  const list = hits([{ ...cpu(1, s315), ...known }, at(9, []), cpu(5, s1200), { ...cpu(6, s315), ...known }], {}, all)
  expect(list.map((h) => h.found.address.slice(10))).toEqual(['5', '9', '1', '6'])
  // The model that is looked for still goes before every other one.
  const wanted = hits([cpu(5, s1200), { ...cpu(6, s315), ...known }, cpu(8, s315)], { entry: s315, driver: 's7' }, all)
  expect(wanted.map((h) => h.found.address.slice(10))).toEqual(['8', '6', '5'])
})

test('a device without a name is looked for on the right shelf', () => {
  const [panel] = hits([at(3, [way('ping')], { vendor: 'delta', ports: [21, 5900] })], {}, all)
  expect(hintsOf(panel!)).toEqual({ vendor: 'delta', kind: 'hmi' })
  const [other] = hits([at(3, [way('ping')], { ports: [5900] })], {}, all)
  expect(hintsOf(other!)).toEqual({ vendor: '', kind: '' })
})

test('the way that was found goes into the form', () => {
  const now = { driver: 's7', options: { rack: '0', slot: '2' }, port: 1102 }
  const [hit] = hits([cpu(4, s1200, { options: { slot: '1' } })], { entry: s1200, driver: 's7' }, all)
  expect(settingsOfHit(hit!, now)).toEqual({
    host: '192.168.0.4',
    driver: 's7',
    options: { rack: '0', slot: '1' },
    port: 1102,
  })
  // Another protocol has other options and its own port.
  const [other] = hits([at(5, [way('modbus', {}, { port: 1502 })])], {}, all)
  expect(settingsOfHit(other!, now)).toEqual({ host: '192.168.0.5', driver: 'modbus', options: {}, port: 1502 })
  // A ping is no reason to give up the protocol that was planned.
  const [bare] = hits([at(6, [way('ping')])], { entry: s315, driver: 's7' }, all)
  expect(settingsOfHit(bare!, now)).toEqual({ host: '192.168.0.6', ...now })
})

test('with several ways in, the one of the library is taken', () => {
  const d = at(7, [
    way('modbus'),
    way('s7', { order_code: s315.model.order_code }),
    way('siemens-web', { vendor: 'Siemens' }),
  ])
  expect(hits([d], {}, all)[0]!.way!.driver).toBe('s7')
  expect(hits([d], { entry: s315, driver: 'siemens-web' }, all)[0]!.way!.driver).toBe('siemens-web')
})
