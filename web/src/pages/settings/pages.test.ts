import { expect, test } from 'vitest'
import { groupsFor, isPage, movedTo } from './pages'

const ids = (may: string[]) => groupsFor((role) => may.includes(role)).flatMap((g) => g.pages.map((p) => p.id))

test('old addresses with a # lead to the page of today', () => {
  expect(movedTo('#ikinci-kopya')).toBe('/ayarlar/ikinci-kopya')
  expect(movedTo('#ag')).toBe('/ayarlar/ag')
  expect(movedTo('')).toBeUndefined()
  expect(movedTo('#yok')).toBeUndefined()
  // A name that every object has is no page.
  expect(isPage('constructor')).toBe(false)
})

test('everybody sees the pages of the own role and no empty group', () => {
  expect(ids([])).toEqual(['gorunum', 'hesap', 'hakkinda'])
  expect(groupsFor(() => false).map((g) => g.title)).toEqual(['set_g_own', 'set_g_system'])
  expect(ids(['engineer'])).toEqual(['gorunum', 'hesap', 'ikinci-kopya', 'demo', 'hakkinda'])
  expect(ids(['engineer', 'admin']).toSorted()).toEqual(
    [
      'gorunum',
      'hesap',
      'yedekleme',
      'ikinci-kopya',
      'ekranlar',
      'ag',
      'kopruler',
      'kullanicilar',
      'kurtarma',
      'demo',
      'hakkinda',
    ].toSorted(),
  )
})
