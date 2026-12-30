import { expect, test } from 'vitest'
import { closeness, isMeant, pieces } from './pieces'

const marked = (text: string, query: string) =>
  pieces(text, query)
    .map((p) => (p.hit ? `[${p.text}]` : p.text))
    .join('')

test('marks what was typed, whatever keyboard it was typed on', () => {
  expect(marked('Dolum hattı', 'hatti')).toBe('Dolum [hattı]')
  expect(marked('Işıklandırma PLC', 'isik')).toBe('[Işık]landırma PLC')
  expect(marked('İSTANBUL', 'ist')).toBe('[İST]ANBUL')
})

test('marks every word, and nothing without a query', () => {
  expect(marked('Dolum PLC 101', 'plc dol')).toBe('[Dol]um [PLC] 101')
  expect(marked('Dolum PLC', '')).toBe('Dolum PLC')
  expect(marked('Dolum PLC', 'panel')).toBe('Dolum PLC')
})

test('names that begin with the query come first', () => {
  const names = ['Ana kompresör', 'Kompresör ağ geçidi', 'Mikrokompresör', 'Pano']
  expect(names.toSorted((a, b) => closeness(a, 'kompresor') - closeness(b, 'kompresor'))).toEqual([
    'Kompresör ağ geçidi',
    'Ana kompresör',
    'Mikrokompresör',
    'Pano',
  ])
})

test('a page is found by its name and by the beginning of other words', () => {
  const network = ['Ağ erişimi', 'lan port adres sertifika bağlantı'] as const
  expect(isMeant('ag eris', ...network)).toBe(true)
  expect(isMeant('sertif', ...network)).toBe(true)
  expect(isMeant('ağ port', ...network)).toBe(true)
  // In the middle of another word it means nothing.
  expect(isMeant('lanti', ...network)).toBe(false)
  expect(isMeant('yedek', ...network)).toBe(false)
})
