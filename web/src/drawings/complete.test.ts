/// <reference types="vite/client" />
import { expect, test } from 'vitest'
import type { Model, VendorFile } from '../api/types'
import { drawDevice, SHOWCASE, templates } from './index'

const files = import.meta.glob<VendorFile>('../../../library/*.json', { eager: true, import: 'default' })
const models = Object.values(files)
  .flatMap((f) => f.families)
  .flatMap((f) => f.models)
  .map((m) => ({ ...m, ports: m.ports ?? [], drawing: { ...m.drawing, params: m.drawing.params ?? {} } }) as Model)

// Fails while a brand is still being drawn. The answer is a drawing, never an exception here.
test('no model is shown as an empty box with a name', () => {
  const missing = models.filter((m) => !templates[m.drawing.template]).map((m) => m.drawing.template)
  expect([...new Set(missing)]).toEqual([])
  const shapes = (m: Model) =>
    drawDevice(m, SHOWCASE).match(/<(rect|circle|path|polygon|line|ellipse|text)/g)?.length ?? 0
  expect(models.filter((m) => shapes(m) < 12).map((m) => `${m.id}: ${shapes(m)}`)).toEqual([])
})
