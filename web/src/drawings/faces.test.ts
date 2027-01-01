import { describe, expect, it } from 'vitest'
import type { Model } from '../api/types'
import { FACES, SOCKETS } from '../technical/types'
import { drawConnections, drawSide, faceSize, layout, namesOf, type Placed } from './faces'
import { withParts } from './kit'

const socket = (id: string, over: Partial<Placed> = {}): Placed => ({
  id,
  label: id,
  socket: 'rj45',
  face: 'bottom',
  rows: [],
  ...over,
})
const size = { w: 200, h: 50 }
const names = (n: number) => [Array.from({ length: n }, (_, i) => ({ name: `T${i}` }))]

describe('the places on a side', () => {
  const inside = (list: Placed[], s = size) => {
    for (const p of layout(list, s).values()) {
      expect(p.x).toBeGreaterThanOrEqual(0)
      expect(p.y).toBeGreaterThanOrEqual(0)
      expect(p.x + p.w).toBeLessThanOrEqual(s.w + 0.01)
      expect(p.y + p.h).toBeLessThanOrEqual(s.h + 0.01)
    }
  }
  it('keep every socket on the side, also a strip that is too long', () => {
    inside(SOCKETS.slice(0, 6).map((s, i) => socket(`${i}`, { socket: s })))
    inside([socket('strip', { socket: 'terminals', rows: names(64) })])
    inside([socket('up', { socket: 'terminals', rows: names(20), at: { edge: 'left' } })], { w: 70, h: 90 })
  })
  it('give a plug a size one can hit, also where no document names its contacts', () => {
    for (const is of ['power', 'battery', 'expansion'])
      for (const face of ['back', 'bottom', 'left'] as const) {
        const { w, h } = layout([socket('plug', { socket: 'header', is, face })], size).get('plug')!
        expect(Math.max(w, h), `${is} ${face}`).toBeGreaterThan(8)
        expect(Math.min(w, h), `${is} ${face}`).toBeGreaterThan(5)
      }
  })
  it('do not put a socket over one that has its place', () => {
    const list = [socket('fixed', { at: { x: 30, y: 25 } }), socket('a'), socket('b'), socket('c')]
    const all = [...layout(list, size).values()].sort((a, b) => a.x - b.x)
    for (const [i, p] of all.entries()) if (i) expect(p.x).toBeGreaterThanOrEqual(all[i - 1]!.x + all[i - 1]!.w)
  })
  it('make blocks of several rows flatter where they would cover each other', () => {
    const block = (id: string, rows: number, y: number) =>
      socket(id, { socket: 'terminals', rows: Array.from({ length: rows }, () => names(2)[0]!), at: { x: 60, y } })
    const all = layout([block('a', 8, 57), block('b', 12, 103)], { w: 200, h: 150 })
    const [a, b] = [all.get('a')!, all.get('b')!]
    expect(a.y + a.h).toBeLessThan(b.y)
    expect(a.y + a.h / 2).toBeCloseTo(57)
    // Alone it has the usual height.
    expect(layout([block('a', 8, 57)], { w: 200, h: 150 }).get('a')!.h).toBe(64)
  })
  it('leave the names of sockets readable that stand close below each other', () => {
    const s = { w: 70, h: 120 }
    const list = [
      socket('X1 P1', { at: { x: 21, y: 33 } }),
      socket('X1 P2', { at: { x: 21, y: 46 } }),
      socket('X80', { socket: 'terminals', rows: [...names(2), ...names(2)], at: { x: 21, y: 62 } }),
      socket('X50', { socket: 'sd', at: { x: 35, y: 9 } }),
    ]
    const places = layout(list, s)
    const printed = namesOf(list, places, s)
    for (const [id, { spot }] of printed)
      for (const [other, o] of places)
        expect(
          spot.x < o.x + o.w && o.x < spot.x + spot.w && spot.y < o.y + o.h && o.y < spot.y + spot.h,
          `${id} on ${other}`,
        ).toBe(false)
    expect(['X1 P1', 'X1 P2', 'X80'].map((id) => printed.get(id)!.anchor)).toEqual(['start', 'start', 'start'])
    // One that stands alone has its name above it.
    expect(printed.get('X50')).toMatchObject({ x: 35, anchor: 'middle' })
  })
  it('stay on a side that is hardly higher than the socket', () => {
    for (const s of ['button', 'rj45', 'usb_c'] as const)
      inside([socket('thin', { socket: s, label: '' })], { w: 36, h: 12.5 })
    inside([socket('thin', { socket: 'button', label: '' })], { w: 36, h: 9 })
  })
  it('let a name slide along a tall strip until nothing is in its way', () => {
    const strip = socket('RS-422', { socket: 'terminals', rows: names(9), turned: true, at: { x: 6, y: 40 } })
    const list = [strip, socket('beside', { at: { x: 24, y: 40 }, label: '' })]
    const s = { w: 120, h: 80 }
    const places = layout(list, s)
    const { spot } = namesOf(list, places, s).get('RS-422')!
    const other = places.get('beside')!
    const strips = places.get('RS-422')!
    expect(spot.y + spot.h <= other.y || spot.y >= other.y + other.h || spot.x + spot.w <= other.x).toBe(true)
    expect(spot.x).toBeGreaterThan(strips.x + strips.w)
    expect(spot.y).toBeGreaterThan(strips.y)
    expect(spot.y + spot.h).toBeLessThan(strips.y + strips.h)
  })
  it('take a place in millimetres as the middle of the socket', () => {
    const p = layout([socket('fixed', { at: { x: 100, y: 25 } })], size).get('fixed')!
    expect([p.x + p.w / 2, p.y + p.h / 2]).toEqual([100, 25])
  })
})

describe('the drawing of a side', () => {
  it('keeps the name plate on the back, or leaves it out', () => {
    const m = {
      id: 'mitsubishi.got1000.gt1030-lbd',
      name: 'GT1030-LBD',
      size: { width: 145, height: 76, depth: 30, confirmed: true },
      screen: {},
    } as unknown as Model
    const plate = (list: Placed[]) => {
      const box = drawSide(m, 'back', '#333333', list).match(/<rect [^>]*#E6E9EA[^>]*>/)?.[0]
      const value = (k: string) => Number(box?.match(new RegExp(` ${k}="([\\d.]+)"`))?.[1])
      return box ? { y: value('y'), h: value('height') } : undefined
    }
    const at = (y: number) => socket(`${y}`, { face: 'back', at: { x: 72, y } })
    const free = plate([])!
    expect(free.y + free.h).toBeLessThan(76)
    for (const ys of [[20], [38], [20, 45], [10, 30, 50, 66]]) {
      const p = plate(ys.map(at))
      if (p) expect(p.y + p.h, ys.join()).toBeLessThan(76)
    }
    expect(plate([10, 30, 50, 66].map(at))).toBeUndefined()
  })
  it('keeps what lies under covers out of the front until it is asked for, and inside the body', () => {
    const corner = { at: { x: 2, y: 2 }, covered: true }
    const front = drawConnections(
      [socket('cell', { ...corner, face: 'front' }), socket('port', { face: 'front' })],
      size,
    )
    expect([...new Set(front.match(/data-lid="\w+"/g))]).toEqual(['data-lid="cell"'])
    const hole = front.match(/<rect x="([\d.-]+)" y="([\d.-]+)"/)!
    expect(Number(hole[1])).toBeGreaterThanOrEqual(0)
    expect(Number(hole[2])).toBeGreaterThanOrEqual(0)
    // The other sides hide nothing that would have to be read.
    expect(drawConnections([socket('cell', { ...corner, face: 'back' })], size)).not.toContain('data-lid')
    expect(drawConnections([socket('board', { face: 'front', optional: true })], size)).toContain('data-lid="board"')
  })
  it('hides no more of the front than lies under the cover, and keeps its name on the device', () => {
    const s = { w: 27, h: 98 }
    const at = (y: number) => ({ socket: 'switch' as const, face: 'front' as const, covered: true, at: { x: 20, y } })
    const list = [socket('REMOTE M.XCHG', at(28)), socket('RST D.CLR', at(36))]
    const places = layout(list, s)
    for (const { spot } of namesOf(list, places, s).values()) {
      expect(spot.x).toBeGreaterThanOrEqual(0)
      expect(spot.x + spot.w).toBeLessThanOrEqual(s.w)
    }
    const plates = [
      ...drawConnections(list, s).matchAll(
        /data-lid="[^"]+"><rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="([\d.]+)"/g,
      ),
    ]
    expect(plates).toHaveLength(2)
    for (const p of plates) {
      expect(Number(p[1]) + Number(p[3])).toBeLessThanOrEqual(s.w)
      expect(Number(p[4])).toBeLessThan(11)
    }
  })
  it('staggers two rows of screws when one has a contact more', () => {
    const rows = (...n: number[]) => n.map((x) => names(x)[0]!)
    const first = (n: number[]) => {
      const c = socket('in', { socket: 'terminals', face: 'front', rows: rows(...n), pitch: 8, at: { x: 100, y: 25 } })
      const drawn = withParts(() => drawConnections([c], size), true)
      const found = [...drawn.matchAll(/data-contact="(\d+)"><circle cx="([\d.-]+)"/g)]
      return [0, n[0]!].map((i) => Number(found.find((f) => Number(f[1]) === i)![2]))
    }
    const [upper, lower] = first([8, 9])
    expect(upper! - lower!).toBeCloseTo(4)
    const [a, b] = first([9, 9])
    expect(a).toBeCloseTo(b!)
  })
  it('turns an Ethernet socket the way its document shows it', () => {
    const at = { x: 100, y: 25 }
    const of = (over: Partial<Placed>) => drawConnections([socket('lan', { at, label: '', ...over })], size)
    const ways = [of({}), of({ turned: 'over' }), of({ turned: true }), of({ turned: 'left' })]
    expect(new Set(ways).size).toBe(4)
    expect(ways[0]).not.toContain('rotate')
    expect(ways[1]).toContain('rotate(180)')
    expect(ways[2]).toContain('rotate(90)')
    expect(ways[3]).toContain('rotate(-90)')
  })
  it('knows every socket there is', () => {
    for (const s of SOCKETS) {
      const art = drawConnections([socket('one', { socket: s, rows: names(3) })], size)
      expect(art, s).toContain('data-conn="one"')
      expect(art, s).not.toMatch(/NaN|undefined/)
    }
  })
  it('has every contact of a monitor socket', () => {
    const contacts = (s: Placed['socket'], n: number) =>
      new Set(
        withParts(() => drawConnections([socket('one', { socket: s, rows: names(n) })], size), true).match(
          /data-contact="\d+"/g,
        ),
      ).size
    expect(contacts('vga', 15)).toBe(15)
    expect(contacts('dvi', 24)).toBe(24)
    expect(contacts('dvi', 29)).toBe(29)
  })
  it('tells the contacts of a round socket apart only where their rows are known', () => {
    const order = (s: Placed['socket'], rows: Placed['rows']) =>
      [
        ...withParts(() => drawConnections([socket('one', { socket: s, rows })], size), true).matchAll(
          /data-contact="(\d+)"/g,
        ),
      ].map((m) => Number(m[1]))
    expect(order('mini_din', names(8))).toEqual([])
    expect(order('m12', names(5))).toEqual([])
    const rows = [
      ['2', '1'],
      ['5', '4', '3'],
      ['8', '7', '6'],
    ].map((r) => r.map((name) => ({ name })))
    expect(order('mini_din', rows)).toEqual([0, 1, 2, 3, 4, 5, 6, 7])
  })
  it('swaps width and depth with the side one looks at', () => {
    const m = { size: { width: 40, height: 125, depth: 130, confirmed: true }, screen: null } as unknown as Model
    const sizes = Object.fromEntries(FACES.map((f) => [f, [faceSize(m, f).w, faceSize(m, f).h]]))
    expect(sizes).toEqual({
      front: [40, 125],
      back: [40, 125],
      top: [40, 130],
      bottom: [40, 130],
      left: [130, 125],
      right: [130, 125],
    })
  })
  it('says so when the depth is only guessed', () => {
    const m = { size: { width: 40, height: 125, depth: null, confirmed: true }, screen: null } as unknown as Model
    expect(faceSize(m, 'left').guessed).toBe(true)
    expect(faceSize(m, 'front').guessed).toBe(false)
  })
})
