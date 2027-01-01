import {
  box,
  cardSlot,
  disc,
  dsub,
  each,
  group,
  housing,
  type LED,
  label,
  led,
  line,
  part,
  path,
  railClip,
  recess,
  rj45,
  type Scene,
  screen,
  seam,
  slider,
  statusLed,
  type Template,
  terminals,
  usb,
} from './kit.ts'

const CHARCOAL = '#2C2E31'
const EDGE = '#17181A'
const ALUMINIUM = '#8D9296'
const GLASS = '#0E1012'
const GRAPHITE = '#6A6B6A'
const SHADE = '#525352'
const TEXT = '#D8DADC'
const INK = '#2B2B2B'

interface Area {
  x: number
  y: number
  w: number
  h: number
}
type Row = [string, boolean, keyof typeof LED]

const f = (v: number) => Math.round(v * 100) / 100
const grow = (a: Area, d: number): Area => ({ x: a.x - d, y: a.y - d, w: a.w + 2 * d, h: a.h + 2 * d })
const field = (a: Area, fill: string, r = 1) => box(a.x, a.y, a.w, a.h, { fill, r })
const outline = (a: Area, stroke: string, sw = 0.4, r = 1) => box(a.x, a.y, a.w, a.h, { stroke, sw, r })

/** Visible picture in its true size. The wide panels are 16:9 even where their pixel count is not, but for the MT8100i. */
function picture({ w, h, model }: Scene): Area {
  const inches = model.screen?.inches ?? 7
  const tall = !!model.screen?.px_width && model.screen.px_width / (model.screen.px_height ?? 1) === 1.6
  const ratio = tall ? 1.6 : inches === 10 ? 5 / 3 : [4.3, 7, 10.1, 15.6, 21.5].includes(inches) ? 16 / 9 : 4 / 3
  const ph = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.92) / (ph * ratio), (h * 0.86) / ph)
  const a = { w: ph * ratio * k, h: ph * k }
  return { x: (w - a.w) / 2, y: (h - a.h) / 2, ...a }
}

const show = (s: Scene, a: Area) => screen(a.x, a.y, a.w, a.h, s.lamps.power)

/** The four slopes between an outer and an inner rectangle; light falls from above. */
function slopes(outer: Area, inner: Area) {
  const [l, t, r, b] = [outer.x, outer.y, outer.x + outer.w, outer.y + outer.h].map(f)
  const [il, it, ir, ib] = [inner.x, inner.y, inner.x + inner.w, inner.y + inner.h].map(f)
  const side = (d: string, fill: string, opacity: number) => path(`M${d}Z`, { fill, opacity })
  return (
    side(`${l} ${t}L${r} ${t}L${ir} ${it}L${il} ${it}`, '#000000', 0.34) +
    side(`${l} ${t}L${il} ${it}L${il} ${ib}L${l} ${b}`, '#000000', 0.2) +
    side(`${r} ${t}L${ir} ${it}L${ir} ${ib}L${r} ${b}`, '#FFFFFF', 0.08) +
    side(`${l} ${b}L${il} ${ib}L${ir} ${ib}L${r} ${b}`, '#FFFFFF', 0.2)
  )
}

/** Brand name as plain text in the middle of the strip below the picture. */
function brand({ w, h }: Scene, below: number, color: string) {
  const size = Math.min(4.6, h * 0.026, (h - below) * 0.4)
  return label(w / 2, (below + h) / 2 + size * 0.36, 'WEINTEK', {
    size,
    color,
    weight: 700,
    anchor: 'middle',
    spacing: size * 0.12,
  })
}

/** The signs of the lamps, 2.8 mm wide: network, processor, power. */
const SIGNS = {
  network: (c: string) =>
    box(-0.5, -1.2, 1, 0.8, { stroke: c, sw: 0.2 }) +
    path('M0 -0.4V0.1M-0.9 0.5V0.1H0.9V0.5', { stroke: c, sw: 0.2 }) +
    each(2, (i) => box(-1.4 + i * 1.8, 0.5, 1, 0.8, { stroke: c, sw: 0.2 })),
  processor: (c: string) =>
    disc(0, 0, 0.6, { stroke: c, sw: 0.25 }) + each(8, (i) => group(0, 0, line(0, -0.8, 0, -1.25, c, 0.25), i * 45)),
  power: (c: string) => path('M-0.6 -0.8A1 1 0 1 0 0.6 -0.8M0 -1.2V0', { stroke: c, sw: 0.25 }),
}
type SignedRow = [...Row, keyof typeof SIGNS]

const sign = (x: number, y: number, kind: keyof typeof SIGNS, k = 1, color = TEXT) =>
  `<g transform="translate(${f(x)} ${f(y)}) scale(${k})">${SIGNS[kind](color)}</g>`

/** A sign that is a lamp itself. */
const signLamp = (x: number, y: number, [name, lit, color, kind]: SignedRow, off: string) =>
  led(x, y, lit, color, { r: 1.9, off, name }) + sign(x, y, kind, 1.1, lit ? INK : TEXT)

/**
 * Places of the lamps, measured in the figures of the data sheets. A panel with one lamp is found by its name or
 * by the width of its front; with three, the first one is power and `step` leads to the next.
 */
const ONE: Record<string, [x: number, y: number]> = {
  128: [38.9, 11],
  200.3: [39, 15],
  cmt3072xht: [39, 15],
  266: [31, 17],
  271: [33.5, 22.6],
  cmt2128x: [296.5, 66],
  cmt2158x: [350.5, 110.3],
  cmt3152x: [351, 98.3],
  400: [382, 97.3],
  546: [527.4, 143],
}
const BESIDE = { x: 349.5, y: 96.3, step: [0, 18] }
const THREE: Record<string, { x: number; y: number; step: number[] }> = {
  emt3070b1: { x: 49.8, y: 14.6, step: [-10, 0] },
  emt3120a: { x: 296, y: 47, step: [0, 18.1] },
  emt3150a: BESIDE,
  cmt3151: BESIDE,
  mt8150xe: BESIDE,
  mt8121xe3: { x: 296.3, y: 65.9, step: [0, 17.8] },
  mt8121ie: { x: 298, y: 46.2, step: [0, 17.8] },
}
/** Here the signs are printed 5 mm below the lamps; elsewhere the sign itself lights up. */
const SIGN_BELOW = ['emt3070b1', 'mt8071ie']

function panelLamp({ w, h, model, lamps }: Scene, y = h - 6) {
  const id = model.id.split('.').at(-1) ?? ''
  const below = SIGN_BELOW.includes(id) ? 5 : 0
  const off = '#5E6266'
  const three = THREE[id]
  if (three) {
    const [dx = 0, dy = 0] = three.step
    const rows: SignedRow[] = [
      ['PWR', lamps.power, 'orange', 'power'],
      // The processor lamp follows the answer on the network.
      ['CPU', lamps.link, 'green', 'processor'],
      ['COM', false, 'blue', 'network'],
    ]
    return rows
      .map((row, i) => {
        const [cx, cy] = [three.x + i * dx, three.y + i * dy]
        if (!below) return signLamp(cx, cy, row, off)
        const [name, lit, color, kind] = row
        return led(cx, cy, lit, color, { r: 1.4, off, name }) + sign(cx, cy + below, kind)
      })
      .join('')
  }
  // Green in operation, orange with a fault. Where no figure shows a lamp it stays at the lower right.
  const color = lamps.error ? 'orange' : 'green'
  const place = ONE[id] ?? ONE[w]
  if (!place) return led(w - 10, y, lamps.power, color, { r: 1, off })
  const [cx, cy] = place
  // From 15 inches on the lamp is a plain dot.
  const mark = w < 320 ? sign(cx, cy + below, 'power', 0.9, lamps.power && !below ? INK : TEXT) : ''
  return led(cx, cy, lamps.power, color, { r: 1.4, off }) + mark
}

/** One-piece plastic front with the touch glass set back a little. */
function framed(s: Scene, o: { frame: string; rim: number; step?: number; r?: number }) {
  const { w, h } = s
  const { frame, rim, step = 0, r = 4 } = o
  const a = picture(s)
  const g = grow(a, rim)
  return (
    housing(0, 0, w, h, frame, r) +
    outline({ x: 0.6, y: 0.6, w: w - 1.2, h: h - 1.2 }, EDGE, 1, r - 0.5) +
    (step
      ? outline({ x: step, y: step, w: w - 2 * step, h: h - 2 * step }, '#000000', 0.5, r - 1) +
        outline({ x: step + 0.5, y: step + 0.5, w: w - 2 * step - 1, h: h - 2 * step - 1 }, '#8A9096', 0.25, r - 1.4)
      : '') +
    outline(grow(g, 0.6), '#6A7076', 0.35, 1.6) +
    recess(g.x, g.y, g.w, g.h, '#111315', 1.2) +
    show(s, a) +
    brand(s, g.y + g.h, TEXT) +
    panelLamp(s, h - 6 - step * 0.6)
  )
}

/** Flush glass over the whole front; only a thin metal edge remains around it. */
function flush(s: Scene) {
  const { w, h } = s
  const a = picture(s)
  return (
    housing(0, 0, w, h, '#A9ADB1', 4) +
    box(2, 2, w - 4, h - 4, { fill: GLASS, r: 2.6, stroke: '#3A3D40', sw: 0.4 }) +
    path(`M${f(w * 0.62)} 2.4H${f(w * 0.8)}L${f(w * 0.62)} ${f(a.y)}H${f(w * 0.44)}Z`, {
      fill: '#FFFFFF',
      opacity: 0.035,
    }) +
    outline(grow(a, 0.8), '#23272A', 0.5, 0.6) +
    show(s, a) +
    brand(s, a.y + a.h, '#9CA2A7') +
    panelLamp(s, h - 9)
  )
}

/** Metal front: flat aluminium and a broad black band around the picture. */
function metal(s: Scene) {
  const { w, h } = s
  const a = picture(s)
  const g = grow(a, 6)
  return (
    housing(0, 0, w, h, ALUMINIUM, 3.4) +
    box(1.4, 1.4, w - 2.8, h - 2.8, { fill: '#9CA1A5', r: 2.6, stroke: '#C6CACD', sw: 0.4 }) +
    outline(grow(g, 0.9), '#3A3D40', 1, 1.8) +
    field(g, GLASS, 1.4) +
    show(s, a) +
    brand(s, g.y + g.h, INK) +
    panelLamp(s)
  )
}

const cmtX: Template = (s) => {
  const bezel = s.param<string>('bezel', 'framed')
  if (bezel === 'glass') return flush(s)
  return bezel === 'metal' ? metal(s) : framed(s, { frame: '#292B2E', rim: 4.4 })
}

const cmt: Template = (s) =>
  s.param<string>('bezel', 'framed') === 'metal' ? metal(s) : framed(s, { frame: '#3B3E42', rim: 3, step: 4.6 })
const ip: Template = (s) => framed(s, { frame: CHARCOAL, rim: 3, r: 5 })
const ie: Template = (s) => framed(s, { frame: '#313438', rim: 3, step: 2.6 })

/** Only the 15 inch XE has a metal case; the smaller ones are plastic. */
const xe: Template = (s) =>
  s.param<string>('bezel', 'metal') === 'metal' ? metal(s) : framed(s, { frame: '#313438', rim: 3, step: 2.6 })

/** Older metal front of the eMT series: a chamfer leads from the frame down to the glass. */
const emt: Template = (s) => {
  const { w, h } = s
  const a = picture(s)
  const g = grow(a, 3)
  const outer = grow(g, 4)
  return (
    housing(0, 0, w, h, '#7F858A', 4) +
    outline({ x: 1.6, y: 1.6, w: w - 3.2, h: h - 3.2 }, '#A9AEB2', 0.5, 3) +
    field(outer, '#6D7378', 0.6) +
    slopes(outer, g) +
    field(g, GLASS, 0.6) +
    show(s, a) +
    brand(s, outer.y + outer.h, '#F0F2F3') +
    panelLamp(s)
  )
}

/** i series: dark grey plastic, a foil with round corners set into it and three lamps above the picture. */
const iSeries: Template = (s) => {
  const { w, h, lamps } = s
  const a = picture(s)
  const rows: SignedRow[] = [
    [...statusLed('PWR', lamps), 'power'],
    // The processor lamp follows the answer on the network; orange is its usual colour.
    ['CPU', lamps.link, 'orange', 'processor'],
    ['COM', false, 'orange', 'network'],
  ]
  // The 10 inch model has signs that light up; the smaller ones have names, in the opposite order.
  const large = w > 220
  const small = w > 202 && !large
  const [x, y, pitch, edge] = large ? [30, 21.3, 18, 6.5] : small ? [49.1, 15.8, 10, 10] : [29.4, 14, 10.1, 5.8]
  const foil = grow({ x: 0, y: 0, w, h }, -edge)
  return (
    housing(0, 0, w, h, '#4B4E52', 5) +
    outline({ x: 2.4, y: 2.4, w: w - 4.8, h: h - 4.8 }, '#33363A', 0.5, 3.4) +
    // Only the MT6056i has a hollow for the fingers at both sides.
    (small
      ? path(`M0 37.8Q14 76.2 0 114.7ZM${w} 37.8Q${w - 14} 76.2 ${w} 114.7Z`, {
          fill: '#33363A',
          stroke: '#26282B',
          sw: 0.3,
        })
      : '') +
    field(foil, '#404347', 3.4) +
    outline(foil, '#2E3135', 0.4, 3.4) +
    field(grow(a, 0.8), GLASS, 0.6) +
    show(s, a) +
    brand(s, a.y + a.h, TEXT) +
    (large ? rows : rows.toReversed())
      .map((row, i) => {
        const cx = x + i * pitch
        if (large) return signLamp(cx, y, row, '#3B3E42')
        const [name, lit, color] = row
        return (
          led(cx, y, lit, color, { r: 1.4, off: '#6B7074', name }) +
          // The names are above the lamps, on the MT6056i below them.
          label(cx, small ? y + 5.9 : y - 3.3, name, { size: 2.6, color: TEXT, anchor: 'middle' })
        )
      })
      .join('')
  )
}

/** Text that stands upright and reads from top to bottom, centred on a point. */
const beside = (x: number, y: number, text: string, size = 2) =>
  label(x - size * 0.36, y, text, { size, color: TEXT, anchor: 'middle', rotate: 90 })

/** A lamp that is not lit on the dark housing of the boxes. */
const UNLIT = '#A9ADAB'

/** Ethernet socket on its side, 13.8 by 16.1 mm; `gold` is the side of its contacts. */
const lan = (x: number, y: number, link: boolean, gold: 'left' | 'right', dark = false) => {
  const shell = '#33363A'
  const art =
    rj45(0, 0, { w: 16.1, h: 13.8, link, shell }) +
    // The sockets of the cMT-G01 have no lamps of their own.
    (dark ? each(2, (i) => box(0.4 + i * 12.5, 10.6, 2.8, 2.3, { fill: shell })) : '')
  return gold === 'right' ? group(x + 13.8, y, art, 90) : group(x, y + 16.1, art, -90)
}

/** Male D-sub port upright around its centre; the row of five pins is on the side `five`. */
const com = (cx: number, cy: number, five: 'left' | 'right') => {
  const art = dsub(0, 0, 9, { male: true })
  return five === 'right' ? group(cx + 6.25, cy - 15.5, art, 90) : group(cx - 6.25, cy + 15.5, art, -90)
}

interface Supply {
  /** Names of the contacts from top to bottom. */
  marks: string[]
  marksAt: number
  voltsAt: number
  keys: 'left' | 'right'
}

/** Green supply plug, 9.2 by 17.2 mm, with the two coding keys at its side. */
const supply = (x: number, y: number, { marks, marksAt, voltsAt, keys }: Supply) =>
  each(2, (i) =>
    box(keys === 'right' ? x + 8.6 : x - 1.8, y + 4.2 + i * 6.4, 2.4, 2.9, {
      fill: '#2C6B40',
      r: 0.4,
      stroke: '#000000',
      sw: 0.2,
    }),
  ) +
  box(x, y, 9.2, 17.2, { fill: '#2C6B40', r: 0.5, stroke: '#000000', sw: 0.2 }) +
  group(x + 8.7, y + 0.95, terminals(0, 0, 3, { pitch: 5.1, height: 8.2, type: 'plug', color: '#3F8F55' }), 90) +
  marks
    .map((t, i) => label(marksAt, y + 4.4 + i * 5.1, t, { size: t === 'FG' ? 2 : 2.7, color: TEXT, anchor: 'middle' }))
    .join('') +
  beside(voltsAt, y + 8.6, '24VDC', 2.1)

/** cMT-CTRL01: network and card on the left, lamps, switches, serial port and supply on the right. */
const ctrl: Template = ({ w, h, lamps }) => {
  const rows: Row[] = [
    ['CPU RUN', lamps.run, 'green'],
    ['CPU ERR', lamps.error, 'red'],
    ['IO RUN', false, 'green'],
    ['IO ERR', false, 'red'],
  ]
  return (
    railClip(20.6, h - 0.6, 11) +
    // Clip and rear part, set back behind the front.
    box(0, 5.6, w, h - 11.6, { fill: SHADE, r: 0.8, stroke: '#2A2B2A', sw: 0.25 }) +
    housing(2.5, 0.6, w - 3.6, h - 1.2, GRAPHITE, 2) +
    box(8, 0, 36.6, 6.5, { fill: '#7A7B7A', r: 0.8, stroke: '#3B3C3B', sw: 0.25 }) +
    box(8, h - 6.5, 36.6, 6.5, { fill: '#5D5E5D', r: 0.8, stroke: '#3B3C3B', sw: 0.25 }) +
    seam(2.7, 6.5, w - 1.3, 6.5) +
    seam(2.7, h - 6.5, w - 1.3, h - 6.5) +
    path(`M6.5 8V45.6L5.2 47.6V${f(h - 30)}L6.5 ${f(h - 28)}V${f(h - 7)}`, { stroke: '#4A4B4A', sw: 0.3 }) +
    line(47.3, 7, 47.3, h - 7, '#4A4B4A', 0.3) +
    each(
      2,
      (i) => lan(6.7, 12.2 + i * 16.8, lamps.link, 'right') + beside(23.2, 20.4 + i * 16.8, `Ethernet ${i + 1}`),
    ) +
    cardSlot(9.2, 49.8, { w: 26.9, h: 3.9, vertical: true }) +
    beside(15.6, 63.3, 'SD Card') +
    label(35.6, 11.5, 'L.V', { size: 2.2, color: TEXT, anchor: 'end' }) +
    led(38, 10.7, false, 'red', { r: 1.3, off: UNLIT, name: 'L.V' }) +
    ['CPU', 'IO']
      .map(
        (t, i) =>
          box(31.7 + i * 5.1, 14.8, 4.8, 2.2, { stroke: TEXT, sw: 0.15 }) +
          label(34.1 + i * 5.1, 16.6, t, { size: 1.9, color: TEXT, anchor: 'middle' }),
      )
      .join('') +
    rows.map(([name, lit, color], i) => led(32.9 + i * 2.54, 18.5, lit, color, { r: 0.9, off: UNLIT, name })).join('') +
    beside(36.4, 30.2, 'PLC', 1.9) +
    slider(38.3, 27.1, 4, 6.1, lamps.stop ? 1 : 0) +
    beside(45.4, 27, 'RUN', 1.9) +
    beside(45.4, 33.6, 'STOP', 1.9) +
    part(
      'button',
      disc(39, 39.6, 2.6, { fill: '#2B2C2B', stroke: '#8E908E', sw: 0.3 }) + disc(39, 39.6, 1.7, { fill: '#17181A' }),
      'RST',
    ) +
    beside(45.4, 39.8, 'RST', 1.9) +
    com(36.7, 60.8, 'left') +
    beside(45.4, 61, 'COM1 [RS232] COM2/COM3 [RS485]', 1.7) +
    supply(34.2, 84.4, { marks: ['+', '−', '⏚'], marksAt: 46, voltsAt: 29.2, keys: 'left' })
  )
}

/** What is printed differently on the tall boxes, and how their network sockets are turned. */
interface Print {
  names: [usb: string, upper: string, lower: string, com: string]
  gold: 'left' | 'right'
  supply: Supply
}

const LAN = ['', 'LAN 2', 'LAN 1', 'COM'] as Print['names']
const EARTH_FIRST = ['⏚', '−', '+']
const PRINT: Record<string, Print> = {
  'cmt-svr': {
    names: ['USB Host', 'Ethernet 2', 'Ethernet 1', 'COM1 [RS232] COM2/3 [RS485]'],
    gold: 'right',
    supply: { marks: ['FG', '−', '+'], marksAt: 19.8, voltsAt: 22.9, keys: 'right' },
  },
  'cmt-fhd': {
    names: LAN,
    gold: 'left',
    supply: { marks: EARTH_FIRST, marksAt: 20.2, voltsAt: 5.5, keys: 'right' },
  },
}
const PLAIN: Print = {
  names: LAN,
  gold: 'left',
  supply: { marks: EARTH_FIRST, marksAt: 5.5, voltsAt: 21.4, keys: 'right' },
}

/** cMT-SVR, SVRX, FHD and FHDX. Card and HDMI are on the top face, the switches on the lower one. */
const tallBox: Template = ({ w, h, model, lamps }) => {
  const { names, gold, supply: plug } = PRINT[model.id.split('.').at(-1) ?? ''] ?? PLAIN
  const rows: SignedRow[] = [
    ['Communication', false, 'blue', 'network'],
    // The processor lamp follows the answer on the network.
    ['CPU', lamps.link, 'green', 'processor'],
    ['Power', lamps.power, 'orange', 'power'],
  ]
  return (
    // Foot and head of the slide that holds the box on the rail.
    box(6.2, h - 6.4, 14.6, 6.4, { fill: '#3A3B3A', r: 2.8, stroke: '#1E1F1E', sw: 0.25 }) +
    box(9.4, h - 3.2, 8.2, 1.7, { fill: '#8E908E', r: 0.8 }) +
    box(7, 0, 13, 3, { fill: SHADE, r: 1.2, stroke: '#2A2B2A', sw: 0.25 }) +
    // Cooling plate on the right side of the wider ones.
    (w > 28 ? path(`M27 11.6L${f(w)} 15V112.4L27 115.8Z`, { fill: '#9DA1A4', stroke: '#55585A', sw: 0.25 }) : '') +
    box(0, 2.4, 27, h - 9, { fill: SHADE, r: 1.6, stroke: '#2A2B2A', sw: 0.25 }) +
    housing(4, 1.2, 20.2, h - 5, GRAPHITE, 0.8) +
    box(4.6, 2.3, 19, 5, { fill: '#454645', r: 0.4, stroke: '#8E908E', sw: 0.2 }) +
    label(14.1, 5.8, 'WEINTEK', { size: 2.7, color: TEXT, weight: 700, anchor: 'middle', spacing: 0.3 }) +
    rows
      .map(
        ([name, lit, color, kind], i) =>
          sign(9.8 + i * 5, 11, kind) + led(9.8 + i * 5, 13.4, lit, color, { w: 4.2, h: 1.3, off: UNLIT, name }),
      )
      .join('') +
    box(7.2, 26.8, 15.2, 7.7, { fill: '#C3C8CB', r: 1, stroke: '#000000', sw: 0.2 }) +
    usb(8.3, 27.75, 'a') +
    beside(5.5, 30.7, names[0], 1.7) +
    each(
      2,
      (i) => lan(7.2, 36.4 + i * 17.9, lamps.link, gold) + beside(5.5, 44.4 + i * 17.9, names[i + 1] ?? '', 1.8),
    ) +
    com(13.8, 87.7, 'right') +
    beside(5.5, 87.7, names[3], names[3].length > 3 ? 1.6 : 2) +
    supply(6.9, 105.2, plug)
  )
}

/** cMT-G01: the flat gateway without USB. The diagonal ribs of its sides show at both edges. */
const gateway: Template = ({ w, h, lamps }) => {
  const rows: SignedRow[] = [
    ['LAN 2', lamps.link, 'blue', 'network'],
    ['LAN 1', lamps.link, 'blue', 'network'],
    ['Identification', false, 'green', 'processor'],
    ['Power', lamps.power, 'orange', 'power'],
  ]
  const lampX = (i: number) => 9.6 + i * 2.6
  return (
    box(0, 4.1, w, h - 8.6, { fill: SHADE, r: 0.6, stroke: '#2A2B2A', sw: 0.25 }) +
    each(2, (side) => each(6, (i) => box(side * (w - 1.2), 42.4 + i * 7.8, 1.2, 3, { fill: '#8E908E', r: 0.3 }))) +
    housing(1.2, 1.2, w - 2.4, h - 2.4, GRAPHITE, 1.6) +
    box(3.1, 0.6, w - 5.2, h - 1.2, { fill: '#707170', r: 0.8, stroke: '#3B3C3B', sw: 0.25 }) +
    box(5.5, 0, 16.4, 6.4, { fill: '#7E7F7E', r: 0.6, stroke: '#3B3C3B', sw: 0.25 }) +
    box(5.5, h - 6.4, 16.4, 6.4, { fill: '#5D5E5D', r: 0.6, stroke: '#3B3C3B', sw: 0.25 }) +
    seam(3.3, 6.4, w - 2.3, 6.4) +
    seam(3.3, h - 6.4, w - 2.3, h - 6.4) +
    each(2, (i) => label(lampX(i), 8.9, String(2 - i), { size: 2, color: TEXT, anchor: 'middle' })) +
    rows
      .map(
        ([name, lit, color, kind], i) =>
          sign(lampX(i), 10.7, kind, 0.8) + led(lampX(i), 13.1, lit, color, { r: 1.05, off: UNLIT, name }),
      )
      .join('') +
    each(2, (i) => lan(6.8, 16.2 + i * 18.2, false, 'left', true) + beside(22.6, 24.3 + i * 18.2, `LAN${2 - i}`)) +
    com(13.3, 67.4, 'right') +
    beside(21.4, 67.4, 'COM') +
    supply(6.7, 84.6, { marks: EARTH_FIRST, marksAt: 5, voltsAt: 21.4, keys: 'right' })
  )
}

const headless: Template = (s) => (s.h < 120 ? gateway(s) : tallBox(s))

export const weintek: Record<string, Template> = {
  'weintek-cmt-x': cmtX,
  'weintek-cmt-x-codesys': cmtX,
  'weintek-cmt-ctrl': ctrl,
  'weintek-cmt': cmt,
  'weintek-cmt-headless': headless,
  'weintek-ip': ip,
  'weintek-ie': ie,
  'weintek-xe': xe,
  'weintek-emt': emt,
  'weintek-mt8000-i': iSeries,
}
