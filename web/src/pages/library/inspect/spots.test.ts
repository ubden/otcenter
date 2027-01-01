import { describe, expect, it } from 'vitest'
import { hit, type Spot } from './spots'

const area = (x: number, y: number, w: number, h: number) => ({ x, y, w, h })
const spots: Spot[] = [
  {
    id: 'strip',
    area: area(0.1, 0.1, 0.8, 0.2),
    contacts: new Map([0, 1, 2, 3].map((i) => [i, area(0.1 + i * 0.2, 0.1, 0.2, 0.2)])),
  },
  { id: 'lamp', area: area(0.5, 0.8, 0.01, 0.01), contacts: new Map() },
]

describe('what a click on the drawing means', () => {
  it('is the contact under the pointer', () => {
    expect(hit(spots, 200, 200, 1000, 1000)).toEqual({ id: 'strip', contact: 0 })
    expect(hit(spots, 610, 190, 1000, 1000)).toEqual({ id: 'strip', contact: 2 })
  })
  it('is only the socket while its contacts are too small to tell apart', () => {
    expect(hit(spots, 4, 4, 20, 20)).toEqual({ id: 'strip', contact: undefined })
  })
  it('is the nearest screw where two blocks reach into each other', () => {
    const block = (id: string, y: number, from: number, n: number): Spot => ({
      id,
      area: area(from, 0.1, n * 0.1, 0.2),
      contacts: new Map(Array.from({ length: n }, (_, i) => [i, area(from + i * 0.1, y, 0.09, 0.09)])),
    })
    // The lower row of the right block begins half a screw before the end of the left one.
    const both = [block('supply', 0.1, 0.1, 2), block('inputs', 0.2, 0.25, 6)]
    expect(hit(both, 260, 240, 1000, 1000)).toEqual({ id: 'inputs', contact: 0 })
    expect(hit(both, 275, 140, 1000, 1000)).toEqual({ id: 'supply', contact: 1 })
  })
  it('forgives a few pixels beside something small, and no more', () => {
    expect(hit(spots, 494, 805, 1000, 1000)?.id).toBe('lamp')
    expect(hit(spots, 480, 805, 1000, 1000)).toBeUndefined()
  })
})
