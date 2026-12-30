import { expect, test } from 'vitest'
import { en } from '../../../i18n/en'
import { fill } from '../../../i18n/fill'
import { tr } from '../../../i18n/tr'
import { changeOf, partsOf, shownPath } from './names'
import type { Changed } from './state'

// The same names as in the tests of `crates/otc-server/src/panel_data.rs`.
test.each([
  ["RECIPE/Şurup 1;2 'x'.csv", "RECIPE/Şurup 1;2 'x'.csv"],
  ['RECIPE/fiyat\u202evsc.exe', 'RECIPE/fiyat[U+202E]vsc.exe'],
  ['a\u200b.csv', 'a[U+200B].csv'],
  ['a\u00a0b\tc.csv', 'a[U+00A0]b[U+0009]c.csv'],
  ['a\u{e0041}.csv', 'a[U+E0041].csv'],
  [' a/b  c.csv ', '␣a/b ␣c.csv␣'],
  ['RECIPE/\u05dc\u05d7\u05dd.csv', 'RECIPE/\u2066\u05dc\u05d7\u05dd.csv\u2069'],
  ['', ''],
])('a name misleads nobody: %j', (path, seen) => {
  expect(shownPath(path)).toBe(seen)
})

test('every character that is hidden or turns the text leaves a mark', () => {
  const turning = '\u061c\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069'
  const unseen = '\u00ad\u034f\u115f\u180e\u2000\u200b\u200d\u2028\u202f\u2060\u2800\u3000\u3164\ufe0f\ufeff\uffa0'
  for (const c of turning + unseen) {
    const seen = shownPath(`a${c}b`)
    expect(seen).toMatch(/^a\[U\+[0-9A-F]{4}\]b$/)
  }
})

test('two names that differ never look the same', () => {
  const names = ['a b.csv', 'a  b.csv', 'a\u00a0b.csv', 'a\u200bb.csv', 'ab.csv', 'ab.csv ', ' ab.csv']
  expect(new Set(names.map(shownPath)).size).toBe(names.length)
})

test('name and folder are shown apart, and each keeps its marks', () => {
  expect(partsOf('A/RECIPE/1.csv')).toEqual({ name: '1.csv', folder: 'A/RECIPE' })
  expect(partsOf('1.csv')).toEqual({ name: '1.csv', folder: '' })
  expect(partsOf('A\u202e/b\u200f.csv')).toEqual({ name: 'b[U+200F].csv', folder: 'A[U+202E]' })
})

const changes = (...kinds: Changed['change'][]): Changed[] =>
  kinds.map((change, i) => ({ path: `${i}.csv`, change, content: 1 }))

test('an event says what has happened to its recipes', () => {
  expect(changeOf({ all: 'added', changes: changes('added'), total: 1 })).toBe('added')
  expect(changeOf({ all: null, changes: changes('added', 'removed'), total: 2 })).toBe('mixed')
  // More than are named, and one of the others is another case.
  expect(changeOf({ all: null, changes: changes('added'), total: 30 })).toBe('mixed')
  // Events from before it was written down.
  expect(changeOf({ changes: changes('removed', 'removed'), total: 2 })).toBe('removed')
  expect(changeOf({ changes: changes('removed', 'changed'), total: 2 })).toBe('mixed')
  expect(changeOf({ changes: changes('added'), total: 30 })).toBe('changed')
  expect(changeOf({})).toBe('changed')
})

test('the title fits one recipe and many of them', () => {
  const files = 'a.csv'
  expect(fill(tr.ev_data_recipe_added, { n: 1, files })).toBe('Panelde yeni reçete: a.csv')
  expect(fill(tr.ev_data_recipe_changed, { n: 2, files })).toBe('Paneldeki reçeteler değişti: a.csv')
  expect(fill(tr.ev_data_recipe_changed, { n: 1, files })).toBe('Paneldeki reçete değişti: a.csv')
  expect(fill(en.ev_data_recipe_added, { n: 2, files })).toBe('New recipes on the panel: a.csv')
  expect(fill(en.ev_data_recipe_removed, { n: 1, files })).toBe('A recipe was deleted from the panel: a.csv')
  expect(fill(en.ev_data_recipe_removed, { n: 3, files })).toBe('Recipes were deleted from the panel: a.csv')
})
