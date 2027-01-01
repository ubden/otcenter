import { describe, expect, it } from 'vitest'
import { ApiError } from '../../api/client'
import type { Capability, Claim, Device, DeviceStatus, DriverInfo, OptionSpec } from '../../api/types'
import {
  applies,
  inDevice,
  lenderOf,
  otherWays,
  portOutOf,
  programLeft,
  programWay,
  readsProgram,
  settingsFor,
  settingsOf,
  unconfirmedKey,
  unknownCertificate,
  withOption,
  withPort,
} from './connection'

const text = { tr: '', en: '' }
const spec = (key: string, more: Partial<OptionSpec> = {}): OptionSpec => ({
  key,
  label: text,
  help: text,
  default: '',
  ask: 'text',
  only_with: null,
  permits: null,
  in_run: null,
  ...more,
})
const pin = spec('tls_sha256', { only_with: ['tls', 'on'] })
const broker = [spec('device'), spec('tls', { default: 'off', ask: 'switch' }), pin]

describe('what a protocol takes in the device', () => {
  const said = (en: string) => ({ tr: en, en })
  const web = { name: 'SIMATIC Web API', port: 443, note: said('Set up the web server.') }
  const modbus = { name: 'Modbus TCP', port: 502, note: text }
  const umas = { name: 'UMAS', port: 502, note: said('Function 0x5A.') }

  it('is told for the driver that speaks it', () => {
    const family = { protocols: [{ name: 'S7', port: 102, note: said('No.') }, web] }
    expect(inDevice(family, { name: 'Siemens Web API', default_port: 443 }, null)?.note).toBe(web.note)
    expect(inDevice(family, { name: 'Ping', default_port: 0 }, null)).toBeUndefined()
  })
  it('goes by the port of the device where that is another one', () => {
    const logo = { protocols: [{ ...modbus, port: 510, note: said('In the wizard.') }] }
    expect(inDevice(logo, { name: 'Modbus TCP', default_port: 502 }, 510)?.note.en).toBe('In the wizard.')
    expect(inDevice(logo, { name: 'Modbus TCP', default_port: 502 }, null)).toBeUndefined()
  })
  it('is not taken from another protocol on the same port', () => {
    const family = { protocols: [umas, modbus] }
    expect(inDevice(family, { name: 'Modbus TCP', default_port: 502 }, null)).toBeUndefined()
    expect(inDevice(family, { name: 'UMAS (M340)', default_port: 502 }, null)?.name).toBe('UMAS')
    expect(inDevice(family, { name: 'Something else', default_port: 502 }, null)).toBeUndefined()
  })
})

describe('options that depend on another one', () => {
  it('appear with it, also when its value is only the default', () => {
    expect(applies(pin, broker, {})).toBe(false)
    expect(applies(pin, broker, { tls: 'on' })).toBe(true)
    const node = spec('node', { only_with: ['transport', 'udp'] })
    const fins = [spec('transport', { default: 'udp' }), node]
    expect(applies(node, fins, {})).toBe(true)
    expect(applies(node, fins, { transport: 'tcp' })).toBe(false)
  })

  it('are forgotten with it, and nothing else is', () => {
    const before = { device: 'dolum-1', tls: 'on', tls_sha256: 'ab', io: 'I0.0:4' }
    expect(withOption(broker, before, 'tls', 'off')).toEqual({ device: 'dolum-1', tls: 'off', io: 'I0.0:4' })
    expect(withOption(broker, before, 'device', 'dolum-2')).toEqual({ ...before, device: 'dolum-2' })
  })
})

describe('a port that a driver asks for among its options', () => {
  it('shows the stored port, which the server uses first', () => {
    expect(withPort({ port: 5007, options: {} })).toEqual({ port: '5007' })
    expect(withPort({ port: 5007, options: { port: '4096', unit: '1' } })).toEqual({ port: '5007', unit: '1' })
    expect(withPort({ port: null, options: { port: '4096' } })).toEqual({ port: '4096' })
    expect(withPort({ port: null, options: {} })).toEqual({})
  })

  it('takes the place of the old one when another is typed', () => {
    const typed = { ...withPort({ port: 5007, options: { unit: '1' } }), port: '5008' }
    expect(portOutOf(typed)).toEqual({ port: 5008, options: { unit: '1' } })
    expect(portOutOf({ port: '' })).toEqual({ port: null, options: {} })
  })
})

describe('the ways that the library knows', () => {
  const family = {
    driver: 'ping',
    driver_options: {},
    other_drivers: [{ driver: 'map', driver_options: { port: '8000', unit: '2' }, when: text }],
  }

  it('have the port outside of the options', () => {
    expect(settingsOf(family)).toEqual({ driver: 'ping', options: {}, port: null })
    const [way] = otherWays(family, 'ping')
    expect(way?.settings).toEqual({ driver: 'map', options: { unit: '2' }, port: 8000 })
  })

  it('are offered except for the chosen one, and never without a driver', () => {
    const names = (chosen: string | null) => otherWays(family, chosen).map((w) => w.settings.driver)
    expect([names('ping'), names('map'), names('modbus')]).toEqual([['map'], [], ['ping', 'map']])
    expect(otherWays({ driver: null, driver_options: {}, other_drivers: [] }, 'modbus')).toEqual([])
  })
})

describe('a second way for the program', () => {
  it('is worth it only for a driver that reads the program by itself', () => {
    const driver = (access: Capability['access']) =>
      ({ capabilities: [{ function: 'program_read', access }] }) as DriverInfo
    expect(readsProgram(driver('automatic'))).toBe(true)
    expect(readsProgram(driver('none'))).toBe(false)
    expect(readsProgram({ capabilities: [] as Capability[] } as DriverInfo)).toBe(false)
    expect(readsProgram(undefined)).toBe(false)
  })

  it('starts as the library writes it and ends with the first way', () => {
    const way = programWay({ driver: 'ftp', options: { tls: 'on' }, port: 2121 })
    expect(way).toEqual({ driver: 'ftp', options: { tls: 'on' }, port: 2121, username: '', has_password: false })
    expect(programLeft(way, 'map')).toBe(way)
    expect(programLeft(way, 'ftp')).toBeNull()
    expect(programLeft(way, null)).toBeNull()
  })
})

describe('a certificate that nobody confirmed', () => {
  const sha = 'a1'.repeat(32)
  const refused = (detail: string) => new ApiError(502, 'device_precondition', detail)

  it('is found in the answer of the server', () => {
    const text = `the certificate of the device is not known here or was renewed. Its SHA-256 is ${sha}. Compare it`
    expect(unknownCertificate(refused(text))).toBe(sha)
  })

  it('is not guessed from other errors', () => {
    expect(unknownCertificate(refused('the user has no rights'))).toBeUndefined()
    expect(unknownCertificate(refused('option tls_sha256: a SHA-256 fingerprint has 64 digits'))).toBeUndefined()
    expect(unknownCertificate(new Error(`SHA-256 is ${sha}`))).toBeUndefined()
  })
})

describe('a board found at the broker', () => {
  const claim = (more: Partial<Claim>): Claim => ({
    kind: 'node',
    id: 'x',
    name: '',
    maker: '',
    model: '',
    version: '',
    address: '',
    driver: null,
    options: {},
    ...more,
  })

  it('keeps the way to the broker and takes its own name', () => {
    const c = claim({ driver: 'otc-node', options: { device: 'dolum-2' } })
    expect(settingsFor(c, { tls: 'on', tls_sha256: 'ab', device: 'dolum-1', full_topic: '%topic%' })).toEqual({
      driver: 'otc-node',
      options: { tls: 'on', tls_sha256: 'ab', device: 'dolum-2' },
    })
  })

  it('is read at its own address if it is a Shelly, without the account of the broker', () => {
    const c = claim({ kind: 'shelly_gen1', address: '10.0.4.9' })
    expect(settingsFor(c, { tls: 'on' })).toEqual({
      driver: 'shelly',
      host: '10.0.4.9',
      port: null,
      options: {},
      username: '',
    })
    expect(settingsFor(claim({ kind: 'shelly_gen2' }), {})).toBeNull()
    expect(settingsFor(claim({ kind: 'home_assistant', address: '10.0.4.9' }), {})).toBeNull()
  })
})

describe('the key of a computer', () => {
  const known = `SHA256:${'A'.repeat(42)}+`
  const seen = `SHA256:${'B'.repeat(42)}+`
  const status = (code: string, en: string) =>
    ({ diagnostics: [{ severity: 'warning', code, text: { tr: '', en } }] }) as unknown as DeviceStatus

  it('is taken from what the driver saw', () => {
    expect(unconfirmedKey(status('ssh.host_key_unknown', `Seen: ${seen}. If …`))).toEqual({ seen, changed: false })
    expect(unconfirmedKey(status('ssh.host_key_changed', `Expected: ${known}, seen: ${seen}.`))).toEqual({
      seen,
      changed: true,
    })
    expect(unconfirmedKey(status('ssh.other', seen))).toBeNull()
    expect(unconfirmedKey(null)).toBeNull()
  })
})

describe('the stored password of another board', () => {
  const drivers = [
    { id: 'otc-node', transport: 'mqtt' },
    { id: 'tasmota-mqtt', transport: 'mqtt' },
    { id: 'raspberry', transport: 'tcp' },
  ] as DriverInfo[]
  const way = { driver: 'otc-node', host: '10.0.0.5', port: null, username: 'otcenter', options: {} }
  const board = { id: 'a', has_password: true, ...way } as Device
  const lender = (f: Partial<typeof way>, d: Partial<Device> = {}) =>
    lenderOf({ ...way, ...f }, [{ ...board, ...d }], drivers)?.id

  it('serves the next one at the same broker, whatever program runs on it', () => {
    expect(lender({})).toBe('a')
    expect(lender({ driver: 'tasmota-mqtt', host: ' 10.0.0.5 ' })).toBe('a')
  })

  it('does not go over an open connection when it was entered for an encrypted one', () => {
    expect(lender({}, { options: { tls: 'on' } })).toBeUndefined()
    expect(lender({ options: { tls: 'on' } }, { options: { tls: 'on' } })).toBe('a')
    expect(lender({ options: { tls: 'on' } })).toBe('a')
  })

  it('is not used for another broker, another account or a device of another kind', () => {
    expect(lender({ host: '10.0.0.6' })).toBeUndefined()
    expect(lender({ port: 8883 as unknown as null })).toBeUndefined()
    expect(lender({ username: 'baska' })).toBeUndefined()
    expect(lender({ driver: 'raspberry' })).toBeUndefined()
    expect(lender({}, { has_password: false })).toBeUndefined()
    expect(lender({ host: '' }, { host: '' })).toBeUndefined()
  })
})
