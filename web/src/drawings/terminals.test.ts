/// <reference types="vite/client" />
import { expect, test } from 'vitest'
import type { Model, VendorFile } from '../api/types'
import { drawDevice, drawFront, drawParts, frontLamps, SHOWCASE } from './index'
import { DARK, type Terminals } from './kit'

const files = import.meta.glob<VendorFile>('../../../library/*.json', { eager: true, import: 'default' })
const models = Object.values(files)
  .flatMap((f) => f.families)
  .flatMap((f) => f.models)
  .map(
    (m) =>
      ({
        ...m,
        ports: m.ports ?? [],
        io: m.io ?? [],
        drawing: { ...m.drawing, params: m.drawing.params ?? {} },
      }) as Model,
  )
const fronts = models.map((model) => ({ model, count: frontLamps(model) })).filter((f) => f.count.in + f.count.out > 0)

const on = (side: keyof Terminals, ...index: number[]): Terminals => ({
  in: new Set(side === 'in' ? index : []),
  out: new Set(side === 'out' ? index : []),
})

interface Lamp {
  io: string
  lit: boolean
  art: string
  x: number
  y: number
}
const lampsOf = (svg: string): Lamp[] =>
  [...svg.matchAll(/<g data-part="lamp"[^>]*data-lit="(\d)" data-io="([^"]+)">(.*?)<\/g>/g)].map(
    ([, lit, io, art = '']) => {
      const n = (name: string) => Number(art.match(new RegExp(` ${name}="([-\\d.]+)"`))?.[1])
      const round = art.startsWith('<circle')
      return {
        io: io!,
        lit: lit === '1',
        art,
        x: round ? n('cx') : n('x') + n('width') / 2,
        y: round ? n('cy') : n('y') + n('height') / 2,
      }
    },
  )

/** The printed text that stands closest to a lamp. */
function beside(svg: string, lamp: Lamp) {
  const texts = [...svg.matchAll(/<text x="([-\d.]+)" y="([-\d.]+)" font-size="([\d.]+)"[^>]*>([^<]*)</g)]
  const far = (t: RegExpMatchArray) => Math.hypot(Number(t[1]) - lamp.x, Number(t[2]) - Number(t[3]) * 0.36 - lamp.y)
  return texts.reduce((a, b) => (far(b) < far(a) ? b : a))[4]
}

test('every input and output lights its own lamp and no other', () => {
  expect(fronts.length).toBeGreaterThan(100)
  for (const { model, count } of fronts) {
    const dark = lampsOf(drawFront(model, DARK, on('in')))
    const names = [...Array(count.in).keys()].map((i) => `in-${i}`)
    names.push(...[...Array(count.out).keys()].map((i) => `out-${i}`))
    expect(dark.map((l) => l.io).sort(), model.id).toEqual(names.sort())
    expect(new Set(dark.map((l) => `${l.x} ${l.y}`)).size, model.id).toBe(dark.length)
    for (const side of ['in', 'out'] as const) {
      const last = count[side] - 1
      for (const i of new Set([0, 7, 8, 12, 16, last].filter((n) => n >= 0 && n <= last))) {
        const lit = lampsOf(drawFront(model, DARK, on(side, i)))
        const changed = lit.filter((l, at) => l.art !== dark[at]!.art)
        expect(
          changed.map((l) => l.io),
          `${model.id} ${side} ${i}`,
        ).toEqual([`${side}-${i}`])
        expect(lit.filter((l) => l.lit).map((l) => l.io)).toEqual([`${side}-${i}`])
      }
    }
  }
})

test('models with factory addresses count from left to right or downwards within a group', () => {
  const built = fronts.filter((f) => f.model.io.length)
  expect(built.length).toBeGreaterThan(50)
  for (const { model, count } of built) {
    const place = new Map(lampsOf(drawFront(model, DARK, on('in'))).map((l) => [l.io, l]))
    // Here the numbers of the terminals are the lamps, in two rows that stand half a step apart.
    const staggered = /^omron\.cp1[lh]\./.test(model.id)
    for (const side of ['in', 'out'] as const)
      for (let i = 1; i < count[side]; i++) {
        const [a, b] = [place.get(`${side}-${i - 1}`)!, place.get(`${side}-${i}`)!]
        const onwards = staggered || Math.abs(a.y - b.y) < 0.1 ? b.x > a.x : b.y > a.y
        // A block of 16 with its own socket begins at the top again.
        expect(onwards || i % 16 === 0, `${model.id} ${side} ${i}`).toBe(true)
      }
  }
})

test.each([
  ['omron.cp1l.m60dr-a', 'in', 11, '11'],
  ['omron.cp1l.m60dr-a', 'in', 12, '00'],
  ['omron.cp1l.m60dr-a', 'out', 23, '07'],
  ['ls.xbc.xbc-dr60su', 'in', 10, '0A'],
  ['ls.xbc.xbc-dr60su', 'in', 16, '10'],
  ['ls.xbc.xbc-dr60su', 'out', 23, '57'],
  ['fatek.fbs.fbs-60ma', 'in', 35, '35'],
  ['fatek.fbs.fbs-60ma', 'out', 8, '8'],
  ['mitsubishi.iq-f.fx5u-80m', 'in', 8, '10'],
  ['mitsubishi.iq-f.fx5u-80m', 'out', 39, '7'],
  ['mitsubishi.iq-f.fx5uc-96mt-d', 'in', 16, 'X20'],
  ['mitsubishi.iq-f.fx5uc-96mt-d', 'out', 32, 'Y40'],
  ['delta.dvp-es2.dvp60es200r', 'in', 8, '10'],
  ['delta.dvp-es2.dvp60es200r', 'out', 16, '20'],
  ['delta.dvp-se.dvp12se11r', 'in', 7, 'X7'],
  ['delta.dvp-se.dvp12se11r', 'out', 0, 'Y0'],
] as const)('%s prints the number of %s %i beside its lamp', (id, side, i, text) => {
  const svg = drawFront(models.find((m) => m.id === id)!, DARK, on(side, i))
  expect(beside(svg, lampsOf(svg).find((l) => l.lit)!)).toBe(text)
})

test('fronts that number every lamp print the numbers of the factory addresses', () => {
  // The last digits of the address: decimal in a channel of Omron, hexadecimal in a word of LS.
  const printed = (id: string, start: string, i: number) =>
    id.startsWith('omron.cp1')
      ? String(Number(start.split('.')[1]) + i)
      : /^ls\.x[be]c\..*(e|su)$/.test(id)
        ? // The figures of the manuals: XBC in two digits with the letter A to F, XEC decimal.
          id.startsWith('ls.xec')
          ? String(i)
          : (Number.parseInt(start.slice(1), 16) + i).toString(16).toUpperCase()
        : /^ls\.x[be]c/.test(id)
          ? (i % 16).toString(16).toUpperCase()
          : id.startsWith('fatek.fbs')
            ? String(i)
            : undefined
  let checked = 0
  for (const { model, count } of fronts) {
    if (!model.io.length) continue
    const wanted = model.io.flatMap((r) => Array.from({ length: r.count }, (_, i) => printed(model.id, r.start, i)))
    if (wanted.includes(undefined)) continue
    const svg = drawFront(model, DARK, on('in'))
    const place = new Map(lampsOf(svg).map((l) => [l.io, l]))
    const seen = wanted.map((_, i) =>
      beside(svg, place.get(i < count.in ? `in-${i}` : `out-${i - count.in}`)!)?.replace(/^([XY]|0(?=[\dA-F]))/, ''),
    )
    expect(seen, model.id).toEqual(wanted)
    checked++
  }
  expect(checked).toBeGreaterThan(30)
})

test('without live values nothing knows about inputs and outputs', () => {
  for (const { model } of fronts) {
    const before = drawDevice(model, SHOWCASE)
    drawFront(model, SHOWCASE, on('in', 0, 1, 2))
    expect(drawDevice(model, SHOWCASE)).toBe(before)
    expect(drawParts(model, SHOWCASE)).not.toContain('data-io')
  }
})
