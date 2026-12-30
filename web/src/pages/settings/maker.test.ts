import { expect, test } from 'vitest'
import { dayOf, releasesOf, sourceOf } from './maker'

test('the source code is only shown with an address that can be opened', () => {
  expect(sourceOf('ornek/otcenter')).toBe('https://github.com/ornek/otcenter')
  expect(sourceOf('https://github.com/ornek/otcenter.git')).toBe('https://github.com/ornek/otcenter')
  for (const none of [null, undefined, '', '  ', 'otcenter', 'javascript:alert(1)//x', 'http://ornek.com/a'])
    expect(sourceOf(none), String(none)).toBeUndefined()
})

test('the releases have a page only on GitHub', () => {
  expect(releasesOf('https://github.com/ornek/otcenter/')).toBe('https://github.com/ornek/otcenter/releases')
  expect(releasesOf('ornek/otcenter')).toBe('https://github.com/ornek/otcenter/releases')
  for (const none of [null, '', 'https://gitlab.com/ornek/otcenter', 'https://github.com.ornek.com/a/b'])
    expect(releasesOf(none), String(none)).toBeUndefined()
})

test('the day on which it was made is written out, and nothing without one', () => {
  expect(dayOf('2026-12-30', 'en-GB')).toBe('30 December 2026')
  expect(dayOf('2026-12-30T23:30:00Z', 'en-GB')).toBe('30 December 2026')
  for (const none of [null, undefined, '', 'today']) expect(dayOf(none, 'en-GB'), String(none)).toBeUndefined()
})
