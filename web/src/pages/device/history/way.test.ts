import { expect, it } from 'vitest'
import type { Capability, DriverInfo, OptionSpec } from '../../../api/types'
import { holdsInStop, wayOf } from './way'

const driver = (reads: Partial<Capability>, options: Partial<OptionSpec>[] = []) =>
  ({
    options,
    capabilities: [{ function: 'program_read', access: 'automatic', requires_stop: null, ...reads }],
  }) as unknown as DriverInfo

it('knows who has to act before a program can be read', () => {
  expect(wayOf(undefined, {})).toBe('never')
  expect(wayOf(driver({ access: 'bridge' }), {})).toBe('never')
  expect(wayOf(driver({ access: 'bridge' }), { bridge: 'b', read: 'STEP 7' })).toBe('alone')
  expect(wayOf(driver({}), {})).toBe('alone')
  expect(wayOf(driver({ requires_stop: true }), {})).toBe('stopped')
})

it('leaves a running controller alone until somebody allows its backup', () => {
  const s71500 = driver({ function: 'image', requires_stop: true }, [
    { key: 'backup_in_run', default: 'off', permits: null, in_run: 'image' },
  ])
  expect(wayOf(s71500, {})).toBe('stopped')
  expect(wayOf(s71500, { backup_in_run: 'on' })).toBe('alone')
  // Whoever starts it by hand in STOP still has to know what it does.
  expect(holdsInStop(s71500, { backup_in_run: 'on' })).toBe(true)
  expect(holdsInStop(driver({}), {})).toBe(false)
})

it('waits until somebody allows a backup that holds secrets', () => {
  const zigbee = driver({}, [{ key: 'backup', default: 'off', permits: 'program_read' }])
  expect(wayOf(zigbee, {})).toBe('held')
  expect(wayOf(zigbee, { backup: 'off' })).toBe('held')
  expect(wayOf(zigbee, { backup: 'on' })).toBe('alone')
  // Any other switch says nothing about the program.
  expect(wayOf(driver({}, [{ key: 'tls', default: 'off', permits: null }]), {})).toBe('alone')
})
