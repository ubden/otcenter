import { expect, test } from 'vitest'
import { type Option, sought, standsAt } from './sought'

const version = (number: number, day: string, sub?: string): Option => ({
  value: `v${number}`,
  label: `v${number} · ${day} 14:30:05`,
  names: [String(number), `v${number}`],
  sub,
  also: '12 Mart 2026',
})
const found = (list: Option[], q: string) => sought(list, q).map((o) => o.value)

test('a number finds the version of that number first', () => {
  const list = [
    version(1200, '03.05.2026'),
    version(312, '02.05.2026'),
    version(120, '01.05.2026'),
    version(12, '30.04.2026'),
  ]
  expect(found(list, '12')).toEqual(['v12', 'v1200', 'v120', 'v312'])
  expect(found(list, 'V12')).toEqual(['v12', 'v1200', 'v120'])
  expect(found(list, ' ')).toEqual(['v1200', 'v312', 'v120', 'v12'])
  expect(found(list, 'v9')).toEqual([])
})

test('what is marked stays marked when a version arrives while the list is open', () => {
  const list = [version(3, '03.05.2026'), version(2, '02.05.2026'), version(1, '01.05.2026')]
  expect(standsAt(list, 'v2')).toBe(1)
  expect(standsAt([version(4, '04.05.2026'), ...list], 'v2')).toBe(2)
  expect([standsAt(list, undefined), standsAt(list, 'v9'), standsAt([], 'v2')]).toEqual([0, 0, 0])
})

test('a date in any form and words of a note find a version', () => {
  const list = [version(3, '13.03.2026', 'Reçete düzeltildi'), version(2, '12.03.2026'), version(1, '11.02.2026')]
  expect(found(list, '12.03.2026')).toEqual(['v2'])
  expect(found(list, '03.2026')).toEqual(['v3', 'v2'])
  expect(found(list, 'mart 12')).toEqual(['v3', 'v2', 'v1'])
  expect(found(list, 'RECETE duzelt')).toEqual(['v3'])
})

test('the name counts more than the place around it', () => {
  const list: Option[] = [
    { value: 'a', label: 'Pompa 1', names: ['Pompa 1'], inside: 'Dolum' },
    { value: 'b', label: 'Ana dolum pompası', names: ['Ana dolum pompası'], inside: 'Hat 2' },
    { value: 'c', label: 'Dolum', names: ['Dolum'] },
    { value: 'd', label: 'Dolum 2', names: ['Dolum 2'], inside: 'Hat 2', also: '10.0.0.7' },
  ]
  expect(found(list, 'dolum')).toEqual(['c', 'd', 'a', 'b'])
  expect(found(list, 'hat pompa')).toEqual(['b'])
  expect(found(list, '0.0.7')).toEqual(['d'])
})
