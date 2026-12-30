import { expect, test } from 'vitest'
import { drawPlace, type Place } from './places'

const PLACES: Place[] = ['here', 'nas', 'disk', 'computer']

test('every place can be drawn, and its lamps are dark while it cannot be reached', () => {
  for (const place of PLACES) {
    const [lit, dark] = [true, false].map((on) => drawPlace(place, { on, busy: false }))
    expect(lit, place).toMatch(/^<svg /)
    expect(lit, place).not.toMatch(/NaN|undefined|Infinity/)
    expect(lit!.match(/<g/g)?.length, place).toBe(lit!.match(/<\/g>/g)?.length)
    expect(lit, place).not.toBe(dark)
  }
})
