import { expect, test } from 'vitest'
import type { Element, LineRow, Rung } from '../api/types'
import { changedWords, common, type Piece, rungMarks, words } from './diff'

const shown = (list: Piece[] | undefined) => list?.map((p) => (p.changed ? `[${p.text}]` : p.text)).join('')

test('equal entries are paired in order', () => {
  expect(common(['a', 'b', 'c', 'd'], ['a', 'x', 'c', 'd'])).toEqual([
    [0, 0],
    [2, 2],
    [3, 3],
  ])
  expect(common(['a', 'a'], ['a'])).toEqual([[0, 0]])
  expect(common([], ['a'])).toEqual([])
})

test('only the changed words of a line are marked', () => {
  const found = words('  IF Speed > 40 AND Ready THEN', '  IF Speed > 55 AND Ready OR Test THEN')
  expect(shown(found?.[0])).toBe('  IF Speed > [40] AND Ready THEN')
  expect(shown(found?.[1])).toBe('  IF Speed > [55] AND Ready [OR Test] THEN')
  expect(words('Speed := 4;', 'END_WHILE')).toBeUndefined()
})

test('a removed line finds its successor among more added lines', () => {
  const row = (kind: 'removed' | 'added', text: string): LineRow => ({ kind, text, old: null, new: null, count: 1 })
  const rows = [
    row('removed', 'Speed := 40.0;'),
    row('added', '// Slower at night'),
    row('added', 'Speed := 42.5;'),
    row('added', 'x'),
  ]
  const found = changedWords(rows)
  expect(shown(found.get(rows[0]!))).toBe('Speed := [40.0];')
  expect(shown(found.get(rows[2]!))).toBe('Speed := [42.5];')
  expect(found.size).toBe(2)
})

const one = (op: string, ...args: string[]): Element => ({
  type: 'instruction',
  op,
  args,
  shape: op === 'XIC' ? 'open' : 'box',
})
const rung = (...series: Element[]): Rung => ({ comment: '', text: '', series })

test('a second contact with the same name counts as changed', () => {
  const [gone, come] = rungMarks(rung(one('XIC', 'A'), one('XIC', 'A')), rung(one('XIC', 'A')))
  expect(gone.size).toBe(1)
  expect(come.size).toBe(0)
})

test('a box with a new operand is marked at that operand', () => {
  const [a, b] = [one('TON', 'T1', '5000', '0'), one('TON', 'T1', '8000', '0')]
  const [gone, come] = rungMarks(rung(one('XIC', 'A'), a), rung(one('XIC', 'A'), b))
  expect([...gone.values()]).toEqual([new Set([1])])
  expect([...come.values()]).toEqual([new Set([1])])
})
