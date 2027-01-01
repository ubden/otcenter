import { expect, test } from 'vitest'
import type { VendorFile } from '../../../api/types'
import type { Key } from '../../../i18n'
import { en } from '../../../i18n/en'
import { fill } from '../../../i18n/fill'
import { tr } from '../../../i18n/tr'
import { rowName } from './rows'

const say = (words: Record<Key, string>, locale: string) => (label: string) =>
  rowName(label, (key, values) => (values ? fill(words[key], values) : words[key]), locale)
const [turkish, english] = [say(tr, 'tr-TR'), say(en, 'en-GB')]

test('a row says in the language of the reader what it is, and keeps what is printed', () => {
  expect(turkish('inputs')).toBe('Girişler')
  expect(turkish('outputs Y16-Y9')).toBe('Çıkışlar Y16-Y9')
  expect(turkish('power (3 pins)')).toBe('Besleme (3 uç)')
  expect(turkish('X2, bottom (relay and digital input)')).toBe('X2, alt (röle ve dijital giriş)')
  expect(turkish('J14 (two USB 2.0 ports)')).toBe('J14 (iki USB 2.0 portu)')
  expect(english('inputs X01-X08')).toBe('Inputs X01-X08')
  for (const printed of ['POWER', 'J14 FAN', 'RS485', 'Q0.0-Q0.7', 'M5-Bus', 'PORT.A']) {
    expect(turkish(printed)).toBe(printed)
    expect(english(printed)).toBe(printed)
  }
})

test('no row of the library stays in English', () => {
  const files = import.meta.glob<VendorFile>('../../../../../library/*.json', { eager: true, import: 'default' })
  const rows = Object.values(files).flatMap((f) => f.families.flatMap((x) => x.models.flatMap((m) => m.pins ?? [])))
  const known = new Set(
    Object.entries(tr).flatMap(([k, v]) => (/^(rw|row)_/.test(k) ? v.toLowerCase().split(/[^\p{L}]+/u) : [])),
  )
  const strange = rows
    .flatMap((r) => turkish(r.id).match(/(?<![\p{L}\d])\p{L}?\p{Ll}{2,}(?![\p{L}\d])/gu) ?? [])
    .filter((w) => !known.has(w.toLowerCase()))
  // Names of boards, and a word that both languages share.
  expect([...new Set(strange)].sort()).toEqual(['Bus', 'Fan', 'Pico'])
})
