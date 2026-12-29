import { expect, test } from 'vitest'
import type { Entry } from '../../api/queries'
import type { DeviceStatus, VendorFile } from '../../api/types'
import { asked, NO_FILTER, nearest, recognise, sift } from './search'

const files = import.meta.glob<VendorFile>('../../../../library/*.json', { eager: true, import: 'default' })
// The server fills in what a file leaves out.
const entries: Entry[] = Object.values(files).flatMap((f) => {
  const vendor = { ...f.vendor, former_names: f.vendor.former_names ?? [] }
  return f.families.flatMap((family) => family.models.map((model) => ({ vendor, family, model })))
})
const names = (q: string) => entries.filter(asked(q)).map((e) => e.model.name)

test('an order code is found however it is written', () => {
  for (const q of ['6ES7315-2EH14-0AB0', '6es7 315 2eh14', '6ES73152EH140AB0', 'siemens 3152eh14'])
    expect(names(q), q).toEqual(['CPU 315-2 PN/DP'])
})

test('a size in inches finds the panels of that size', () => {
  const sizes = (q: string) => new Set(entries.filter(asked(q)).map((e) => Math.floor(e.model.screen?.inches ?? 0)))
  expect(sizes('7"')).toEqual(new Set([7]))
  expect(sizes('siemens 7 inç')).toEqual(new Set([7]))
})

test('the counts beside a filter say what it would show', () => {
  const all = sift(entries, NO_FILTER)
  expect(all.total).toBe(entries.length)
  const siemens = sift(entries, { ...NO_FILTER, vendor: 'siemens' })
  expect(siemens.total).toBe(all.vendors.get('siemens'))
  expect(siemens.vendors).toEqual(all.vendors)
})

test('an unknown order code leads to its nearest relatives', () => {
  expect(nearest(entries, '6ES7315-2EH13-0AB0').map((e) => e.model.name)).toEqual(['CPU 315-2 PN/DP'])
  expect(nearest(entries, 'panel')).toEqual([])
})

test('a device that names itself is recognised, a vague name is not', () => {
  const says = (id: Partial<DeviceStatus['identity']>) => recognise(entries, id as DeviceStatus['identity'])?.model.name
  expect(says({ order_code: '6ES7 315-2EH14-0AB0', model: 'CPU 315-2 PN/DP' })).toBe('CPU 315-2 PN/DP')
  expect(says({ model: 'CPU 1214C' })).toBe('CPU 1214C')
  expect(says({ model: 'PLC' })).toBeUndefined()
  expect(says({})).toBeUndefined()
})
