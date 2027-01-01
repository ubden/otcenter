import { expect, it } from 'vitest'
import { findFaults, inRange } from './faults'

const list = [
  { sign: 'ERROR', text: 'Kod 2110 ekranda durur' },
  { sign: '2100–2128', text: 'SP. UNIT LAY ERR.' },
  { sign: 'LINK yanmıyor', text: 'Kablo takılı değil' },
]
const find = (q: string) => findFaults(list, q, (f) => f.text).map((f) => f.sign)

it('finds a code within a range', () => {
  expect(inRange('2100–2128', '2110')).toBe(true)
  expect(inRange('2100–2128', '2129')).toBe(false)
  expect(inRange('0x3051–0x305B', '0x305a')).toBe(true)
  expect(inRange('0200-020F, 0300-035F', '0342')).toBe(true)
  // Another length is another code.
  expect(inRange('2100–2128', '21')).toBe(false)
  expect(inRange('Port 1-3 Speed', 'speed')).toBe(false)
})

it('puts the code itself before a text that mentions it', () => {
  expect(find('2110')).toEqual(['2100–2128', 'ERROR'])
})

it('goes by letters alone, with or without Turkish ones', () => {
  expect(find('link')).toEqual(['LINK yanmıyor'])
  expect(find('takili degil')).toEqual(['LINK yanmıyor'])
  expect(find('')).toHaveLength(3)
  expect(find('yok böyle')).toEqual([])
})
