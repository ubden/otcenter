/// <reference types="vite/client" />
import { describe, expect, it } from 'vitest'
import type { DeviceStatus, Direction, IoPoint, IoRange, Model, VendorFile } from '../../../api/types'
import { frontLamps } from '../../../drawings/index'
import { directed, frontOf, isOld, litOn } from './front'
import { EVERY, GAP } from './trace'

const point = (address: string, direction: Direction, value: number | null = 0): IoPoint => ({
  address,
  direction,
  analog: false,
  value,
  unit: '',
  forced: null,
  function: '',
  label: '',
  holder: '',
})
const row = (count: number, name: (i: number) => string, direction: Direction) =>
  Array.from({ length: count }, (_, i) => point(name(i), direction))
const range = (start: string, count: number): IoRange => ({ start, count })

const s7 = [range('I0.0', 12), range('Q0.0', 8)]
const s7Points = [...row(12, (i) => `I${i >> 3}.${i % 8}`, 'input'), ...row(8, (i) => `Q${i >> 3}.${i % 8}`, 'output')]
const twelve = { in: 12, out: 8 }
const tie = (points: IoPoint[], io: IoRange[], lamps: { in: number; out: number }, entered?: string) =>
  frontOf(points, { id: 'any', io }, lamps, entered)

describe('points and lamps', () => {
  it('belong together by their place in the report', () => {
    const front = tie(s7Points, s7, twelve)!
    expect(front.in[8]).toBe('I1.0')
    expect(front.out[7]).toBe('Q0.7')
    const octal = [...row(16, (i) => `X${i.toString(8)}`, 'input'), ...row(16, (i) => `Y${i.toString(8)}`, 'output')]
    expect(tie(octal, [range('X0', 16), range('Y0', 16)], { in: 16, out: 16 })?.in[8]).toBe('X10')
  })

  it('go on over several channels', () => {
    const ranges = [range('CIO0.00', 12), range('CIO1.00', 6), range('CIO100.00', 8), range('CIO101.00', 4)]
    const two = (n: number) => String(n).padStart(2, '0')
    const points = [
      ...row(18, (i) => `CIO${Math.floor(i / 12)}.${two(i % 12)}`, 'input'),
      ...row(12, (i) => `CIO${100 + (i >> 3)}.${two(i % 8)}`, 'output'),
    ]
    const front = tie(points, ranges, { in: 18, out: 12 })!
    expect([front.in[12], front.out[8]]).toEqual(['CIO1.00', 'CIO101.00'])
  })

  it('also when the driver cannot tell inputs from outputs', () => {
    const points = [...row(16, (i) => `P000${i.toString(16)}`, 'other'), ...row(16, (i) => `P002${i}`, 'other')]
    const front = tie(points, [range('P0000', 16), range('P0020', 16)], { in: 16, out: 16 })!
    expect(front.out[0]).toBe('P0020')
    const model = { io: [range('P0000', 16), range('P0020', 16)], digital_inputs: 16, digital_outputs: 16 }
    const sorted = directed(points, model).map((p) => p.direction)
    expect([sorted[15], sorted[16]]).toEqual(['input', 'output'])
    expect(directed(points, model, 'P0100:32')).toBe(points)
    expect(directed(points, { ...model, digital_inputs: null })).toBe(points)
  })

  it('are not guessed for addresses that a person entered', () => {
    expect(tie(s7Points, s7, twelve, 'I4.0:12, Q4.0:8')).toBeUndefined()
    expect(tie(s7Points, s7, twelve, 'I0.0:12')).toBeUndefined()
    expect(tie(s7Points, s7, twelve, ' %i0.0 : 12;\nQ0.0:8 ')).toBeDefined()
    expect(tie(s7Points, s7, twelve, ' ')).toBeDefined()
  })

  it('are left out where they do not fit the front', () => {
    expect(tie(s7Points, s7, { in: 0, out: 0 })).toBeUndefined()
    expect(tie(s7Points, s7, { in: 14, out: 6 })).toBeUndefined()
    expect(tie(s7Points.slice(1), s7, twelve)).toBeUndefined()
    expect(tie([...s7Points].reverse(), s7, twelve)).toBeUndefined()
    expect(tie(s7Points, [range('I0.4', 12), range('Q0.0', 8)], twelve)).toBeUndefined()
    expect(
      tie(
        s7Points.map((p) => ({ ...p, analog: true })),
        s7,
        twelve,
      ),
    ).toBeUndefined()
  })

  it('light only for a value of 1', () => {
    const points = s7Points.map((p) =>
      p.address === 'I1.0' || p.address === 'Q0.7'
        ? { ...p, value: 1 }
        : p.address === 'I0.1'
          ? { ...p, value: null }
          : p,
    )
    expect(litOn(tie(points, s7, twelve)!, points)).toEqual({ in: new Set([8]), out: new Set([7]) })
  })
})

describe('a reading is old', () => {
  const status = (condition: DeviceStatus['condition'], checked_at: number) =>
    ({ condition, checked_at }) as DeviceStatus

  it('when no answer came for a while, also without an error', () => {
    expect(isOld(1_000, EVERY)).toBe(false)
    expect(isOld(1_000, GAP + 1)).toBe(true)
    expect(isOld(1_000, 0, status('ok', 9_000))).toBe(false)
  })

  it('when the device was found offline after it, as on a paused page', () => {
    expect(isOld(1_000, 0, status('offline', 9_000))).toBe(true)
    // It answers again, and the next check has not seen that yet.
    expect(isOld(9_000, 0, status('offline', 1_000))).toBe(false)
  })
})

it('every model with factory addresses has its lamps, except the known ones', () => {
  const files = import.meta.glob<VendorFile>('../../../../../library/*.json', { eager: true, import: 'default' })
  const models = Object.values(files)
    .flatMap((f) => f.families)
    .flatMap((f) => f.models)
    .filter((m) => m.io?.length)
    .map((m) => ({ ...m, ports: m.ports ?? [], drawing: { ...m.drawing, params: m.drawing.params ?? {} } }) as Model)
  const without = models.filter((m) => {
    const points = m.io.flatMap((r) => row(r.count, (i) => `${r.start}+${i}`, 'other'))
    return !frontOf(points, m, frontLamps(m))
  })
  expect(models.length).toBeGreaterThan(60)
  expect(without.map((m) => m.id).sort()).toEqual([
    // Drawn without lamps for the single points.
    'ls.xbm.xbm-dn16s',
    // Which lamp is which is not proven.
    'ls.xbm.xbm-dn32h',
    // Drawn without lamps for the single points.
    'ls.xbm.xbm-dn32s',
    'ls.xbm.xbm-dr16s',
    // The numbers of its terminals have gaps, which the drawing does not show.
    'omron.cp1h.y20dt-d',
    // Not proven either.
    'siemens.s7-200-smart.cpu-sr20',
    'siemens.s7-200-smart.cpu-st60',
  ])
})
