import { describe, expect, it } from 'vitest'
import type { DeviceStatus, IoPoint } from '../../../api/types'
import { en } from '../../../i18n/en'
import { flagsOf, measured } from './readings'

const point = (address: string, value: number | null, more: Partial<IoPoint> = {}): IoPoint => ({
  address,
  direction: 'input',
  analog: false,
  value,
  unit: '',
  forced: null,
  function: '',
  label: '',
  holder: '',
  ...more,
})
const words = (points: IoPoint[]) => flagsOf(points).map((f) => (f.word ? en[f.word] : undefined))

describe('flags', () => {
  it('says what a signal means', () => {
    // Zigbee2MQTT reports a closed door as true.
    expect(words([point('contact', 1), point('contact', 0)])).toEqual(['Closed', 'Open'])
    expect(words([point('water_leak', 1), point('water_leak', 0)])).toEqual(['Water', 'Dry'])
    expect(words([point('state', 1), point('state', null)])).toEqual(['On', undefined])
  })
  it('tells switches of one device apart', () => {
    const [a, b] = flagsOf([point('state_l1', 1), point('state_l2', 0)])
    expect([a?.name, a?.part, b?.part]).toEqual(['v_state', 'l1', 'l2'])
  })
  it('keeps the word of the device for signals it does not know', () => {
    const [f] = flagsOf([point('stateful', 1, { label: 'Stateful' })])
    expect([f?.name, f?.label, f?.word]).toEqual([undefined, 'Stateful', 'pin_on'])
  })
  it('calls only for what somebody should look at', () => {
    const alarms = flagsOf([point('water_leak', 1), point('water_leak', 0), point('smoke', null), point('contact', 0)])
    expect(alarms.map((f) => f.alarm)).toEqual([true, false, false, false])
  })
})

describe('measured', () => {
  const status = (...metrics: [string, number][]) =>
    ({
      checked_at: 1_000_000,
      metrics: metrics.map(([id, value]) => ({ id, value, unit: '', label: { tr: id, en: id } })),
    }) as unknown as DeviceStatus
  const ids = (list: { id: string }[]) => list.map((m) => m.id)

  it('keeps the battery apart from the room', () => {
    const m = measured(status(['battery', 90], ['voltage', 2.9], ['temperature', 21], ['last_heard', 60]))
    expect([ids(m.values), ids(m.own), m.heard]).toEqual([['temperature'], ['battery', 'voltage'], 940_000])
  })
  it('counts the voltage of a plug as a measurement', () => {
    expect(ids(measured(status(['voltage', 231], ['power', 40])).values)).toEqual(['voltage', 'power'])
  })
  it('knows nothing without an answer', () => {
    expect(measured(undefined)).toEqual({ values: [], own: [], heard: undefined })
  })
})
