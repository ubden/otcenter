import { expect, test } from 'vitest'
import { titled } from './title'

test('the number of devices in trouble stays in front of the title', () => {
  expect(titled('(3) OTCenter', 'Ağ erişimi', 'Ayarlar')).toBe('(3) Ağ erişimi · Ayarlar · OTCenter')
  expect(titled('Ayarlar · OTCenter', 'Hakkında', 'Ayarlar')).toBe('Hakkında · Ayarlar · OTCenter')
  expect(titled('(12) Hakkında · Ayarlar · OTCenter')).toBe('(12) OTCenter')
})
