import { expect, test } from 'vitest'
import type { ScreenCheck } from '../../../api/types'
import { CHAIN, chainOf, isOpen, LEVEL, pictureSize } from './findings'

const check = (finding: ScreenCheck['finding'], detail = ''): ScreenCheck => ({ at: 0, finding, detail, port: 5900 })
const states = (finding: ScreenCheck['finding']) => chainOf(check(finding)).map((x) => x.state)

test('nothing is claimed before the first check', () => {
  expect(chainOf(null).every((x) => x.state === 'ahead')).toBe(true)
})

test('every finding that is not open breaks exactly one link, and nothing after it counts as passed', () => {
  for (const finding of Object.keys(LEVEL) as ScreenCheck['finding'][]) {
    const list = states(finding)
    const at = list.indexOf('broken')
    if (isOpen(check(finding))) expect(at).toBe(-1)
    else {
      expect(list.filter((x) => x === 'broken')).toHaveLength(1)
      expect(list.slice(0, at).every((x) => x === 'passed')).toBe(true)
      expect(list.slice(at + 1).every((x) => x === 'ahead')).toBe(true)
    }
  }
})

test('a panel without a password is open, but its sign-in is weak', () => {
  expect(states('open')[CHAIN.indexOf('login')]).toBe('weak')
  expect(states('ready')[CHAIN.indexOf('login')]).toBe('passed')
})

test('the size comes from a successful check only', () => {
  expect(pictureSize(check('ready', '800 x 480 Dolum paneli'))).toBe('800 × 480')
  expect(pictureSize(check('off', '10 x 20'))).toBe('')
  expect(pictureSize(null)).toBe('')
})
