import { describe, expect, it } from 'vitest'
import type { Entry } from '../../api/queries'
import type { Claim } from '../../api/types'
import { draftsOf, isOpen, modelOf, withModel } from './many'

const entry = (vendor: string, name: string, order_code: string, drivers: string[]) =>
  ({
    vendor: { name: vendor },
    family: { driver: drivers[0], other_drivers: drivers.slice(1).map((driver) => ({ driver })) },
    model: { id: `${vendor}.${name}`, name, order_code },
  }) as unknown as Entry
const claim = (more: Partial<Claim>): Claim => ({
  kind: 'tasmota',
  id: 'A1',
  name: '',
  maker: '',
  model: '',
  version: '',
  address: '',
  driver: 'tasmota-mqtt',
  options: { device: 'pompa' },
  ...more,
})
const plug = entry('SONOFF', 'S26', 'S26R2TPF-DE', ['tasmota', 'tasmota-mqtt'])
const pro = entry('Shelly', 'Pro 4PM', 'SPSW-204PE16EU', ['shelly'])
const library = [plug, pro, entry('Siemens', 'S26', 'S26', ['s7'])]

describe('model of a found device', () => {
  it('follows the order code or the name, whatever the spelling', () => {
    expect(modelOf(claim({ model: 'Sonoff S26' }), 'tasmota-mqtt', library)).toBe(plug)
    expect(modelOf(claim({ model: 's26r2tpf de' }), 'tasmota-mqtt', library)).toBe(plug)
    expect(modelOf(claim({ model: 'shellypro4pm' }), 'shelly', library)).toBe(pro)
  })
  it('knows an installation of Zigbee2MQTT whatever its radio is', () => {
    const bridge = entry('Zigbee2MQTT', 'Zigbee2MQTT', '', ['zigbee2mqtt'])
    expect(modelOf(claim({ model: 'zStack3x0' }), 'zigbee2mqtt', [...library, bridge])).toBe(bridge)
  })
  it('stays open when it is not certain', () => {
    expect(modelOf(claim({ model: 'S2' }), 'tasmota-mqtt', library)).toBeUndefined()
    expect(modelOf(claim({ model: 'Generic' }), 'tasmota-mqtt', library)).toBeUndefined()
    // Two makers use the same name.
    const twins = [plug, entry('NOUS', 'S26', 'X', ['tasmota-mqtt'])]
    expect(modelOf(claim({ model: 'S26' }), 'tasmota-mqtt', twins)).toBeUndefined()
    expect(modelOf(claim({ model: 'S26', maker: 'sonoff' }), 'tasmota-mqtt', twins)).toBe(plug)
  })
})

describe('list of found devices', () => {
  const boards = [
    { claim: claim({ id: 'known', model: 'S26' }), device_id: 'd1' },
    { claim: claim({ id: 'foreign', driver: null }), device_id: null },
    { claim: claim({ id: 'plug', name: 'Pompa', model: 'S26' }), device_id: null },
    { claim: claim({ id: 'x1', model: 'Kart' }), device_id: null },
    { claim: claim({ id: 'x2', model: 'Kart' }), device_id: null },
  ]
  const drafts = draftsOf(boards, { tls: 'on' }, library)
  it('begins with what can be added and chooses only what it recognised', () => {
    expect(drafts.map((d) => d.claim.id)).toEqual(['plug', 'x1', 'x2', 'known', 'foreign'])
    expect(drafts.map((d) => d.on)).toEqual([true, false, false, false, false])
    expect(drafts.map(isOpen)).toEqual([true, true, true, false, false])
    expect(drafts.map((d) => d.name).slice(0, 2)).toEqual(['Pompa', 'x1'])
    expect(drafts[0]?.settings?.options).toEqual({ tls: 'on', device: 'pompa' })
  })
  it('gives a chosen model to all devices of the same kind', () => {
    const next = withModel(drafts, 'tasmota x1', 'm')
    expect(next.map((d) => d.modelId)).toEqual(['SONOFF.S26', 'm', 'm', 'SONOFF.S26', ''])
    // Later corrections are for one device only.
    expect(withModel(next, 'tasmota x2', 'n').map((d) => d.modelId)).toEqual(['SONOFF.S26', 'm', 'n', 'SONOFF.S26', ''])
  })
})
