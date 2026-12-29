import { expect, test } from 'vitest'
import { en } from './en'
import { type Key, tr } from './tr'

const holes = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort()

test('both languages fill in the same values', () => {
  for (const key of Object.keys(tr) as Key[]) {
    expect(tr[key], key).not.toBe('')
    expect(holes(en[key]), key).toEqual(holes(tr[key]))
  }
})
