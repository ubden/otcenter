import { expect, test } from 'vitest'
import { isPrivate } from './addresses'

test('public addresses are told apart from plant addresses', () => {
  for (const ip of ['10.1.2.3', '172.16.0.1', '172.31.9.9', '192.168.0.5', '127.0.0.1', '100.100.1.1'])
    expect(isPrivate(ip), ip).toBe(true)
  for (const ip of ['46.1.2.3', '172.32.0.1', '172.15.0.1', '100.128.0.1', '192.169.0.1', '8.8.8.8'])
    expect(isPrivate(ip), ip).toBe(false)
})
