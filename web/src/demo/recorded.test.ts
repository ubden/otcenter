import { expect, test } from 'vitest'
import { mover } from './time'

const files = import.meta.glob<string>('./recorded/**/*.json', { query: '?raw', import: 'default' })

test('the recording holds nothing of the computer it was made on', async () => {
  expect(Object.keys(files).length).toBeGreaterThan(8)
  for (const [name, load] of Object.entries(files)) {
    const text = await load()
    const found = text.match(
      /[A-Z]:\\\\Users|AppData|\/home\/(?!pi\b)|\/Users\/|\\\\Temp\\\\|OTCenter\\\\(?:web|target|crates)|127\.0\.0\.1:\d|DESKTOP-|WIN-/g,
    )
    expect(found, name).toBeNull()
    const mails = text.match(/[\w.+-]+@[\w-]+\.[\w.-]+/g) ?? []
    expect(
      mails.filter((m) => m !== 'support@ubden.com'),
      name,
    ).toEqual([])
    expect(text, name).not.toMatch(/"(password|secret|token)":"[^"]/)
  }
})

test('times are moved, and texts that hold times', () => {
  const [then, now] = [Date.UTC(2026, 11, 30, 7, 15, 30), Date.UTC(2027, 1, 3, 9, 0, 0)]
  const move = mover(then, now)
  expect(move({ at: then - 1000, size: 5_000_000, born: Date.UTC(2020, 0, 1) })).toEqual({
    at: now - 1000,
    size: 5_000_000,
    born: Date.UTC(2020, 0, 1),
  })
  expect(move('30.12.2026 07:15:30 Motor')).toBe('03.02.2027 09:00:00 Motor')
  expect(move('2026-12-30 07:15:00')).toBe('2027-02-03 08:59:30')
  expect(move('2026-12-30T07:15:00.5Z')).toBe('2027-02-03T08:59:30.5Z')
  expect(move('LOG/20261229.csv')).toBe('LOG/20270202.csv')
  expect(move('2011-01-01 00:00:00 and 12345678')).toBe('2011-01-01 00:00:00 and 12345678')
})
