import { expect, it } from 'vitest'
import type { Capability, DriverInfo, OptionSpec } from '../../../api/types'
import { wayOf } from './way'

const driver = (reads: Partial<Capability>, options: Partial<OptionSpec>[] = []) =>
  ({
    options,
    capabilities: [{ function: 'program_read', access: 'automatic', requires_stop: null, ...reads }],
  }) as unknown as DriverInfo

it('knows who has to act before a program can be read', () => {
  expect(wayOf(undefined, {})).toBe('never')
  expect(wayOf(driver({ access: 'bridge' }), {})).toBe('never')
  expect(wayOf(driver({}), {})).toBe('alone')
  expect(wayOf(driver({ requires_stop: true }), {})).toBe('stopped')
})

it('waits until somebody allows a backup that holds secrets', () => {
  const zigbee = driver({}, [{ key: 'backup', default: 'off', permits: 'program_read' }])
  expect(wayOf(zigbee, {})).toBe('held')
  expect(wayOf(zigbee, { backup: 'off' })).toBe('held')
  expect(wayOf(zigbee, { backup: 'on' })).toBe('alone')
  // Any other switch says nothing about the program.
  expect(wayOf(driver({}, [{ key: 'tls', default: 'off', permits: null }]), {})).toBe('alone')
})
