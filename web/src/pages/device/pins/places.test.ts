import { describe, expect, it } from 'vitest'
import { places, type Spot, tightest } from './places'

const row = (n: number, x: number, y: number, dx: number, dy: number): Spot[] =>
  Array.from({ length: n }, (_, i) => ({ x: x + i * dx, y: y + i * dy }))

describe('names beside a board', () => {
  it('stand left and right of two upright rows', () => {
    const spots = [...row(19, 1.3, 4, 0, 2.54), ...row(19, 26.6, 4, 0, 2.54)]
    const where = places(spots, { width: 28, height: 55 })
    expect(where.slice(0, 19).every((p) => p?.side === 'left' && p.lane === 0)).toBe(true)
    expect(where.slice(19).every((p) => p?.side === 'right' && p.lane === 0)).toBe(true)
    expect(tightest(spots, where)).toBeCloseTo(2.54)
  })

  it('stand above both rows of a double header at the upper edge', () => {
    const spots = [...row(20, 8.4, 4.8, 2.54, 0), ...row(20, 8.4, 2.2, 2.54, 0)]
    const where = places(spots, { width: 85, height: 56 })
    expect(where[0]).toEqual({ side: 'top', lane: 1 })
    expect(where[20]).toEqual({ side: 'top', lane: 0 })
  })

  it('are left out for contacts in the middle and for single ones', () => {
    const spots = [...row(6, 40, 30, 0, 2.54), { x: 2, y: 2 }]
    expect(places(spots, { width: 80, height: 60 })).toEqual(Array(7).fill(undefined))
    expect(tightest(spots, Array(7).fill(undefined))).toBe(Number.POSITIVE_INFINITY)
  })
})
