// What the pictures of the README share: the library, the drawings, the type and the browser.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { drawDevice, SHOWCASE } from '../../src/drawings/index.ts'

export { SHOWCASE }
export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
export const OUT = join(ROOT, 'docs/gorsel')
mkdirSync(OUT, { recursive: true })

/** The tools live next to this file, or in the folder that OTC_MEDIA_TOOLS names. */
const need = createRequire(join(process.env.OTC_MEDIA_TOOLS ?? dirname(fileURLToPath(import.meta.url)), 'package.json'))
export const tool = async (name) => {
  const m = await import(pathToFileURL(need.resolve(name)).href)
  return m.default ?? m
}

export const vendors = new Map()
export const models = new Map()
for (const name of readdirSync(join(ROOT, 'library')).filter((f) => f.endsWith('.json')).sort()) {
  const { vendor, families } = JSON.parse(readFileSync(join(ROOT, 'library', name), 'utf8'))
  const known = vendors.get(vendor.id) ?? { ...vendor, families: [] }
  vendors.set(vendor.id, known)
  for (const family of families) {
    known.families.push(family)
    for (const m of family.models) models.set(m.id, { ports: [], ...m, drawing: { params: {}, ...m.drawing }, vendor: vendor.id })
  }
}

export const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
const round = (s) => s.replace(/-?\d+\.\d{3,}/g, (n) => String(Math.round(Number(n) * 100) / 100))

/** A drawing at its place. `x` is its left edge and `foot` its lower one; `scale` is pixels per millimetre. */
export function stand(id, x, foot, scale, { lamps = SHOWCASE, change = (s) => s } = {}) {
  const model = models.get(id)
  if (!model) throw new Error(`no model ${id}`)
  const { width: w, height: h } = model.size
  const art = change(round(drawDevice(model, lamps)))
  const open = `<svg x="${(x - 3 * scale).toFixed(1)}" y="${(foot - (h + 3) * scale).toFixed(1)}" width="${((w + 6) * scale).toFixed(1)}" height="${((h + 6) * scale).toFixed(1)}"`
  return {
    art: art.replace(/^<svg xmlns="[^"]+" viewBox/, `${open} viewBox`).replace(/ width="[\d.]+mm" height="[\d.]+mm"/, ''),
    left: x,
    right: x + w * scale,
    top: foot - h * scale,
    w: w * scale,
    h: h * scale,
  }
}

const FILES = 'web/node_modules/@fontsource-variable/mona-sans/files'
/** Mona Sans (OFL) with only the letters that are used, because a picture may not load a font. */
export async function fonts(text, looks) {
  const subset = await tool('subset-font')
  const faces = []
  for (const [family, wdth, wght] of looks)
    for (const part of ['latin', 'latin-ext']) {
      const from = readFileSync(join(ROOT, FILES, `mona-sans-${part}-wdth-normal.woff2`))
      const ext = (c) => c.codePointAt(0) > 0xff && !'ıŒœ–—‘’“”•…€™−'.includes(c)
      const letters = [...new Set(text)].filter((c) => ext(c) === (part === 'latin-ext')).join('')
      if (!letters.trim()) continue
      const font = await subset(from, letters, { targetFormat: 'woff2', variationAxes: { wdth, wght } })
      const range = [...letters].map((c) => `U+${c.codePointAt(0).toString(16)}`).join(',')
      faces.push(`@font-face{font-family:${family};src:url(data:font/woff2;base64,${font.toString('base64')}) format("woff2");unicode-range:${range}}`)
    }
  return faces.join('')
}

export function save(name, data) {
  writeFileSync(join(OUT, name), data)
  console.log(name, `${(Buffer.byteLength(data) / 1024).toFixed(0)} KB`)
}

const BROWSERS = [
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
]
export async function browser() {
  const { chromium } = await tool('playwright-core')
  return chromium.launch({ executablePath: BROWSERS.find((b) => existsSync(b)), headless: true })
}
