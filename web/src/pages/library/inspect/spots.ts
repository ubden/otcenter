import type { Connection } from '../../../technical/resolve'
import { isPart, isRow } from '../../../technical/resolve'

/** A rectangle as shares of the drawing. */
export interface Area {
  x: number
  y: number
  w: number
  h: number
}

export interface Spot {
  id: string
  area: Area
  /** Places of the contacts, by their number in the order of the rows. */
  contacts: Map<number, Area>
}

/** Room for the finger or the pointer around something small, in pixels. */
const REACH = 7

/** Asks the drawing where everything stands: templates place their sockets on their own. */
export function spotsOf(svg: SVGSVGElement, list: Connection[]): Spot[] {
  const all = svg.getBoundingClientRect()
  if (!all.width) return []
  const area = (el: Element) => areaIn(all, el)
  const pins = [...svg.querySelectorAll<SVGGElement>('[data-part="pin"]')]
  const taken = new Set<Element>()
  return list.flatMap((c) => {
    if (isRow(c)) {
      const contacts = new Map<number, Area>()
      for (const [i, contact] of c.rows.flat().entries()) {
        const { name = '', address } = contact.pin ?? {}
        const title = `${name}${address && address !== name ? ` (${address})` : ''}`
        const el = pins.find((p) => !taken.has(p) && p.dataset.name === title)
        if (!el) continue
        taken.add(el)
        contacts.set(i, area(el))
      }
      return contacts.size ? [{ id: c.id, area: around([...contacts.values()]), contacts }] : []
    }
    const el = isPart(c.at)
      ? svg.querySelectorAll(`[data-part="${c.at.part}"]`)[c.at.index]
      : svg.querySelector(`[data-conn="${c.id}"]`)
    if (!el) return []
    const contacts = new Map<number, Area>()
    for (const g of el.querySelectorAll<SVGGElement>('[data-contact]')) contacts.set(Number(g.dataset.contact), area(g))
    return [{ id: c.id, area: area(el), contacts }]
  })
}

/** The lamps with these names. A lamp that stands twice is meant both times. */
export function lampSpots(svg: SVGSVGElement, names: string[], prefix: string): Spot[] {
  const all = svg.getBoundingClientRect()
  if (!all.width || !names.length) return []
  return [...svg.querySelectorAll<SVGGElement>('[data-part="lamp"][data-name]')].flatMap((el) => {
    const name = el.dataset.name ?? ''
    return names.includes(name) ? [{ id: prefix + name, area: areaIn(all, el), contacts: new Map() }] : []
  })
}

const areaIn = (all: DOMRect, el: Element): Area => {
  const r = el.getBoundingClientRect()
  return {
    x: (r.left - all.left) / all.width,
    y: (r.top - all.top) / all.height,
    w: r.width / all.width,
    h: r.height / all.height,
  }
}

function around(list: Area[]): Area {
  const [x, y] = [Math.min(...list.map((a) => a.x)), Math.min(...list.map((a) => a.y))]
  return { x, y, w: Math.max(...list.map((a) => a.x + a.w)) - x, h: Math.max(...list.map((a) => a.y + a.h)) - y }
}

/** What stands at a point of a drawing that is `w` by `h` pixels large. The smallest thing wins. */
export function hit(
  spots: Spot[],
  px: number,
  py: number,
  w: number,
  h: number,
): { id: string; contact?: number } | undefined {
  const away = (a: Area) => Math.max(a.x * w - px, px - (a.x + a.w) * w, a.y * h - py, py - (a.y + a.h) * h, 0)
  const close = spots
    .filter((s) => away(s.area) <= REACH)
    .sort((a, b) => away(a.area) - away(b.area) || a.area.w * a.area.h - b.area.w * b.area.h)
  let near = close[0]
  if (!near) return
  // Rows of screws that stand staggered reach into each other: there the nearest screw says whose place it is.
  const toContact = (s: Spot) => Math.min(...[...s.contacts.values()].map(away))
  for (const s of close.slice(1))
    if (near.contacts.size && s.contacts.size && away(s.area) <= away(near.area) && toContact(s) < toContact(near))
      near = s
  let contact: number | undefined
  let least = Number.POSITIVE_INFINITY
  for (const [i, a] of near.contacts) {
    // Contacts that are only a few pixels wide cannot be told apart.
    if (a.w * w < 5 || a.h * h < 5) continue
    const d = Math.hypot((a.x + a.w / 2) * w - px, (a.y + a.h / 2) * h - py)
    if (d < Math.min(least, Math.max(a.w * w, a.h * h) * 0.75)) {
      least = d
      contact = i
    }
  }
  return { id: near.id, contact }
}
