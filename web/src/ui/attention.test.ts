import { expect, test } from 'vitest'
import type { Condition, Device, DeviceStatus, RunMode } from '../api/types'
import { alarming, headline, lostWays, type Shown, shown, troubles, URGENCY, worst } from './attention'

const device = (id: string, more: Partial<Device> = {}) =>
  ({
    id,
    driver: 'zigbee',
    host: '10.0.0.9',
    port: null,
    options: {},
    username: '',
    has_password: false,
    ...more,
  }) as Device
const told = (faults: string[] = [], warnings: string[] = [], mode: RunMode = 'unknown'): DeviceStatus['told'] => {
  const standing = (code: string) => ({ code, since: 1, text: { tr: code, en: code } })
  return { faults: faults.map(standing), warnings: warnings.map(standing), mode }
}
const status = (condition: Condition, more: Partial<DeviceStatus> = {}, ...codes: string[]) =>
  ({
    condition,
    told: told(),
    diagnostics: codes.map((code) => ({ code, severity: 'info', text: { tr: `${code} tr`, en: `${code} en` } })),
    ...more,
  }) as DeviceStatus

test('trouble that was told and whose end nobody knows is not forgotten', () => {
  const d = device('leak')
  expect(shown(d, status('unknown'))).toBe('unknown')
  expect(shown(d, undefined)).toBe('unknown')
  expect(shown(d, status('unknown', { told: told([], ['zigbee.leak']) }))).toBe('told')
  expect(shown(d, status('unknown', { told: told(['E1']) }))).toBe('told')
  expect(shown(d, status('unknown', { told: told([], [], 'stop') }))).toBe('told')
  expect(shown(d, status('unknown', { told: told([], [], 'run') }))).toBe('unknown')
  // Whoever is heard says it himself.
  expect(shown(d, status('ok', { told: told([], [], 'stop') }))).toBe('ok')
  expect(shown(d, status('offline', { told: told(['E1']) }))).toBe('offline')
  expect(shown(device('off', { driver: null }), status('unknown', { told: told(['E1']) }))).toBe('none')
})

test('what needs somebody stands before everything else', () => {
  expect(URGENCY.filter(alarming)).toEqual(['fault', 'offline', 'warning', 'told'])
  expect(URGENCY.slice(0, 4).every(alarming)).toBe(true)
  expect(worst(['ok', 'unknown', 'told'])).toBe('told')
  const all: Record<Shown, 0> = {
    ok: 0,
    reachable: 0,
    warning: 0,
    fault: 0,
    offline: 0,
    unknown: 0,
    none: 0,
    told: 0,
  }
  expect([...URGENCY].sort()).toEqual(Object.keys(all).sort())
})

test('the number of troubles does not go down when the broker of a leaking place fails', () => {
  const devices = [device('leak'), device('door'), device('plc', { driver: 's7', host: '10.0.0.5' })]
  const states = (leak: DeviceStatus, door: DeviceStatus) =>
    new Map([
      ['leak', leak],
      ['door', door],
      ['plc', status('ok')],
    ])
  const wet = states(status('warning', { told: told([], ['zigbee.leak']) }), status('ok'))
  expect(troubles(devices, wet)).toEqual(['warning'])
  const dark = states(
    status('unknown', { told: told([], ['zigbee.leak']) }, 'mqtt.broker'),
    status('unknown', {}, 'mqtt.broker'),
  )
  // The door counts nowhere: the broker does.
  expect(troubles(devices, dark, ['10.0.0.9:1883'])).toEqual(['offline', 'told'])
  expect(troubles(devices, states(status('unknown'), status('unknown')), ['10.0.0.9:1883'])).toEqual(['offline'])
})

test('the first page never sounds calm while something needs somebody', () => {
  expect(headline(['ok', 'none', 'reachable'], 0)).toBeUndefined()
  expect(headline(['unknown', 'unknown'], 0)).toEqual({ c: 'unknown', n: 2 })
  // With a lost broker the two are unknown only because of it.
  expect(headline(['unknown', 'unknown', 'told'], 1)).toEqual({ c: 'way', n: 1 })
  expect(headline(['ok', 'told', 'unknown'], 0)).toEqual({ c: 'told', n: 1 })
  expect(headline(['warning', 'fault', 'told', 'fault'], 1)).toEqual({ c: 'fault', n: 2 })
})

test('a lost way knows the devices behind it', () => {
  const devices = [
    device('a'),
    device('b', { host: ' 10.0.0.9', port: 1883 }),
    device('other port', { port: 1884 }),
    device('other place', { host: '10.0.0.8' }),
    device('heard'),
    device('not asked', { driver: null }),
  ]
  const states = new Map(devices.map((d) => [d.id, status('unknown', {}, 'mqtt.broker')]))
  states.set('a', status('unknown', { told: told(['E1']) }, 'mqtt.broker'))
  states.set('heard', status('ok'))
  expect(lostWays(['10.0.0.9:1883', '10.0.0.7:1883'], devices, states)).toEqual([
    { way: '10.0.0.9:1883', devices: 2, text: { tr: 'mqtt.broker tr', en: 'mqtt.broker en' } },
    { way: '10.0.0.7:1883' },
  ])
})

test('only those with the same account, installation or encryption stand behind a part of a way', () => {
  const devices = [
    device('login', { username: 'otc', has_password: true }),
    device('guest'),
    device('big', { username: 'otc', has_password: true }),
    device('hall', { options: { base_topic: 'hall/z2m' } }),
    device('usual'),
    device('tls', { host: 'Broker', options: { tls: 'on' } }),
  ]
  const states = new Map([
    ['login', status('unknown', {}, 'mqtt.login')],
    ['guest', status('unknown', {}, 'mqtt.login')],
    ['big', status('unknown', {}, 'mqtt.broker')],
    ['hall', status('unknown', {}, 'zigbee.bridge_offline')],
    ['usual', status('unknown', {}, 'zigbee.bridge_offline')],
    ['tls', status('unknown', {}, 'mqtt.tls')],
  ])
  const count = (...ways: string[]) => lostWays(ways, devices, states).map((w) => w.devices)
  expect(
    count(
      'MQTT otc (10.0.0.9:1883)',
      'MQTT (10.0.0.9:1883)',
      'hall/z2m (10.0.0.9:1883)',
      'zigbee2mqtt (10.0.0.9:1883)',
      'TLS (broker:8883)',
    ),
  ).toEqual([2, 1, 1, 1, 1])
  // Which of both certificates the device expects is not known here.
  expect(count('TLS 0a1b2c3d (broker:8883)', 'TLS (broker:8883)')).toEqual([undefined, undefined])
  expect(count('TLS (10.0.0.9:1883)')).toEqual([undefined])
})

test('the names of encrypted ways are understood, and not mixed up with the plain ones', () => {
  const sealed = { port: 8883, options: { tls: 'on' } }
  const account = { username: 'otc', has_password: true }
  const devices = [
    device('sealed', sealed),
    device('usual port', { options: { tls: 'on' } }),
    device('open', { port: 8883 }),
    device('login', { ...sealed, ...account }),
    device('hall', { port: 8883, options: { tls: 'on', base_topic: 'hall/z2m' } }),
  ]
  const states = new Map([
    ['sealed', status('unknown', {}, 'mqtt.broker')],
    ['usual port', status('unknown', {}, 'mqtt.broker')],
    ['open', status('unknown', {}, 'mqtt.broker')],
    ['login', status('unknown', {}, 'mqtt.login')],
    ['hall', status('unknown', {}, 'zigbee.bridge_offline')],
  ])
  const count = (...ways: string[]) => lostWays(ways, devices, states).map((w) => w.devices)
  expect(
    count(
      '10.0.0.9:8883 (TLS)',
      '10.0.0.9:8883',
      'MQTT otc (10.0.0.9:8883, TLS)',
      'MQTT otc (10.0.0.9:8883)',
      'hall/z2m (10.0.0.9:8883, TLS)',
    ),
  ).toEqual([2, 1, 1, undefined, 1])
})
