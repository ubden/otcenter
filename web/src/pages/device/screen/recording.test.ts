import { expect, test } from 'vitest'
import { changes, type Piece, straighten } from './recording'

const piece = (at: number, bytes = 1): Piece => ({ at, data: new ArrayBuffer(bytes) })

test('a recording never plays longer than its session was', () => {
  expect(straighten([piece(0), piece(100), piece(200)], 100).map((p) => p.at)).toEqual([0, 50, 100])
  // Pauses are cut, so it may well be shorter.
  expect(straighten([piece(0), piece(80)], 100).map((p) => p.at)).toEqual([0, 80])
  expect(straighten([piece(0), piece(80)], undefined).map((p) => p.at)).toEqual([0, 80])
  expect(straighten([], 100)).toEqual([])
})

test('changes of the picture are shares, and the first whole picture is left out', () => {
  const list = changes([piece(0, 9000), piece(500, 400), piece(1000, 100)], 1000, 10)
  expect(list).toHaveLength(10)
  expect(list[0]).toBe(0)
  expect(list[5]).toBe(1)
  expect(list[9]).toBeCloseTo(0.5)
  expect(changes([], 0, 4)).toEqual([0, 0, 0, 0])
})
