import { expect, test } from 'vitest'
import { en } from './en'
import { tr } from './tr'

const sources = import.meta.glob<string>('../../../crates/otc-server/src/{load.rs,load/*.rs}', {
  eager: true,
  query: '?raw',
  import: 'default',
})

test('every reason not to load has a text', () => {
  const codes = new Set<string>()
  for (const text of Object.values(sources))
    for (const m of text.matchAll(/\b(?:[cC]onflict|invalid|doubt|CONFLICT,)[(\s]+"(\w+)"/g)) codes.add(`err_${m[1]}`)
  expect(codes.size).toBeGreaterThan(20)
  for (const key of codes) {
    expect(tr).toHaveProperty(key)
    expect(en).toHaveProperty(key)
  }
})
