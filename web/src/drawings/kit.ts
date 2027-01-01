/**
 * Building blocks for device drawings. Every function returns SVG markup and all
 * numbers are millimetres of the real device, so devices keep their true
 * proportions next to each other. No logos and no traced photos.
 */
import type { Model } from '../api/types.ts'

/** What the lamps on the front show. Templates decide which lamp means what. */
export interface Lamps {
  power: boolean
  run: boolean
  stop: boolean
  error: boolean
  warning: boolean
  /** The device answers on the network. */
  link: boolean
}

export const DARK: Lamps = { power: false, run: false, stop: false, error: false, warning: false, link: false }

export interface Scene {
  w: number
  h: number
  model: Model
  lamps: Lamps
  /** Reads a drawing parameter of the model, or the default. */
  param: <T>(key: string, fallback: T) => T
  /** Set by templates whose body does not fill the whole rectangle or has round corners. */
  shadow: { top: number; r: number }
}

export type Template = (s: Scene) => string

const n = (v: number) => String(Math.round(v * 100) / 100)
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)

export interface Style {
  fill?: string
  stroke?: string
  /** Stroke width */
  sw?: number
  /** Corner radius */
  r?: number
  opacity?: number
}

/** What a person can point at on a drawing. */
export type PartKind =
  | 'lamp'
  | 'screen'
  | 'display'
  | 'ethernet'
  | 'serial'
  | 'usb_a'
  | 'usb_b'
  | 'usb_mini'
  | 'usb_micro'
  | 'usb_c'
  | 'card'
  | 'terminals'
  | 'pin'
  | 'hdmi'
  | 'button'
  | 'switch'
  | 'battery'
  | 'connector'

/** The inputs and outputs of a controller that are on, by their place in its own order. */
export interface Terminals {
  in: ReadonlySet<number>
  out: ReadonlySet<number>
}
/** One input or output; the first one is 0. */
export type Terminal = [side: keyof Terminals, index: number]

let live: Terminals | undefined

/** Lets `draw` light the lamps of these inputs and outputs. Without it they stay dark. */
export function withTerminals(on: Terminals, draw: () => string): string {
  live = on
  try {
    return draw()
  } finally {
    live = undefined
  }
}

export const terminalLit = (io?: Terminal) => !!io && !!live?.[io[0]].has(io[1])

/** For fronts where something else than a lamp lights up, such as a number. */
export const terminalLamp = (io: Terminal, art: string) => (live ? part('lamp', art, '', terminalLit(io), io) : art)

let marked = false
let counted = false

/**
 * Lets `draw` name the parts of its drawing, and on request each contact in them. Drawings used as
 * images go without, to stay small.
 */
export function withParts(draw: () => string, contacts = false): string {
  marked = true
  counted = contacts
  try {
    return draw()
  } finally {
    marked = false
    counted = false
  }
}

export const part = (kind: PartKind, art: string, name = '', lit?: boolean, io?: Terminal) =>
  marked
    ? `<g data-part="${kind}"${name ? ` data-name="${esc(name)}"` : ''}${lit === undefined ? '' : ` data-lit="${Number(lit)}"`}${live && io ? ` data-io="${io.join('-')}"` : ''}>${art}</g>`
    : art

/** One contact of a socket or a terminal row, counted in the order it is drawn. */
export const contact = (i: number, art: string) => (counted ? `<g data-contact="${i}">${art}</g>` : art)

/** A contact in two layers: the hollows in the plastic, and what lies in them. */
export type Layers = [hollow: string, inside: string]

/**
 * Contacts of a terminal strip or a plug, by the titles of their pins. One that `technical` explains as a
 * whole has a `name`: what lies in its hollows is one block, and the hollows are the pins of the library.
 * The page opens the smallest thing under the pointer, so every inside is a little smaller than its hollows together.
 */
export const contacts = (titles: (string | undefined)[], art: Layers[], name = '') =>
  art.map(([hollow, inside], i) => part('pin', name ? hollow : hollow + inside, titles[i])).join('') +
  (name ? part('terminals', art.map(([, inside], i) => contact(i, inside)).join(''), name) : '')

const paint = ({ fill = 'none', stroke, sw = 0.4, opacity }: Style) =>
  `fill="${fill}"${stroke ? ` stroke="${stroke}" stroke-width="${n(sw)}"` : ''}${opacity === undefined ? '' : ` opacity="${opacity}"`}`

export const box = (x: number, y: number, w: number, h: number, s: Style = {}) =>
  `<rect x="${n(x)}" y="${n(y)}" width="${n(Math.max(w, 0))}" height="${n(Math.max(h, 0))}"${s.r ? ` rx="${n(s.r)}"` : ''} ${paint(s)}/>`

export const disc = (cx: number, cy: number, r: number, s: Style = {}) =>
  `<circle cx="${n(cx)}" cy="${n(cy)}" r="${n(r)}" ${paint(s)}/>`

export const path = (d: string, s: Style = {}) => `<path d="${d}" ${paint(s)}/>`

export const line = (x1: number, y1: number, x2: number, y2: number, stroke: string, sw = 0.4, opacity?: number) =>
  `<path d="M${n(x1)} ${n(y1)}L${n(x2)} ${n(y2)}" ${paint({ stroke, sw, opacity })}/>`

export const group = (x: number, y: number, content: string, rotate = 0) =>
  `<g transform="translate(${n(x)} ${n(y)})${rotate ? ` rotate(${n(rotate)})` : ''}">${content}</g>`

export const each = (count: number, draw: (i: number) => string) =>
  Array.from({ length: count }, (_, i) => draw(i)).join('')

export interface TextStyle {
  /** Cap height is roughly 0.72 of this. */
  size?: number
  color?: string
  anchor?: 'start' | 'middle' | 'end'
  weight?: number
  /** Letter spacing */
  spacing?: number
  rotate?: number
  /** Squeezes the text when it would be wider. */
  max?: number
  mono?: boolean
}

export function label(x: number, y: number, text: string, s: TextStyle = {}) {
  const { size = 3, color = '#20262B', anchor = 'start', weight = 400, spacing = 0, rotate = 0, max, mono } = s
  if (!text) return ''
  const wide = text.length * (size * (mono ? 0.6 : 0.56) + spacing)
  const fit = max && wide > max ? ` textLength="${n(max)}" lengthAdjust="spacingAndGlyphs"` : ''
  return (
    `<text x="${n(x)}" y="${n(y)}" font-size="${n(size)}" fill="${color}" font-weight="${weight}"` +
    `${anchor === 'start' ? '' : ` text-anchor="${anchor}"`}${spacing ? ` letter-spacing="${n(spacing)}"` : ''}` +
    `${mono ? ' font-family="Consolas,Menlo,monospace"' : ''}${rotate ? ` transform="rotate(${n(rotate)} ${n(x)} ${n(y)})"` : ''}${fit}>${esc(text)}</text>`
  )
}

/** A moulded body: flat colour, lighter top edge, darker lower and right edge. */
export function housing(x: number, y: number, w: number, h: number, fill: string, r = 1.5) {
  return (
    box(x, y, w, h, { fill, r }) +
    box(x + 0.3, y + 0.3, w - 0.6, h - 0.6, { stroke: '#FFFFFF', sw: 0.5, r: Math.max(r - 0.3, 0), opacity: 0.22 }) +
    box(x, y + h - 1.4, w, 1.4, { fill: '#000000', r: Math.min(r, 0.7), opacity: 0.16 }) +
    box(x + w - 0.9, y + r, 0.9, h - 2 * r, { fill: '#000000', opacity: 0.12 }) +
    box(x, y, w, h, { stroke: '#0B0F12', sw: 0.35, r, opacity: 0.55 })
  )
}

/** A raised or hinged cover on a body. */
export const cover = (x: number, y: number, w: number, h: number, fill: string, r = 1) =>
  box(x + 0.4, y + 0.6, w, h, { fill: '#000000', r, opacity: 0.22 }) +
  box(x, y, w, h, { fill, r }) +
  box(x + 0.3, y + 0.3, w - 0.6, 0.5, { fill: '#FFFFFF', opacity: 0.25 }) +
  box(x, y, w, h, { stroke: '#0B0F12', sw: 0.25, r, opacity: 0.4 })

/** A sunken area, such as a display window or a port bay. */
export const recess = (x: number, y: number, w: number, h: number, fill = '#15191C', r = 0.8) =>
  box(x, y, w, h, { fill, r }) +
  box(x, y, w, 0.7, { fill: '#000000', opacity: 0.35, r: Math.min(r, 0.3) }) +
  box(x, y + h - 0.35, w, 0.35, { fill: '#FFFFFF', opacity: 0.2 })

/** Groove between two parts of the body. */
export const seam = (x1: number, y1: number, x2: number, y2: number) =>
  line(x1, y1, x2, y2, '#000000', 0.35, 0.45) +
  (x1 === x2
    ? line(x1 + 0.35, y1, x2 + 0.35, y2, '#FFFFFF', 0.25, 0.22)
    : line(x1, y1 + 0.35, x2, y2 + 0.35, '#FFFFFF', 0.25, 0.22))

export const LED = {
  green: '#2FE06B',
  red: '#FF3B30',
  yellow: '#FFC21A',
  orange: '#FF8A1F',
  blue: '#3D9BFF',
  white: '#F4F8FF',
} as const

export interface LedStyle {
  r?: number
  /** Rectangular lamp size instead of a round one. */
  w?: number
  h?: number
  /** Colour of the unlit lens. */
  off?: string
  /** Text printed next to it. */
  name?: string
  /** The input or output it belongs to. */
  io?: Terminal
}

export function led(x: number, y: number, on: boolean, color: keyof typeof LED, s: LedStyle = {}) {
  const { r = 0.9, w, h, off = '#5B646B', name, io } = s
  const lit = on || terminalLit(io)
  const c = LED[color]
  if (w && h) {
    return part(
      'lamp',
      (lit ? box(x - w / 2 - 0.9, y - h / 2 - 0.9, w + 1.8, h + 1.8, { fill: c, r: 1, opacity: 0.32 }) : '') +
        box(x - w / 2, y - h / 2, w, h, { fill: lit ? c : off, r: 0.3, stroke: '#000000', sw: 0.15 }),
      name,
      lit,
      io,
    )
  }
  return part(
    'lamp',
    (lit ? disc(x, y, r * 2.1, { fill: c, opacity: 0.32 }) : '') +
      disc(x, y, r, { fill: lit ? c : off, stroke: '#000000', sw: 0.15 }) +
      disc(x - r * 0.3, y - r * 0.3, r * 0.3, { fill: '#FFFFFF', opacity: lit ? 0.85 : 0.25 }),
    name,
    lit,
    io,
  )
}

/** Lamps in a column with their names. `side` is where the text stands. */
export function ledColumn(
  x: number,
  y: number,
  pitch: number,
  rows: [string, boolean, keyof typeof LED][],
  s: TextStyle & LedStyle & { side?: 'left' | 'right' } = {},
) {
  const { side = 'right', size = 2.2 } = s
  const gap = (s.w ? s.w / 2 : (s.r ?? 0.9)) + 1
  return rows
    .map(([name, lit, color], i) => {
      const cy = y + i * pitch
      const tx = side === 'right' ? x + gap : x - gap
      return (
        led(x, cy, lit, color, { ...s, name }) +
        label(tx, cy + size * 0.35, name, { ...s, size, anchor: side === 'right' ? 'start' : 'end' })
      )
    })
    .join('')
}

/** Ethernet socket, 14 by 12 mm unless told otherwise. `flip` puts the latch on top. */
export function rj45(
  x: number,
  y: number,
  s: { w?: number; h?: number; link?: boolean; flip?: boolean; shell?: string } = {},
) {
  const { w = 14, h = 12, link = false, flip = false, shell = '#B9C0C5' } = s
  const tab = w * 0.34
  const hole = h * 0.72
  const socket =
    box(0, 0, w, h, { fill: shell, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    path(
      `M${n(w * 0.14)} ${n(h * 0.1)}H${n(w * 0.86)}V${n(hole)}H${n(w / 2 + tab / 2)}V${n(h * 0.9)}H${n(w / 2 - tab / 2)}V${n(hole)}H${n(w * 0.14)}Z`,
      { fill: '#0C0F11' },
    ) +
    each(8, (i) => contact(i, box(w * 0.22 + i * ((w * 0.56) / 7.4), h * 0.1, w * 0.035, h * 0.2, { fill: '#C9A24A' })))
  // The socket is turned, not mirrored: with the latch on top, contact 1 is on the other side.
  const turned = flip ? `<g transform="translate(${n(w)} ${n(h)}) rotate(180)">${socket}</g>` : socket
  const lampY = h * (flip ? 0.08 : 0.78)
  const lamps =
    box(w * 0.03, lampY, w * 0.16, h * 0.14, { fill: link ? LED.green : '#59636A' }) +
    box(w * 0.81, lampY, w * 0.16, h * 0.14, { fill: link ? LED.yellow : '#59636A' })
  return part('ethernet', group(x, y, turned + lamps))
}

/** D-sub socket seen from the front; `pins` is 9, 15 or 25. Length 31 mm for 9 pins. */
export function dsub(
  x: number,
  y: number,
  pins = 9,
  s: { vertical?: boolean | 'left'; length?: number; male?: boolean } = {},
) {
  const natural = pins === 9 ? 31 : pins === 15 ? 39 : 53
  const L = s.length ?? natural
  const k = L / natural
  const H = 12.5 * k
  const inner = L - 14 * k
  const x0 = (L - inner) / 2
  const top = Math.ceil(pins / 2)
  // Pin 1 is on the upper right of a socket and on the upper left of a plug.
  const row = (count: number, cy: number, before: number) =>
    each(count, (i) =>
      contact(
        before + (s.male ? i : count - 1 - i),
        disc(L / 2 + (i - (count - 1) / 2) * 2.75 * k, cy, 0.62 * k, { fill: s.male ? '#D9C27A' : '#07090A' }),
      ),
    )
  const art =
    box(0, 0, L, H, { fill: '#AEB6BB', r: 0.8 * k, stroke: '#000000', sw: 0.25 }) +
    path(`M${n(x0)} ${n(2 * k)}H${n(x0 + inner)}L${n(x0 + inner - 1.6 * k)} ${n(H - 2 * k)}H${n(x0 + 1.6 * k)}Z`, {
      fill: s.male ? '#3A4247' : '#23292D',
      stroke: '#7E878D',
      sw: 0.5 * k,
    }) +
    row(top, H / 2 - 1.4 * k, 0) +
    row(pins - top, H / 2 + 1.4 * k, top) +
    each(2, (i) => disc(i ? L - 3.3 * k : 3.3 * k, H / 2, 1.7 * k, { fill: '#8C959B', stroke: '#000000', sw: 0.2 }))
  if (s.vertical === 'left') return part('serial', group(x, y + L, art, -90))
  return part('serial', s.vertical ? group(x + H, y, art, 90) : group(x, y, art))
}

/** USB sockets: type A 13 by 5.6, B 12 by 11, mini and micro 7.5 by 3, C 9 by 3.3. */
export function usb(x: number, y: number, kind: 'a' | 'b' | 'mini' | 'micro' | 'c' = 'a', vertical = false) {
  const size = { a: [13, 5.8], b: [12, 11], mini: [7.8, 4], micro: [7.4, 2.9], c: [9, 3.4] }[kind] as [number, number]
  const [w, h] = size
  const art =
    box(0, 0, w, h, { fill: '#B4BBC0', r: kind === 'c' ? h / 2 : 0.5, stroke: '#000000', sw: 0.25 }) +
    box(0.7, 0.7, w - 1.4, h - 1.4, { fill: '#0C0F11', r: kind === 'c' ? (h - 1.4) / 2 : 0.3 }) +
    (kind === 'b'
      ? box(w * 0.3, h * 0.3, w * 0.4, h * 0.4, { fill: '#DDE2E5' })
      : box(w * 0.16, h * (kind === 'a' ? 0.52 : 0.42), w * 0.68, h * (kind === 'a' ? 0.24 : 0.16), {
          fill: '#DDE2E5',
        }))
  return part(`usb_${kind}`, vertical ? group(x + h, y, art, 90) : group(x, y, art))
}

/** Memory card slot. SD is 26 wide, microSD 13, CF 44. */
export function cardSlot(x: number, y: number, s: { w?: number; h?: number; name?: string; vertical?: boolean } = {}) {
  const { w = 26, h = 3.4, name } = s
  const art =
    box(0, 0, w, h, { fill: '#0C0F11', r: 0.5, stroke: '#8A939A', sw: 0.3 }) +
    box(w * 0.34, h * 0.35, w * 0.32, h * 0.3, { fill: '#3B4349' }) +
    (name ? label(w / 2, -1, name, { size: 2.2, anchor: 'middle', color: '#C9D0D5' }) : '')
  return part('card', s.vertical ? group(x + h, y, art, 90) : group(x, y, art), name)
}

export interface TerminalStyle {
  /** Distance between two terminals. */
  pitch?: number
  height?: number
  color?: string
  /** `screw` shows screw heads, `push` shows spring openings, `plug` shows square wire holes. */
  type?: 'screw' | 'push' | 'plug'
  names?: string[]
  nameColor?: string
  /** Text above (default) or below the row. */
  nameSide?: 'top' | 'bottom'
  /** Long names are written smaller, so that they do not run into each other. */
  fitNames?: boolean
}

/** A horizontal terminal row; use `group` with a rotation for a vertical one. */
export function terminals(x: number, y: number, count: number, s: TerminalStyle = {}) {
  const {
    pitch = 5.08,
    height = 8,
    color = '#2C3338',
    type = 'screw',
    names,
    nameColor = '#20262B',
    nameSide = 'top',
    fitNames = false,
  } = s
  const w = count * pitch
  const hole = Math.min(pitch, height) * 0.36
  const one = (cx: number) => {
    if (type === 'screw') {
      return (
        disc(cx, y + height * 0.5, hole, { fill: '#AEB6BB', stroke: '#000000', sw: 0.2 }) +
        line(
          cx - hole * 0.62,
          y + height * 0.5 + hole * 0.4,
          cx + hole * 0.62,
          y + height * 0.5 - hole * 0.4,
          '#3C454B',
          0.45,
        )
      )
    }
    if (type === 'push') {
      return (
        disc(cx, y + height * 0.68, hole * 0.8, { fill: '#0A0D0E' }) +
        box(cx - hole * 0.7, y + height * 0.16, hole * 1.4, height * 0.24, {
          fill: '#D7DBDD',
          r: 0.3,
          stroke: '#000000',
          sw: 0.15,
        })
      )
    }
    return (
      box(cx - hole * 0.75, y + height * 0.52, hole * 1.5, height * 0.34, { fill: '#0A0D0E', r: 0.2 }) +
      disc(cx, y + height * 0.27, hole * 0.6, { fill: '#9AA3A9', stroke: '#000000', sw: 0.15 })
    )
  }
  return part(
    'terminals',
    box(x, y, w, height, { fill: color, r: 0.5, stroke: '#000000', sw: 0.2 }) +
      each(count, (i) => {
        const cx = x + (i + 0.5) * pitch
        const text = names?.[i] ?? ''
        return (
          contact(i, one(cx)) +
          (i ? line(x + i * pitch, y + 0.6, x + i * pitch, y + height - 0.6, '#000000', 0.2, 0.35) : '') +
          label(cx, nameSide === 'top' ? y - 0.9 : y + height + 2.1, text, {
            size: Math.min(1.9, pitch * 0.45, fitNames ? (pitch * 0.94) / (Math.max(1, text.length) * 0.6) : 9),
            anchor: 'middle',
            color: nameColor,
          })
        )
      }),
  )
}

/** Rotary switch with its pointer; `turn` is in degrees from 12 o'clock. */
export const dial = (...where: Parameters<typeof knob>) => part('switch', knob(...where))

/** The same without being a part of its own, for several that one reads about together. */
export const knob = (cx: number, cy: number, r: number, turn = 0, fill = '#D9DDE0') =>
  disc(cx, cy, r, { fill: '#1B2024' }) +
  disc(cx, cy, r * 0.86, { fill, stroke: '#000000', sw: 0.2 }) +
  group(cx, cy, box(-r * 0.12, -r * 0.8, r * 0.24, r * 1.6, { fill: '#2B3237', r: 0.15 }), turn)

/** Slide switch; `at` from 0 (left or top) to 1. */
export const slider = (...where: Parameters<typeof slide>) => part('switch', slide(...where))

/** The same without being a part of its own. */
export const slide = (x: number, y: number, w: number, h: number, at = 0) => {
  const across = w >= h
  const grip = across ? w * 0.42 : h * 0.42
  return (
    box(x, y, w, h, { fill: '#0E1214', r: 0.4, stroke: '#8A939A', sw: 0.25 }) +
    (across
      ? box(x + at * (w - grip), y + 0.3, grip, h - 0.6, { fill: '#E3E6E8', r: 0.3 })
      : box(x + 0.3, y + at * (h - grip), w - 0.6, grip, { fill: '#E3E6E8', r: 0.3 }))
  )
}

export const button = (x: number, y: number, w: number, h: number, fill = '#3A4248', text = '', color = '#F2F4F5') =>
  box(x + 0.2, y + 0.4, w, h, { fill: '#000000', r: Math.min(w, h) * 0.18, opacity: 0.35 }) +
  box(x, y, w, h, { fill, r: Math.min(w, h) * 0.18, stroke: '#000000', sw: 0.2 }) +
  box(x + 0.4, y + 0.35, w - 0.8, h * 0.22, { fill: '#FFFFFF', r: 0.3, opacity: 0.16 }) +
  label(x + w / 2, y + h / 2 + Math.min(h * 0.42, 3.2) * 0.36, text, {
    size: Math.min(h * 0.42, 3.2),
    anchor: 'middle',
    color,
    weight: 600,
    max: w - 1.4,
  })

/** Ventilation slots. */
export function vents(
  x: number,
  y: number,
  w: number,
  h: number,
  count: number,
  s: { vertical?: boolean; color?: string } = {},
) {
  const color = s.color ?? '#000000'
  const step = (s.vertical ? w : h) / count
  return each(count, (i) =>
    s.vertical
      ? box(x + i * step, y, step * 0.5, h, { fill: color, r: step * 0.25, opacity: 0.45 })
      : box(x, y + i * step, w, step * 0.5, { fill: color, r: step * 0.25, opacity: 0.45 }),
  )
}

export const screw = (cx: number, cy: number, r = 2, turn = 35) =>
  disc(cx, cy, r, { fill: '#A9B1B6', stroke: '#000000', sw: 0.25 }) +
  group(
    cx,
    cy,
    box(-r * 0.75, -r * 0.13, r * 1.5, r * 0.26, { fill: '#39424A' }) +
      box(-r * 0.13, -r * 0.75, r * 0.26, r * 1.5, { fill: '#39424A' }),
    turn,
  )

/** Small character display. Shows its text only when lit. */
export function lcd(
  x: number,
  y: number,
  w: number,
  h: number,
  rows: string[],
  lit: boolean,
  s: { back?: string; ink?: string } = {},
) {
  const { back = '#C8D8A8', ink = '#1D2A16' } = s
  const size = (h * 0.8) / Math.max(rows.length, 1)
  return part(
    'display',
    recess(x - 0.8, y - 0.8, w + 1.6, h + 1.6) +
      box(x, y, w, h, { fill: lit ? back : '#5E6A66', r: 0.4 }) +
      (lit
        ? rows
            .map((t, i) =>
              label(x + w * 0.05, y + h * 0.1 + size * (i + 0.78), t, {
                size: size * 0.86,
                color: ink,
                mono: true,
                max: w * 0.9,
              }),
            )
            .join('')
        : ''),
  )
}

/**
 * Process picture on a panel. Drawn by us, so it shows no vendor's screen.
 * A dark glass means that the panel does not answer.
 */
export function screen(
  x: number,
  y: number,
  w: number,
  h: number,
  lit: boolean,
  s: { mono?: boolean; accent?: string } = {},
) {
  if (!lit) {
    return part(
      'screen',
      box(x, y, w, h, { fill: '#14181B' }) +
        path(`M${n(x + w * 0.52)} ${n(y)}H${n(x + w * 0.78)}L${n(x + w * 0.46)} ${n(y + h)}H${n(x + w * 0.2)}Z`, {
          fill: '#FFFFFF',
          opacity: 0.045,
        }),
    )
  }
  const back = s.mono ? '#C5D0B4' : '#DDE2E6'
  const ink = s.mono ? '#2B3524' : '#47525B'
  const bar = s.mono ? '#56634A' : (s.accent ?? '#33556E')
  const u = Math.min(w, h) / 100
  const tank = (tx: number, level: number) =>
    box(tx, y + h * 0.3, w * 0.13, h * 0.42, { fill: '#F7F9FA', stroke: ink, sw: 0.9 * u, r: 2 * u }) +
    box(tx + 0.8 * u, y + h * (0.72 - 0.4 * level), w * 0.13 - 1.6 * u, h * 0.4 * level, {
      fill: s.mono ? '#7C8A6C' : '#7FA3BA',
    })
  const pipe = (d: string) => path(d, { stroke: ink, sw: 1.6 * u })
  const points = Array.from(
    { length: 13 },
    (_, i) => `${n(x + w * (0.68 + 0.02 * i))} ${n(y + h * (0.48 - 0.09 * Math.sin(i * 0.9) - 0.006 * i))}`,
  )
  return part(
    'screen',
    box(x, y, w, h, { fill: back }) +
      box(x, y, w, h * 0.12, { fill: bar }) +
      box(x + w * 0.03, y + h * 0.04, w * 0.2, h * 0.04, { fill: '#FFFFFF', opacity: 0.85 }) +
      box(x + w * 0.86, y + h * 0.04, w * 0.11, h * 0.04, { fill: '#FFFFFF', opacity: 0.55 }) +
      tank(x + w * 0.07, 0.7) +
      tank(x + w * 0.37, 0.45) +
      pipe(`M${n(x + w * 0.2)} ${n(y + h * 0.64)}H${n(x + w * 0.37)}`) +
      pipe(`M${n(x + w * 0.5)} ${n(y + h * 0.4)}H${n(x + w * 0.56)}V${n(y + h * 0.72)}`) +
      disc(x + w * 0.285, y + h * 0.64, 5.2 * u, { fill: '#F7F9FA', stroke: ink, sw: 0.9 * u }) +
      path(
        `M${n(x + w * 0.285 - 2.4 * u)} ${n(y + h * 0.64 - 3 * u)}L${n(x + w * 0.285 + 3.6 * u)} ${n(y + h * 0.64)}L${n(x + w * 0.285 - 2.4 * u)} ${n(y + h * 0.64 + 3 * u)}Z`,
        { fill: ink },
      ) +
      box(x + w * 0.66, y + h * 0.2, w * 0.29, h * 0.36, { fill: '#F7F9FA', stroke: ink, sw: 0.5 * u }) +
      path(`M${points.join('L')}`, { stroke: bar, sw: 1.3 * u }) +
      each(3, (i) =>
        box(x + w * 0.66, y + h * (0.61 + i * 0.055), w * (0.29 - i * 0.05), h * 0.028, { fill: ink, opacity: 0.35 }),
      ) +
      each(5, (i) =>
        box(x + w * (0.03 + i * 0.19), y + h * 0.84, w * 0.17, h * 0.11, {
          fill: i ? '#C3CAD0' : bar,
          stroke: ink,
          sw: 0.4 * u,
          r: u,
          opacity: s.mono && i ? 0.5 : 1,
        }),
      ),
  )
}

/** Clips on a DIN rail, visible above and below a body. */
export const railClip = (x: number, y: number, w = 8) =>
  box(x, y, w, 2.2, { fill: '#9BA3A8', r: 0.5, stroke: '#000000', sw: 0.2 })

/**
 * Meaning of a lamp by the name printed next to it. Input and output lamps do not
 * belong here: only `withTerminals` lights them, with values read from the device.
 */
export function statusLed(name: string, on: Lamps): [string, boolean, keyof typeof LED] {
  const key = name.toUpperCase().replace(/[^A-Z]/g, '')
  if (/^(RUNSTOP|STOPRUN|RUNSTP)$/.test(key)) return [name, on.run || on.stop, on.run ? 'green' : 'yellow']
  if (/^(RUN|RDY|READY|OK|PRG|PROGRUN)$/.test(key)) return [name, on.run, 'green']
  if (/^(STOP|PROGRAM|PROG)$/.test(key)) return [name, on.stop, 'yellow']
  // A battery lamp stays dark: a warning can have many other reasons.
  if (/^(MAINT|WARN|ALM|ALARM|PRY)$/.test(key)) return [name, on.warning, 'yellow']
  if (/^(SF|SFDIAG|ERR|ERROR|ERRALM|FAULT|FLT|INTF|NS?ERR|ERRO|SYSERR|NETERR)$/.test(key))
    return [name, on.error, 'red']
  if (/^(BUS|BF|EXTF|IFM|REDF)/.test(key)) return [name, false, 'red']
  if (/^(PWR|POWER|POW|DCV|ON|PC|V)$/.test(key)) return [name, on.power, 'green']
  if (/^(LINK|LNK|LAN|ETH|COM|NET)/.test(key) || /^(MS|NS)$/.test(key)) return [name, on.link, 'green']
  return [name, false, 'yellow']
}

export const statusLeds = (names: string[], on: Lamps) => names.map((x) => statusLed(x, on))

/** All port counts of one kind on the model. */
export const portCount = (m: Model, ...kinds: string[]) =>
  m.ports.reduce((sum, p) => sum + (kinds.includes(p.kind) ? p.count : 0), 0)
