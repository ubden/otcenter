import { expect, test } from 'vitest'
import type { AuditEntry } from '../../api/types'
import { ACTIONS, runs, sentenceOf } from './actions'

const sources = import.meta.glob<string>('../../../../crates/{otc-server,otc-store}/src/**/*.rs', {
  eager: true,
  query: '?raw',
  import: 'default',
})

const entry = (at: number, action: string, more: Partial<AuditEntry> = {}): AuditEntry => ({
  id: at,
  at,
  actor: 'ayse',
  action,
  target: 'Dolum PLC',
  detail: {},
  ...more,
})

test('every code that the server records has a sentence', () => {
  const found = new Set<string>()
  for (const text of Object.values(sources)) {
    // audit(connection, actor, "code", …); the actor is never a call with commas. Work with
    // memory cards hands its code to two helpers, at the same place.
    for (const m of text.matchAll(/\b(?:audit|begin|announce)\(\s*[^,]+,\s*[^,]+,\s*("[^"]+"|\w+)/g)) {
      if (m[1]!.startsWith('"')) found.add(m[1]!.slice(1, -1))
      // The code is chosen a few lines above, as for watching and controlling a screen.
      else
        for (const code of text
          .slice(Math.max(0, m.index - 400), m.index)
          .matchAll(/^\s*(?:[\w:]+ => )?"([a-z_]+\.[a-z_]+)",?$/gm))
          found.add(code[1]!)
    }
  }
  expect(found.size).toBeGreaterThan(30)
  expect([...found].sort()).toEqual(Object.keys(ACTIONS).sort())
})

test('an unknown code is not given a meaning', () => {
  expect(sentenceOf(entry(1, 'robot.dance'))).toBe('au_unknown')
})

test('the same step taken again is one line', () => {
  const minute = 60_000
  const list = [
    entry(30 * minute, 'device.update'),
    entry(29 * minute, 'device.update'),
    entry(28 * minute, 'device.update', { target: 'Mikser PLC' }),
    entry(27 * minute, 'device.update'),
    entry(2 * minute, 'device.update'),
  ]
  expect(runs(list).map((r) => r.length)).toEqual([2, 1, 1, 1])
})

test('a step with other details stays a line of its own', () => {
  const screen = (at: number, reason: string) =>
    entry(at, 'screen.control', { detail: { session: String(at), reason } })
  expect(runs([screen(3, 'Tartım'), screen(2, 'Tartım'), screen(1, 'Temizlik')]).map((r) => r.length)).toEqual([2, 1])
})
