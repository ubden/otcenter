import { expect, test } from 'vitest'
import type { DeviceStatus } from '../../../api/types'
import { en } from '../../../i18n/en'
import { tr } from '../../../i18n/tr'
import { isNewBoard, isTimeServer, SETTINGS_FILE, STEPS, settingsPath } from './settings'

test('a time server is an address or a name that a board can look up', () => {
  for (const good of ['', '  ', '10.0.1.1', ' ntp.fabrika.lan ', 'SAAT-1']) expect(isTimeServer(good), good).toBe(true)
  for (const bad of ['a b', 'ntp:123', 'x"', 'saat.local', 'Saat.LOCAL ', 'fe80::1', 'ş', 'a'.repeat(254)])
    expect(isTimeServer(bad), bad).toBe(false)
})

test('the address of the file names the time server only when there is one', () => {
  expect(settingsPath('d1', '  ')).toBe('/devices/d1/load/settings')
  expect(settingsPath('d1', ' 10.0.1.1 ')).toBe('/devices/d1/load/settings?time_server=10.0.1.1')
  expect(settingsPath('d1', 'a&b=c')).toBe('/devices/d1/load/settings?time_server=a%26b%3Dc')
})

test('only a board that never answered is new', () => {
  const status = (last_seen: number | null) => ({ last_seen }) as DeviceStatus
  expect(isNewBoard(undefined)).toBe(false)
  expect(isNewBoard(status(null))).toBe(true)
  expect(isNewBoard(status(1))).toBe(false)
})

test('the steps name the file as it is saved', () => {
  for (const texts of [tr, en]) expect(STEPS.some((s) => texts[s].includes(SETTINGS_FILE))).toBe(true)
})
