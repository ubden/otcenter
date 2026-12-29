/// <reference types="vite/client" />
import { expect, test } from 'vitest'
import type { Model, VendorFile } from '../api/types'
import { drawDevice, SHOWCASE } from './index'
import { DARK } from './kit'

const files = import.meta.glob<VendorFile>('../../../library/*.json', { eager: true, import: 'default' })
const models = Object.values(files)
  .flatMap((f) => f.families)
  .flatMap((f) => f.models)
  .map((m) => ({ ...m, ports: m.ports ?? [], drawing: { ...m.drawing, params: m.drawing.params ?? {} } }) as Model)

test('every model of the library can be drawn', () => {
  expect(models.length).toBeGreaterThan(100)
  for (const m of models) {
    for (const lamps of [SHOWCASE, DARK]) {
      const svg = drawDevice(m, lamps)
      expect(svg, m.id).toMatch(/^<svg /)
      expect(svg, m.id).not.toMatch(/NaN|undefined|Infinity/)
      // Drawings are shown as images; anything that loads or runs has no place in them.
      expect(svg, m.id).not.toMatch(/<script|<foreignObject|href=|url\(http/i)
    }
  }
})

test('the lamps of a device without connection stay dark', () => {
  const model = models.find((m) => m.id === 'siemens.s7-300.cpu-315-2-pn-dp')!
  expect(drawDevice(model, SHOWCASE)).not.toBe(drawDevice(model, DARK))
})
