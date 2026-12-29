import { expect, test } from 'vitest'
import { crowded, inReadingOrder, lineUp, neighbour, type Rect, roundLength, snap } from './plan'

const at = (id: string, x: number, y: number, w = 100, h = 100) => ({ id, rect: { x, y, w, h } })
const rect = (x: number, y: number, w = 100, h = 100): Rect => ({ x, y, w, h })

test('a moved device lines up with the edge or the centre of another', () => {
  const edge = snap(rect(304, 517), [rect(300, 0)], 6)
  expect(edge.dx).toBe(-4)
  expect(edge.guides).toContainEqual({ axis: 'x', at: 300, from: 0, to: 620 })
  // A narrow one meets the centre line of a wide one.
  expect(snap(rect(352, 517, 50), [rect(300, 0, 150)], 6).dx).toBe(-2)
})

test('without a line within reach it goes to the grid and shows nothing', () => {
  expect(snap(rect(207, 512), [rect(300, 0)], 6)).toEqual({ dx: 3, dy: -2, guides: [] })
  expect(snap(rect(207, 512), [], 6).guides).toEqual([])
})

test('reading order goes row by row even when a row is not quite level', () => {
  const list = [at('d', 0, 400), at('b', 300, 0), at('a', 0, 20), at('c', 600, 10)]
  expect(inReadingOrder(list).map((x) => x.id)).toEqual(['a', 'b', 'c', 'd'])
})

test('arrow keys go to the nearest device in that direction', () => {
  const list = inReadingOrder([at('a', 0, 0), at('b', 300, 0), at('c', 600, 0), at('d', 310, 400)])
  expect(neighbour(list, 'a', 'right')?.id).toBe('b')
  expect(neighbour(list, 'b', 'down')?.id).toBe('d')
  expect(neighbour(list, 'd', 'up')?.id).toBe('b')
  // Nothing further right: the next one in reading order.
  expect(neighbour(list, 'c', 'right')?.id).toBe('d')
  expect(neighbour(list, 'a', 'left')?.id).toBe('d')
})

test('waiting devices are lined up below the others without overlap', () => {
  const spots = lineUp(
    Array.from({ length: 20 }, () => ({ w: 100, h: 125 })),
    [rect(0, 0, 100, 500)],
  )
  expect(spots[0]).toEqual({ x: 80, y: 560 })
  expect(new Set(spots.map((s) => `${s.x},${s.y}`)).size).toBe(20)
  expect(Math.max(...spots.map((s) => s.x))).toBeLessThan(1900)
})

test('the scale shows a round length', () => {
  expect(roundLength(1, 60)).toBe(100)
  expect(roundLength(0.05, 60)).toBe(2000)
  expect(roundLength(0.3, 60)).toBe(200)
})

test('of two names that would cover each other the more important one stays', () => {
  const list = [
    { ...at('first', 0, 0), name: 'Dolum PLC' },
    { ...at('second', 120, 0), name: 'Etiketleme PLC' },
    { ...at('third', 2000, 0), name: 'Paletleme PLC' },
  ]
  expect([...crowded(list, 0.2)]).toEqual(['second'])
  expect(crowded(list, 1).size).toBe(0)
})

test('the state below the name of a device in trouble needs room too', () => {
  const list = [
    { ...at('first', 0, 0), name: 'Dolum PLC', state: 'Arıza' },
    { ...at('second', 0, 100), name: 'Etiketleme PLC' },
  ]
  expect([...crowded(list, 0.25)]).toEqual(['second'])
  expect(crowded([{ ...list[0]!, state: undefined }, list[1]!], 0.25).size).toBe(0)
})

test('no name lies on the mark of another device in trouble', () => {
  const list = [
    { ...at('first', 0, 0), name: 'Dolum PLC', state: 'Arıza' },
    { ...at('second', 0, 550), name: 'Etiketleme PLC', state: 'Arıza' },
  ]
  // The mark is on a corner, and from far away on the middle.
  expect([...crowded(list, 0.1)]).toEqual(['first'])
  expect(crowded(list, 0.1, true).size).toBe(0)
})
