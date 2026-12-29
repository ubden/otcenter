/// <reference types="vite/client" />
import { expect, test, vi } from 'vitest'
import type { Model, VendorFile } from '../api/types'
import { drawDevice, drawParts, lampSignals, SHOWCASE } from './index'
import { DARK } from './kit'

const files = import.meta.glob<VendorFile>('../../../library/*.json', { eager: true, import: 'default' })
const models = Object.values(files)
  .flatMap((f) => f.families)
  .flatMap((f) => f.models)
  .map((m) => ({ ...m, ports: m.ports ?? [], drawing: { ...m.drawing, params: m.drawing.params ?? {} } }) as Model)

// Some tests draw the whole library, which takes a while on a busy computer.
vi.setConfig({ testTimeout: 30_000 })

/** Panels whose picture OTCenter can show. */
const watched = new Set(
  Object.values(files)
    .flatMap((f) => f.families)
    .filter((f) => f.screen?.method === 'vnc')
    .flatMap((f) => f.models.map((m) => m.id)),
)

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

test('lamps, sockets and the display can be pointed at', () => {
  for (const m of models) {
    const svg = drawParts(m, SHOWCASE)
    expect(svg.match(/<g/g)?.length, m.id).toBe(svg.match(/<\/g>/g)?.length)
    expect(lampSignals(m).length, m.id).toBe(svg.match(/data-part="lamp"/g)?.length ?? 0)
    // The live picture of a panel is shown inside its drawing.
    const screens = svg.match(/data-part="screen"/g)?.length ?? 0
    expect(screens, m.id).toBeLessThanOrEqual(1)
    if (m.screen && watched.has(m.id)) expect(screens, m.id).toBe(1)
  }
  const cpu = models.find((m) => m.id === 'siemens.s7-300.cpu-315-2-pn-dp')!
  const names = [...drawParts(cpu, SHOWCASE).matchAll(/data-part="lamp" data-name="([^"]*)"/g)].map((x) => x[1])
  expect(names).toContain('RUN')
  expect(lampSignals(cpu)[names.indexOf('RUN')]).toEqual(['run'])
  expect(lampSignals(cpu)[names.indexOf('SF')]).toEqual(['error'])
})

test('images stay free of the names used in pages', () => {
  expect(drawDevice(models[0]!, SHOWCASE)).not.toContain('data-part')
})
