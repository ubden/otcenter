import { expect, test } from 'vitest'
import { controls, type Here, isHeld, isNewer, isOutdated, mayReload, nextStage, READ } from './restart'

const here = (x: Partial<Here> = {}): Here => ({
  unsaved: false,
  typed: false,
  dialog: false,
  pathname: '/',
  search: '',
  ...x,
})

test('a window is out of date when the server has another version than at its beginning', () => {
  expect(isOutdated('0.1.0', '0.1.0')).toBe(false)
  expect(isOutdated('0.1.0', '0.2.0')).toBe(true)
  expect(isOutdated('0.2.0', '0.1.0')).toBe(true)
  // Nobody has answered yet.
  expect(isOutdated(undefined, '0.2.0')).toBe(false)
  expect(isOutdated('0.1.0', undefined)).toBe(false)
})

test('a window where nobody works loads itself again after it has said so', () => {
  expect(nextStage('says', false, 0)).toBe('says')
  expect(nextStage('says', false, READ - 1)).toBe('says')
  expect(nextStage('says', false, READ)).toBe('reloads')
})

test('a window where somebody works never loads itself again, also not later', () => {
  expect(nextStage('says', true, 0)).toBe('offers')
  expect(nextStage('says', true, READ)).toBe('offers')
  expect(nextStage('offers', false, READ * 100)).toBe('offers')
})

test('a server that changes its version again and again does not take the window along each time', () => {
  const now = Date.parse('2026-12-30T04:00:00')
  const minutes = (...list: number[]) => list.map((n) => now - n * 60_000)
  expect(mayReload([], now)).toBe(true)
  expect(mayReload(minutes(2, 1), now)).toBe(true)
  expect(mayReload(minutes(3, 2, 1), now)).toBe(false)
  // Later it is trusted again.
  expect(mayReload(minutes(14, 13, 12), now)).toBe(true)
  // A clock that was set back does not hold it for ever.
  expect(mayReload(minutes(-900, -900, -900), now)).toBe(true)
})

test('whatever would be lost holds the window', () => {
  expect(isHeld(here())).toBe(false)
  for (const x of [{ unsaved: true }, { typed: true }, { dialog: true }]) expect(isHeld(here(x))).toBe(true)
  expect(isHeld(here({ pathname: '/cihaz/d1/ekran', search: '?kontrol=1' }))).toBe(true)
})

test('only control of a panel counts, not looking at it', () => {
  expect(controls('/cihaz/d1/ekran', '?kontrol=1')).toBe(true)
  expect(controls('/cihaz/d1/ekran', '')).toBe(false)
  expect(controls('/cihaz/d1', '?kontrol=1')).toBe(false)
  expect(controls('/cihaz/d1/kayit/s1', '?kontrol=1')).toBe(false)
})

test('versions are compared number by number', () => {
  expect(isNewer('0.10.0', '0.9.9')).toBe(true)
  expect(isNewer('0.1.0', '0.2.0')).toBe(false)
  expect(isNewer('1.0.0', '1.0.0')).toBe(false)
})
