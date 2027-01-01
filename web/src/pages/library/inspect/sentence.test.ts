import { expect, it } from 'vitest'
import { firstSentence } from './sentence'

it('takes the first sentence, and no ordinal for one', () => {
  expect(firstSentence('1. kanalın rölesi. Yükü burada anahtarlar.')).toBe('1. kanalın rölesi')
  expect(firstSentence('Supply up to 24. It feeds the outputs.')).toBe('Supply up to 24')
  expect(firstSentence('Supply: 24 V DC')).toBe('Supply')
  expect(firstSentence('Socket for 3.5 mm plugs.')).toBe('Socket for 3.5 mm plugs')
  expect(firstSentence('Expansion')).toBe('Expansion')
})
