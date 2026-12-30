import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeAll, expect, test, vi } from 'vitest'
import home from '../../pages/index.html?raw'
import shelves from '../../pages/kutuphane/index.html?raw'
import { inLanguage } from '../api/names'
import type { Entry } from '../api/queries'
import type { DeviceClass, Model, VendorFile } from '../api/types'
import { drawParts, frontLamps, lampSignals, SHOWCASE } from '../drawings'
import { DARK } from '../drawings/kit'
import { NO_FILTER, sift } from '../pages/library/search'
import { libraryLink, wantsShelves } from './address'
import { PRODUCTS, ROWS, type Row } from './compare'
import { STORY, WALL } from './data/chosen'
import drivers from './data/drivers.json'
import tried from './data/evidence.json'
import makers from './data/makers.json'
import story from './data/story.json'
import wall from './data/wall.json'
import { skyline } from './landing/skyline'
import { loadLibrary, loadMaker } from './library'
import { MAKER_LOGOS } from './logos'
import { en } from './words/en'
import { tr } from './words/tr'

// The whole library is read first, and the computer may be slow.
vi.setConfig({ testTimeout: 30_000, hookTimeout: 30_000 })

let library: VendorFile[]
let entries: Entry[]
beforeAll(async () => {
  library = await loadLibrary()
  entries = library.flatMap(({ vendor, families }) =>
    families.flatMap((family) => family.models.map((model) => ({ vendor, family, model }))),
  )
})
const modelOf = (id: string) => entries.find((e) => e.model.id === id)

test('the library has as many families and models as its own check counts', async () => {
  const said: string[] = []
  const log = vi.spyOn(console, 'log').mockImplementation((line) => said.push(String(line)))
  // @ts-expect-error a script without types
  await import('../../../library/check.mjs')
  log.mockRestore()
  const [, families, models] = /(\d+) families, (\d+) models/.exec(said.join('\n'))!
  expect(library.flatMap((v) => v.families)).toHaveLength(Number(families))
  expect(entries).toHaveLength(Number(models))
  expect(new Set(entries.map((e) => e.model.id)).size).toBe(entries.length)
})

test('one maker alone is the same as in the whole library', async () => {
  for (const v of library) expect(await loadMaker(v.vendor.id), v.vendor.id).toEqual(v)
})

test('an English reader gets no Turkish name, and the same device in the drawing', () => {
  let other = 0
  for (const v of library) {
    const english = inLanguage(v, 'en')
    for (const [i, family] of english.families.entries()) {
      for (const { name } of [english.vendor, family, ...family.models])
        expect(name).not.toMatch(/[çğıöşüÇĞİÖŞÜ]|\bnesil\b/)
      for (const [k, model] of family.models.entries()) {
        const turkish = v.families[i]!.models[k]!
        if (model.name === turkish.name) continue
        other++
        // Only what is written on the front may differ.
        const bare = (m: Model) => drawParts(m, SHOWCASE).replace(/<text[^>]*>.*?<\/text>/gs, '')
        expect(bare(model), model.id).toBe(bare(turkish))
      }
    }
    expect(inLanguage(v, 'tr')).toEqual(v)
  }
  expect(other).toBeGreaterThan(25)
})

const MAKE = 'run `node src/site/data/make.mjs` in web'

test('the devices of the first screen are the drawings of today', () => {
  expect(wall.map((d) => d.id)).toEqual(WALL)
  for (const d of wall) {
    const { vendor, model } = modelOf(d.id)!
    expect([d.maker, d.name, d.w, d.h], MAKE).toEqual([vendor.name, model.name, model.size.width, model.size.height])
    expect(d.lit === drawParts(model, SHOWCASE) && d.dark === drawParts(model, DARK), `${d.id}: ${MAKE}`).toBe(true)
    expect(d.signals, MAKE).toEqual(lampSignals(model))
  }
})

test('the devices of the story are those of the library', () => {
  const known = story as Record<string, { maker: string; family: string; model: { name: string } }>
  expect(Object.keys(known)).toEqual(STORY)
  for (const id of STORY) {
    const { vendor, family, model } = modelOf(id)!
    expect(known[id], `${id}: ${MAKE}`).toMatchObject({ maker: vendor.name, family: family.name })
    expect(model, `${id}: ${MAKE}`).toMatchObject({ name: known[id]!.model.name })
    expect(drawParts(known[id]!.model as never, SHOWCASE) === drawParts(model, SHOWCASE), `${id}: ${MAKE}`).toBe(true)
  }
  // The input and output scene lights three inputs and five outputs.
  const { in: inputs, out } = frontLamps(modelOf('mitsubishi.iq-f.fx5u-32m')!.model)
  expect(inputs).toBeGreaterThanOrEqual(3)
  expect(out).toBeGreaterThanOrEqual(5)
})

test('the outlines of the makers are those of the library', () => {
  expect(makers).toHaveLength(library.length)
  for (const { id, name, families } of makers) {
    const { vendor, families: known } = library.find((v) => v.vendor.id === id)!
    expect(name, MAKE).toBe(vendor.name)
    expect(families, `${id}: ${MAKE}`).toEqual(
      known.map((f) => f.models.flatMap((m) => [Math.round(m.size.width), Math.round(m.size.height)])),
    )
  }
})

test('outlines stay in their room and do not cover each other', () => {
  for (const room of [300, 350, 1080])
    for (const { id, families } of makers) {
      const { outlines, height } = skyline(families, room, 0.135)
      expect(outlines).toHaveLength(families.flat().length / 2)
      for (const [i, o] of outlines.entries()) {
        expect(o.x + o.w, id).toBeLessThanOrEqual(room)
        expect(o.y >= 0 && o.y + o.h <= height + 0.01, id).toBe(true)
        const next = outlines[i + 1]
        if (next) expect(next.x >= o.x + o.w || next.y >= o.y + o.h, id).toBe(true)
      }
    }
})

test('the evidence that is shown is the one of the drivers', () => {
  const count: Record<string, number> = { unverified: 0, documented: 0, simulated: 0, field_verified: 0 }
  for (const d of drivers) for (const c of d.capabilities) count[c.evidence]!++
  expect(tried, MAKE).toEqual({ drivers: drivers.length, evidence: count })
  // Every driver that a family names is known to the library page.
  const known = new Set(drivers.map((d) => d.id))
  const named = library.flatMap((v) => v.families.flatMap((f) => [f.driver, ...f.other_drivers.map((o) => o.driver)]))
  expect(named.filter((id) => id && !known.has(id))).toEqual([])
})

test('a link into the library finds what it names', () => {
  const read = (link: string) => new URL(link, 'https://ubden.github.io').searchParams
  const found = (link: string) => {
    const asked = read(link)
    return sift(entries, {
      ...NO_FILTER,
      q: asked.get('ara') ?? '',
      vendor: asked.get('marka') ?? '',
      kind: (asked.get('tur') ?? '') as DeviceClass | '',
    })
  }
  for (const { id, families } of makers)
    expect(found(libraryLink({ marka: id })).total, id).toBe(families.flat().length / 2)
  expect(found(libraryLink({ marka: 'siemens', ara: '1214' })).total).toBe(4)
  expect(found(libraryLink({ ara: '6ES7 214' })).total).toBeGreaterThan(0)
  expect(found(libraryLink({ ara: 'FX5U' })).total).toBeGreaterThan(0)
  expect(read(libraryLink({ marka: 'kunbus', model: 'a b&c' })).get('model')).toBe('a b&c')
  expect(libraryLink()).not.toContain('?')
})

test('the shelves are shown first only to those who ask for them', () => {
  expect(wantsShelves('?marka=siemens')).toBe(true)
  expect(wantsShelves('?ara=1214')).toBe(true)
  expect(wantsShelves('')).toBe(false)
  expect(wantsShelves('?marka=')).toBe(false)
  expect(wantsShelves('?marka=siemens&model=siemens.s7-1200.cpu-1214c')).toBe(false)
})

test('both languages say everything', () => {
  const walk = (a: unknown, b: unknown, path: string) => {
    expect(typeof b, path).toBe(typeof a)
    if (typeof a === 'string') {
      expect(a.trim() && (b as string).trim(), path).toBeTruthy()
      // An em dash is not how we write.
      expect(`${a}${b}`, path).not.toMatch(/[—–]/)
    } else if (a && typeof a === 'object') {
      expect(Object.keys(b as object), path).toEqual(Object.keys(a))
      for (const key of Object.keys(a)) walk(a[key as never], (b as object)[key as never], `${path}.${key}`)
    }
  }
  walk(tr, en, 'words')
  // The number in the text is the one of the library.
  for (const w of [tr, en])
    for (const text of [w.plan.lead, w.head.libraryTitle]) expect(text).toContain(String(entries.length))
})

test('the pages say before the script what they say after it', () => {
  for (const { hero } of [tr, en]) {
    expect(home).toContain(`>${hero.title}</h1>`)
    expect(home).toContain(`>${hero.lead}</p>`)
  }
  for (const [html, title] of [
    [home, tr.head.title],
    [shelves, tr.head.libraryTitle],
  ] as const) {
    expect(html).toContain(`<title>${title}</title>`)
    for (const name of ['property="og:title"', 'name="twitter:title"'])
      expect(html).toContain(`<meta ${name} content="${title}" />`)
  }
  // The numbers of the library, wherever a page names them. The stand-ins are no maker.
  const makers = library.filter((v) => v.vendor.id !== 'generic').length
  for (const html of [home, shelves])
    for (const [, count, of] of html.matchAll(/(\d+) (model|PLC|üretici)/g))
      expect(Number(count), of).toBe(of === 'üretici' ? makers : entries.length)
})

test('the comparison answers for every product in every row', () => {
  const ids = PRODUCTS.map((p) => p.id)
  expect(new Set(ids).size).toBe(ids.length)
  expect(new Set(ROWS.map((r) => r.id)).size).toBe(ROWS.length)
  for (const row of ROWS) {
    expect(Object.keys(row.cells).sort(), row.id).toEqual([...ids].sort())
    expect(row.name.tr && row.name.en, row.id).toBeTruthy()
    for (const id of ids) {
      const { answer, why, source } = row.cells[id]!
      expect(['yes', 'partly', 'no', 'unknown'], `${row.id} ${id}`).toContain(answer)
      expect(why.tr && why.en, `${row.id} ${id}`).toBeTruthy()
      if (id !== 'otcenter') expect(source, `${row.id} ${id}`).toMatch(/^https:\/\//)
    }
  }
})

test('every row of the comparison is drawn, and nothing without rows', async () => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => undefined }))
  vi.stubGlobal('document', { documentElement: { dataset: {} } })
  const { CompareScene } = await import('./landing/CompareScene')
  const products = [
    { id: 'otcenter', name: 'OTCenter', maker: 'Ubden®' },
    { id: 'other', name: 'Other', maker: 'Somebody' },
  ]
  const why = { tr: 'neden', en: 'reason' }
  const rows: Row[] = (['yes', 'partly', 'no', 'unknown'] as const).map((answer) => ({
    id: answer,
    name: { tr: answer, en: answer },
    cells: { otcenter: { answer: 'no', why }, other: { answer, why, source: 'https://example.com' } },
  }))
  const drawn = renderToStaticMarkup(createElement(CompareScene, { products, rows }))
  expect(drawn.match(/data-cell=/g)).toHaveLength(8)
  expect(drawn.match(/tabindex="0"/g)).toHaveLength(1)
  expect(renderToStaticMarkup(createElement(CompareScene, { products, rows: [] }))).toBe('')
  vi.unstubAllGlobals()
})

test('every mark belongs to a maker of the library', () => {
  const ids = new Set(library.map((v) => v.vendor.id))
  expect(Object.keys(MAKER_LOGOS).filter((id) => !ids.has(id))).toEqual([])
})
