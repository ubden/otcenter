import { expect, test } from 'vitest'
import { joined } from './names'

test('a name shared by vendor and model is said once', () => {
  expect(joined('Raspberry Pi', 'Pi 4 Model B')).toBe('Raspberry Pi 4 Model B')
  expect(joined('Node-RED', 'Node-RED')).toBe('Node-RED')
  expect(joined('Siemens', 'CPU 1214C')).toBe('Siemens CPU 1214C')
  expect(joined('Raspberry Pi', 'Pico 2 W')).toBe('Raspberry Pi Pico 2 W')
})
