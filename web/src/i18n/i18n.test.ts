import { expect, test } from 'vitest'
import { en } from './en'
import { fill } from './fill'
import { type Key, tr } from './tr'

const holes = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort()

test('a word follows its number', () => {
  const words = '{n} {n|device|devices} in {area}'
  expect(fill(words, { n: 1, area: 'A' })).toBe('1 device in A')
  expect(fill(words, { n: 0, area: 'A' })).toBe('0 devices in A')
})

test('both languages fill in the same values', () => {
  for (const key of Object.keys(tr) as Key[]) {
    expect(tr[key], key).not.toBe('')
    expect(holes(en[key]), key).toEqual(holes(tr[key]))
  }
})
