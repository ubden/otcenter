import {
  box,
  disc,
  each,
  group,
  housing,
  label,
  lcd,
  led,
  line,
  path,
  recess,
  type Scene,
  type Style,
  screen,
  type Template,
} from './kit.ts'

const GLASS = '#0E1012'
const SILVER = '#C3C8CB'
const PRINT = '#30363A'
const WHITE = '#F1F3F4'
const BLUE = '#1E87C8'
const KEY_BLUE = '#2C6DB2'
const KEY_GREEN = '#2E9A52'
const KEY_RED = '#C5352F'
const KEY_PALE = '#E4E7E8'
const KEY_GREY = '#8A9298'

interface Area {
  x: number
  y: number
  w: number
  h: number
}
/** Left, right, top and bottom edge in percent of the front. */
type Pct = readonly [number, number, number, number]
type Point = readonly [number, number]

const f = (v: number) => v.toFixed(2)
const area = ({ w, h }: Scene, [x1, x2, y1, y2]: Pct): Area => ({
  x: (w * x1) / 100,
  y: (h * y1) / 100,
  w: (w * (x2 - x1)) / 100,
  h: (h * (y2 - y1)) / 100,
})
const grow = (a: Area, x: number, y = x): Area => ({ x: a.x - x, y: a.y - y, w: a.w + 2 * x, h: a.h + 2 * y })
const field = (a: Area, fill: string, r = 1) => box(a.x, a.y, a.w, a.h, { fill, r })
const outline = (a: Area, stroke: string, sw = 0.4, r = 1, opacity?: number) =>
  box(a.x, a.y, a.w, a.h, { stroke, sw, r, opacity })
const polygon = (points: Point[], s: Style) => path(`M${points.map(([x, y]) => `${f(x)} ${f(y)}`).join('L')}Z`, s)

/** Even cells of an area, row by row. */
const cells = (a: Area, columns: number, rows: number, gx: number, gy = gx): Area[] => {
  const w = (a.w - gx * (columns - 1)) / columns
  const h = (a.h - gy * (rows - 1)) / rows
  return Array.from({ length: columns * rows }, (_, i) => ({
    x: a.x + (i % columns) * (w + gx),
    y: a.y + Math.floor(i / columns) * (h + gy),
    w,
    h,
  }))
}

/** Visible picture in its true size around a centre given in percent. */
function picture({ w, h, model }: Scene, [cx, cy]: Point = [50, 50]): Area {
  const inches = model.screen?.inches ?? 7
  const { px_width: across, px_height: down } = model.screen ?? {}
  // Without a pixel count only the 7 inch glass is taken as wide.
  const ratio = across && down ? across / down : inches === 7 ? 5 / 3 : 4 / 3
  // The pixels of the wide 7 inch glass are not square: it measures 154.1 by 85.9 mm.
  const wide7 = inches === 7 && ratio > 1.5
  const ph = wide7 ? 85.9 : (inches * 25.4) / Math.hypot(ratio, 1)
  const pw = wide7 ? 154.1 : ph * ratio
  const k = Math.min(1, (w * 0.94) / pw, (h * 0.88) / ph)
  return { x: (w * cx) / 100 - (pw * k) / 2, y: (h * cy) / 100 - (ph * k) / 2, w: pw * k, h: ph * k }
}

/** Black glass with the picture. The thin line keeps the edge of a dark screen visible. */
const display = (s: Scene, a: Area, rim = 2.5, o: { mono?: boolean; accent?: string } = {}) =>
  field(grow(a, rim), GLASS, 1) +
  outline(grow(a, rim), '#000000', 0.3, 1, 0.6) +
  outline(grow(a, 0.5), '#3A4146', 0.4, 0.3) +
  screen(a.x, a.y, a.w, a.h, s.lamps.power, o)

/** Room for the maker's name: about 12 percent of the front, within limits. */
const nameWidth = (w: number) => Math.max(15, Math.min(27, w * 0.115))

/** Maker's name as plain text, `y` is the middle of the line. */
const brand = (x: number, y: number, width: number, color = '#D5DADD', anchor: 'start' | 'middle' = 'start') => {
  const size = width / 3.8
  return label(x, y + size * 0.36, 'DELTA', { size, color, anchor, weight: 700, spacing: size * 0.1 })
}

/** The four mitred sides of a frame that slopes from `outer` down to `inner`. */
function bevel(outer: Area, inner: Area, depth = 1) {
  const [x1, y1, x2, y2] = [outer.x, outer.y, outer.x + outer.w, outer.y + outer.h]
  const [u1, v1, u2, v2] = [inner.x, inner.y, inner.x + inner.w, inner.y + inner.h]
  const side = (points: Point[], fill: string, opacity: number) => polygon(points, { fill, opacity: opacity * depth })
  return (
    side(
      [
        [x1, y1],
        [x2, y1],
        [u2, v1],
        [u1, v1],
      ],
      '#000000',
      0.3,
    ) +
    side(
      [
        [x1, y1],
        [u1, v1],
        [u1, v2],
        [x1, y2],
      ],
      '#000000',
      0.18,
    ) +
    side(
      [
        [x2, y1],
        [u2, v1],
        [u2, v2],
        [x2, y2],
      ],
      '#FFFFFF',
      0.06,
    ) +
    side(
      [
        [x1, y2],
        [x2, y2],
        [u2, v2],
        [u1, v2],
      ],
      '#FFFFFF',
      0.13,
    )
  )
}

/** Fine grooves across a frame. */
function ribs(a: Area, pitch = 2.2) {
  const count = Math.max(1, Math.floor(a.h / pitch))
  const step = a.h / count
  const rows = (dy: number) =>
    Array.from({ length: count }, (_, i) => `M${f(a.x)} ${f(a.y + (i + 0.5) * step + dy)}h${f(a.w)}`).join('')
  return (
    path(rows(0), { stroke: '#000000', sw: step * 0.4, opacity: 0.42 }) +
    path(rows(step * 0.32), { stroke: '#FFFFFF', sw: step * 0.14, opacity: 0.2 })
  )
}

/**
 * Lamps of the touch panels. The operation lamp blinks with the data traffic,
 * which OTCenter does not see, so it stays dark.
 */
const panelLamps = (s: Scene, names: string[], at: number[], y: number, off = '#4A5258') =>
  names
    .map((name, i) => {
      const x = (s.w * (at[i] ?? (at[0] ?? 80) + i * 4)) / 100
      const cy = (s.h * y) / 100
      if (name === 'power') return led(x, cy, s.lamps.power, 'green', { w: 3.4, h: 1.5, off })
      if (name === 'alarm') return led(x, cy, s.lamps.error, 'red', { w: 3.4, h: 1.5, off })
      return led(x, cy, false, 'blue', { w: 3.4, h: 1.5, off })
    })
    .join('')

// ---------------------------------------------------------------- keys

const ARROWS: Record<string, number> = { up: 0, right: 90, down: 180, left: 270 }

/** What stands on a key: an arrow, the return sign or a word. */
function keyMark(cx: number, cy: number, d: number, name: string, color: string, max: number) {
  if (name in ARROWS) {
    const r = d * 0.2
    return group(cx, cy, path(`M0 ${f(-r)}L${f(r)} ${f(r * 0.8)}H${f(-r)}Z`, { fill: color }), ARROWS[name])
  }
  if (name === 'return') {
    const r = d * 0.2
    return group(
      cx,
      cy,
      path(`M${f(r)} ${f(-r)}V${f(r * 0.35)}H${f(-r * 0.5)}`, { stroke: color, sw: d * 0.07 }) +
        path(`M${f(-r * 1.15)} ${f(r * 0.35)}l${f(r * 0.8)} ${f(-r * 0.6)}v${f(r * 1.2)}Z`, { fill: color }),
    )
  }
  // Bold capitals are about 0.72 of their size wide.
  const size = name.length === 1 ? d * 0.5 : Math.min(d * 0.36, 5, max / (name.length * 0.74))
  return label(cx, cy + size * 0.36, name, { size, color, anchor: 'middle', weight: 700 })
}

/** Raised rubber or foil key with rounded corners. */
function key(a: Area, name: string, fill = KEY_PALE, color = fill === KEY_PALE ? PRINT : WHITE) {
  const d = Math.min(a.w, a.h)
  const r = d * 0.2
  return (
    box(a.x + 0.2, a.y + 0.55, a.w, a.h, { fill: '#000000', r, opacity: 0.35 }) +
    box(a.x, a.y, a.w, a.h, { fill, r, stroke: '#14181A', sw: 0.25 }) +
    box(a.x + r * 0.6, a.y + 0.45, a.w - r * 1.2, a.h * 0.2, { fill: '#FFFFFF', r: a.h * 0.1, opacity: 0.2 }) +
    keyMark(a.x + a.w / 2, a.y + a.h / 2, d, name, color, a.w - 1.6)
  )
}

const keys = (list: Area[], names: string[], fill?: string) =>
  list.map((a, i) => (names[i] ? key(a, names[i], fill) : '')).join('')

// ---------------------------------------------------------------- DOP-100

const CHARCOAL = '#3A3D40'

/** Common body of the DOP-100 fronts: charcoal with a fine light line at the outer edge. */
const slate = ({ w, h }: Scene, fill = CHARCOAL, edge = 0.5) =>
  housing(0, 0, w, h, fill, 3) + outline({ x: 1.3, y: 1.3, w: w - 2.6, h: h - 2.6 }, SILVER, 0.35, 2.2, edge)

/** A silver line around the screen. The maker's name stands in a gap at the upper left. */
function framed(s: Scene, inset: Pct, name: string | false = 'DELTA', color = SILVER) {
  const a = area(s, inset)
  const [right, bottom] = [a.x + a.w, a.y + a.h]
  const r = 2
  const width = nameWidth(s.w)
  const from = a.x + a.w * 0.06
  const gap = name ? `M${f(from + width + 6)} ${f(a.y)}` : `M${f(a.x + r)} ${f(a.y)}`
  const close = `V${f(a.y + r)}Q${f(a.x)} ${f(a.y)} ${f(a.x + r)} ${f(a.y)}`
  return (
    slate(s) +
    field(a, '#313437', r) +
    display(s, picture(s), 2.8) +
    path(
      `${gap}H${f(right - r)}Q${f(right)} ${f(a.y)} ${f(right)} ${f(a.y + r)}V${f(bottom - r)}Q${f(right)} ${f(bottom)} ${f(right - r)} ${f(bottom)}H${f(a.x + r)}Q${f(a.x)} ${f(bottom)} ${f(a.x)} ${f(bottom - r)}${close}${name ? `H${f(from)}` : ''}`,
      { stroke: color, sw: Math.max(0.8, s.w * 0.0042) },
    ) +
    (name ? brand(from + 3, a.y, width) : '')
  )
}

/** Flat foil with a thin line close to the edge. `logo` is where the name starts, or its centre with `middle`. */
function thinFrame(s: Scene, inset: Pct, centre: Point, logo: Point, o: { middle?: boolean; cheeks?: number } = {}) {
  const a = area(s, inset)
  const { w, h } = s
  return (
    slate(s, '#34373A', o.cheeks ? 0 : 0.35) +
    (o.cheeks
      ? each(2, (i) => {
          const x = i ? w - o.cheeks! : 0.4
          return (
            box(x, 2, o.cheeks! - 0.4, h - 4, { fill: '#5A5F63', r: 1 }) +
            line(i ? x : o.cheeks!, 1, i ? x : o.cheeks!, h - 1, '#0B0F12', 0.5, 0.7)
          )
        })
      : '') +
    field(a, '#292C2F', 1.6) +
    outline(a, '#9BA2A6', 0.5, 1.6) +
    display(s, picture(s, centre), 2) +
    brand((w * logo[0]) / 100, (h * logo[1]) / 100, nameWidth(w), '#D5DADD', o.middle ? 'middle' : 'start')
  )
}

/** Plain front with one coloured line above the screen. */
function topLine(s: Scene, centre: Point, o: { y: number; sw: number; color: string; logo: Point }) {
  const { w, h } = s
  const a = picture(s, centre)
  const y = (h * o.y) / 100
  return (
    slate(s, '#2D3033') +
    display(s, a, 2) +
    box(a.x - 2, y - o.sw / 2, a.w + 4, o.sw, { fill: o.color }) +
    brand((w * o.logo[0]) / 100, (h * o.logo[1]) / 100, nameWidth(w))
  )
}

const dop103: Template = (s) => {
  const bezel = s.param<string>('bezel', 'thin_frame')
  if (bezel === 'framed') return framed(s, [9.5, 90.5, 11.5, 88.5], 'DELTA', '#EDF0F1')
  if (bezel === 'top_line') return topLine(s, [50, 51], { y: 19, sw: 1.3, color: BLUE, logo: [13, 11.4] })
  return thinFrame(s, [7, 93, 5, 95], [50, 50.5], [14.5, 13.6], { cheeks: 4 })
}

const dop107: Template = (s) => {
  const bezel = s.param<string>('bezel', 'framed')
  if (bezel === 'top_line') return topLine(s, [50, 50], { y: 14.4, sw: 2, color: '#8D969B', logo: [11, 8.6] })
  if (bezel === 'thin_frame') {
    return s.param<string>('logo', 'top_left') === 'bottom_center'
      ? thinFrame(s, [3.5, 96.5, 4, 96], [50, 46.6], [50, 90.6], { middle: true })
      : thinFrame(s, [4, 96, 5, 95], [50, 51], [11, 11.4])
  }
  // The 8 inch front is almost filled by its screen, so the line moves outwards.
  return framed(s, s.w > 220 ? [7, 93, 8, 92] : [7.5, 92.5, 13, 87])
}

const dop110: Template = (s) => {
  if (s.param<string>('bezel', 'framed') === 'thin_frame') return thinFrame(s, [3, 97, 4, 96], [50, 51], [9, 9.6])
  return framed(s, s.w > 290 ? [8, 92, 8, 92] : [5, 95, 10.5, 89.5])
}

/** The 12 and 15 inch fronts: a narrow flat frame with its line 3 percent inside the edge. */
const dop112: Template = (s) => {
  const { w, h } = s
  const a = picture(s, [50, 50])
  const edge = grow({ x: 0, y: 0, w, h }, -w * 0.03)
  return (
    slate(s, '#404346', 0.3) +
    field(edge, '#2C2F32', 2) +
    outline(edge, SILVER, 0.8, 2) +
    display(s, a, 3.4) +
    brand(a.x, (edge.y + a.y - 3.4) / 2, 26)
  )
}

const dop100l: Template = (s) => framed(s, [7.5, 92.5, 13, 87], false, '#8D969B')

const dop300s: Template = (s) => {
  const { w, h } = s
  const a = picture(s, w > 250 ? [49.6, 51] : [50, 53])
  const top = a.y - 2.4
  return (
    housing(0, 0, w, h, '#26292C', 4) +
    outline({ x: 1, y: 1, w: w - 2, h: h - 2 }, '#8D969B', 0.3, 3.2, 0.5) +
    field({ x: 2.6, y: 2.6, w: w - 5.2, h: h - 5.2 }, '#141618', 2.4) +
    box(2.6, 2.6, w - 5.2, Math.min(3.4, h * 0.024), { fill: '#4A5156', r: 1.4 }) +
    display(s, a, 1.2, { accent: '#22647F' }) +
    brand(a.x, (top + 6) / 2, w > 250 ? 20 : 17) +
    label(w - 4 - (w - 4 - a.x - a.w) / 2 - 1, a.y, 'DOP-300S', {
      size: Math.min(3, (w - a.x - a.w) * 0.24),
      color: '#8D969B',
      rotate: 90,
    })
  )
}

// ---------------------------------------------------------------- DOP-A, B and W

const dopA: Template = (s) => {
  const { w, h, model } = s
  const a = picture(s, [50, 48])
  const inner = grow(a, 3)
  const slope = grow(inner, w * 0.035)
  const mono = /[BG]STD/.test(model.name)
  // The B in the name stands for the blue one-colour screen.
  const tint = /BSTD/.test(model.name) && s.lamps.power
  const cy = (slope.y + slope.h + h) / 2 - 0.6
  return (
    housing(0, 0, w, h, '#C4C7C9', 7) +
    outline({ x: 2, y: 2, w: w - 4, h: h - 4 }, '#FFFFFF', 0.6, 5.4, 0.45) +
    field(slope, '#6F767B', 2) +
    bevel(slope, inner, 0.9) +
    outline(slope, '#4C5358', 0.4, 2) +
    display(s, a, 3, { mono }) +
    (tint ? box(a.x, a.y, a.w, a.h, { fill: '#1E4FA8', opacity: 0.42 }) : '') +
    brand(slope.x, (slope.y + 1) / 2 + 0.6, nameWidth(w) * 0.9, '#4B5358') +
    (['power', 'operation', 'alarm'] as const)
      .map((name, i) => {
        const x = slope.x + slope.w - 3 - (2 - i) * 8
        const lit = name === 'power' ? s.lamps.power : name === 'alarm' && s.lamps.error
        const color = name === 'power' ? 'green' : name === 'alarm' ? 'red' : 'blue'
        return led(x, cy, lit, color, { r: 1.3, off: '#7D868C' })
      })
      .join('')
  )
}

const BLACK_BODY = '#2A2D30'

/** Upper and lower band are smooth, the strips beside the screen are ribbed. */
function sideRibs(s: Scene, leds: string[]) {
  const { w, h } = s
  const tall = w > 290
  const a = picture(s, [50, 50.5])
  const [top, bottom] = tall ? [h * 0.1, h * 0.91] : [h * 0.16, h * 0.845]
  const strip = a.x - 3.2 - 1.6
  const at = w < 150 ? [82] : tall ? [74, 78, 81.6] : [77]
  return (
    housing(0, 0, w, h, BLACK_BODY, 3) +
    each(2, (i) => ribs({ x: i ? w - 1.6 - strip : 1.6, y: top, w: strip, h: bottom - top })) +
    each(2, (i) => line(1, i ? bottom : top, w - 1, i ? bottom : top, '#000000', 0.45, 0.6)) +
    line(1, bottom + 0.45, w - 1, bottom + 0.45, '#FFFFFF', 0.3, 0.2) +
    field({ x: a.x - 3.2, y: top, w: a.w + 6.4, h: bottom - top }, '#1F2224', 0.6) +
    display(s, a, 2.4) +
    brand((w * 10.5) / 100, tall ? h * 0.055 : h * 0.095, nameWidth(w)) +
    panelLamps(s, leds, at, tall ? 95 : 92.4)
  )
}

/** The whole frame is ribbed; the name stands on a small smooth plate. */
function fullRibs(s: Scene, leds: string[]) {
  const { w, h } = s
  const a = picture(s, [50.3, 50])
  const plate = { x: w * 0.142, y: h * 0.09, w: nameWidth(w) + 7, h: h * 0.072 }
  const lampAt = [64, 68.4, 72.4]
  const lamps = {
    x: w * 0.615,
    y: h * 0.845,
    w: ((leds.length - 1) * 4.3 * w) / 100 + w * 0.05,
    h: h * 0.045,
  }
  const slope = grow(a, 7)
  return (
    housing(0, 0, w, h, '#303336', 3) +
    ribs({ x: 1.4, y: 2, w: w - 2.8, h: h - 4.4 }, 2.6) +
    field(slope, '#303336', 1.6) +
    bevel(slope, grow(a, 2.8), 1.3) +
    outline(slope, '#0B0F12', 0.4, 1.6, 0.8) +
    display(s, a, 2.8) +
    field(plate, '#303336', 1) +
    outline(plate, '#0B0F12', 0.3, 1, 0.6) +
    brand(plate.x + 3.5, plate.y + plate.h / 2, nameWidth(w)) +
    field(lamps, '#1B1D1F', 1) +
    panelLamps(s, leds, lampAt, 86.8)
  )
}

const plainB = (s: Scene, leds: string[]) => {
  const { w, h } = s
  const a = picture(s, [50, 49])
  const slope = grow(a, 6.5)
  return (
    housing(0, 0, w, h, BLACK_BODY, 3) +
    outline({ x: 2, y: 2, w: w - 4, h: h - 4 }, '#FFFFFF', 0.4, 2, 0.16) +
    field(slope, '#24272A', 1.4) +
    bevel(slope, grow(a, 2.6), 1) +
    display(s, a, 2.6) +
    brand(slope.x, (slope.y + 1) / 2 + 0.4, nameWidth(w)) +
    panelLamps(s, leds, [100 - ((slope.x + 4) / w) * 100], ((slope.y + slope.h + h) / 2 / h) * 100 - 0.4)
  )
}

/** Silver front with a row of round keys: DOP-B07S401K. */
function silverKeys(s: Scene, leds: string[]) {
  const { w, h, param } = s
  const names = param<string[]>('keys', [])
  const a = picture(s, [50, 42.6])
  const strip = { x: a.x - 1, y: h * 0.765, w: a.w + 2, h: h * 0.145 }
  const step = (strip.w - 6) / Math.max(names.length, 1)
  const r = Math.min(step, strip.h) * 0.4
  const cy = strip.y + strip.h / 2
  const wing = (k: 1 | -1) => {
    const x = (v: number) => (k === 1 ? v : w - v)
    return (
      polygon(
        [
          [x(0.7), 2.6],
          [x(w * 0.055), h * 0.07],
          [x(w * 0.085), h * 0.2],
          [x(w * 0.085), h * 0.8],
          [x(w * 0.055), h * 0.93],
          [x(0.7), h - 3],
        ],
        { fill: k === 1 ? '#9DA4A8' : '#8F969B', stroke: '#5E666B', sw: 0.35 },
      ) + line(x(w * 0.085) + 0.5, h * 0.2, x(w * 0.085) + 0.5, h * 0.8, '#FFFFFF', 0.4, 0.4)
    )
  }
  return (
    housing(0, 0, w, h, '#C6CACC', 5) +
    wing(1) +
    wing(-1) +
    field(grow(a, 4.6), '#4A5055', 2) +
    display(s, a, 3) +
    brand(a.x, (a.y - 4.6) / 2 + 0.6, nameWidth(w), '#4B5358') +
    panelLamps(s, leds, [81, 84.6], 73.4, '#6E777D') +
    box(strip.x, strip.y, strip.w, strip.h, { fill: '#5B6267', r: strip.h / 2, stroke: '#33393D', sw: 0.4 }) +
    box(strip.x + strip.h / 2, strip.y + 0.8, strip.w - strip.h, 0.6, { fill: '#000000', r: 0.3, opacity: 0.3 }) +
    names
      .map((name, i) => {
        const cx = strip.x + 3 + step * (i + 0.5)
        const text = name === 'ENTER' ? 'return' : name === 'LEFT' || name === 'RIGHT' ? name.toLowerCase() : name
        return (
          disc(cx + 0.2, cy + 0.6, r, { fill: '#000000', opacity: 0.35 }) +
          disc(cx, cy, r, { fill: '#E6E9EA', stroke: '#33393D', sw: 0.3 }) +
          disc(cx, cy, r * 0.84, { stroke: '#FFFFFF', sw: 0.4, opacity: 0.7 }) +
          keyMark(cx, cy, r * 1.7, text, PRINT, r * 1.5)
        )
      })
      .join('')
  )
}

const dopB: Template = (s) => {
  const leds = s.param<string[]>('leds', ['power'])
  const bezel = s.param<string>('bezel', 'plain')
  if (bezel === 'side_ribs') return sideRibs(s, leds)
  if (bezel === 'ribs') return fullRibs(s, leds)
  if (bezel === 'silver_keys') return silverKeys(s, leds)
  return plainB(s, leds)
}

/** Oval field of small holes in front of a speaker. */
const speaker = (cx: number, cy: number, w: number, h: number) => {
  const columns = Math.floor(w / 2.6)
  return (
    box(cx - w / 2, cy - h / 2, w, h, { fill: '#212426', r: h / 2, stroke: '#0B0F12', sw: 0.35 }) +
    each(3, (row) =>
      each(columns - (row === 1 ? 1 : 3), (i) =>
        disc(cx + (i - (columns - (row === 1 ? 2 : 4)) / 2) * 2.4, cy + (row - 1) * h * 0.27, h * 0.085, {
          fill: '#050607',
        }),
      ),
    )
  )
}

const dopW: Template = (s) => {
  const { w, h, param } = s
  const loud = param('speakers', false)
  const a = picture(s, loud ? [50, 48] : [50, 50])
  const inner = grow(a, 3)
  const slope = loud ? grow(inner, w * 0.026, h * 0.014) : grow(inner, w * 0.045, h * 0.042)
  const names = ['power', 'operation', 'alarm']
  return (
    housing(0, 0, w, h, '#33373A', 4) +
    outline({ x: 2.2, y: 2.2, w: w - 4.4, h: h - 4.4 }, '#FFFFFF', 0.5, 2.6, 0.18) +
    field(slope, '#33373A', 1.4) +
    bevel(slope, inner, 1.5) +
    outline(slope, '#0B0F12', 0.4, 1.4, 0.7) +
    display(s, a, 3) +
    brand(loud ? w * 0.112 : w * 0.082, (slope.y + 1) / 2 + 0.6, loud ? 24 : 26) +
    (loud
      ? each(2, (i) => speaker(w * (i ? 0.84 : 0.16), h * 0.927, w * 0.1, h * 0.03)) +
        panelLamps(s, names, [80.6, 84, 87.4], 96.4)
      : line(2.6, h * 0.947, w - 2.6, h * 0.947, '#0B0F12', 0.45, 0.8) +
        line(2.6, h * 0.947 + 0.5, w - 2.6, h * 0.947 + 0.5, '#FFFFFF', 0.3, 0.2) +
        panelLamps(s, names, [73, 77, 81], 97))
  )
}

// ---------------------------------------------------------------- DOP-107H

/** Outline of the handheld body, `d` inside its outer edge. The right part rises for the stop button. */
function shell(w: number, h: number, d: number) {
  const [left, right, low, high, bottom] = [d, w - d, h * 0.08 + d, d, h - 1.6 - d]
  const r = 25 - d * 0.8
  const [x1, x2, x3] = [w * 0.45, w * 0.55, w - 27]
  const mid = (x1 + x2) / 2
  return (
    `M${f(left)} ${f(low + r)}Q${f(left)} ${f(low)} ${f(left + r)} ${f(low)}H${f(x1)}` +
    `C${f(mid)} ${f(low)} ${f(mid)} ${f(high)} ${f(x2)} ${f(high)}H${f(x3)}` +
    `Q${f(right)} ${f(high)} ${f(right)} ${f(high + 27 - d * 0.6)}V${f(bottom - r)}` +
    `Q${f(right)} ${f(bottom)} ${f(right - r)} ${f(bottom)}H${f(left + r)}Q${f(left)} ${f(bottom)} ${f(left)} ${f(bottom - r)}Z`
  )
}

const stopButton = (cx: number, cy: number, r: number) =>
  disc(cx + 0.5, cy + 1.2, r, { fill: '#000000', opacity: 0.35 }) +
  disc(cx, cy, r, { fill: '#F3C61C', stroke: '#7A5E05', sw: 0.4 }) +
  disc(cx, cy, r * 0.95, { stroke: '#FFFFFF', sw: 0.5, opacity: 0.35 }) +
  disc(cx + 0.4, cy + 1.4, r * 0.71, { fill: '#000000', opacity: 0.35 }) +
  disc(cx, cy, r * 0.7, { fill: '#B51F18', stroke: '#5E0F0A', sw: 0.35 }) +
  disc(cx, cy - 0.4, r * 0.58, { fill: '#D9291F' }) +
  // Turn to release
  each(3, (i) =>
    group(
      cx,
      cy - 0.4,
      path(`M${f(-r * 0.2)} ${f(-r * 0.36)}A${f(r * 0.41)} ${f(r * 0.41)} 0 0 1 ${f(r * 0.17)} ${f(-r * 0.37)}`, {
        stroke: '#FFFFFF',
        sw: 0.8,
        opacity: 0.85,
      }) +
        path(`M${f(r * 0.13)} ${f(-r * 0.48)}L${f(r * 0.33)} ${f(-r * 0.27)}L${f(r * 0.08)} ${f(-r * 0.26)}Z`, {
          fill: '#FFFFFF',
          opacity: 0.85,
        }),
      i * 120,
    ),
  )

const handwheel = (cx: number, cy: number, r: number) =>
  disc(cx + 0.4, cy + 1, r, { fill: '#000000', opacity: 0.35 }) +
  disc(cx, cy, r, { fill: '#D3D7D9', stroke: '#14181A', sw: 0.3 }) +
  each(50, (i) =>
    group(cx, cy, line(0, -r * 0.96, 0, -r * (i % 5 ? 0.89 : 0.83), '#22272A', i % 5 ? 0.25 : 0.45), (i * 360) / 50),
  ) +
  disc(cx, cy, r * 0.79, { fill: '#17191B', stroke: '#000000', sw: 0.3 }) +
  disc(cx, cy, r * 0.68, { fill: '#26292C', stroke: '#4A5156', sw: 0.35 }) +
  disc(cx + r * 0.3, cy - r * 0.3, r * 0.2, { fill: '#0C0E0F', stroke: '#565E63', sw: 0.4 })

const PENDANT_KEYS = [
  ['MENU', 'up', 'ESC'],
  ['left', 'ENTER', 'right'],
  ['PRE.', 'down', 'NEXT'],
  ['AUTO', 'MODE', 'HOME'],
  ['RUN', 'PAUSE', 'STOP'],
].flat()

const dop107h: Template = (s) => {
  const { w, h, lamps, param } = s
  s.shadow = { top: 22, r: 18 }
  const a = picture(s, [41.6, 57])
  const count = Math.max(1, param('function_keys', PENDANT_KEYS.length))
  const pad = area(s, [76.6, 94.4, 31.6, 82])
  const power = { x: w * 0.545, y: h * 0.235 }
  return (
    // Cable, leaving through the lower right corner.
    path(`M${f(w - 24)} ${f(h - 24)}L${f(w - 2.8)} ${f(h - 2.8)}`, { stroke: '#0E1011', sw: 7.6 }) +
    path(`M${f(w - 24)} ${f(h - 24)}L${f(w - 5.4)} ${f(h - 5.4)}`, { stroke: '#3A4044', sw: 10 }) +
    path(shell(w, h, 0.2), { fill: '#24272A', stroke: '#0B0F12', sw: 0.4 }) +
    path(shell(w, h, 0.9), { stroke: '#FFFFFF', sw: 0.4, opacity: 0.2 }) +
    path(shell(w, h, 4), { fill: '#4A4E52', stroke: '#14181A', sw: 0.35 }) +
    path(shell(w, h, 4.7), { stroke: '#FFFFFF', sw: 0.45, opacity: 0.2 }) +
    field(grow(a, 6), '#3B3F43', 2.4) +
    outline(grow(a, 6), '#23272A', 0.4, 2.4) +
    display(s, a, 2.6) +
    brand(a.x - 2, h * 0.225, 25) +
    stopButton(w * 0.67, h * 0.16, h * 0.112) +
    (param('handwheel', false) ? handwheel(w * 0.835, h * 0.175, h * 0.094) : '') +
    led(power.x, power.y, lamps.power, 'green', { r: 1.1 }) +
    path(`M${f(power.x - 1.3)} ${f(power.y - 5.4)}a2 2 0 1 0 2.6 0M${f(power.x)} ${f(power.y - 6.4)}v2.4`, {
      stroke: '#C9CFD2',
      sw: 0.5,
    }) +
    field(grow(pad, 1.6), '#33373A', 2.4) +
    cells(pad, 3, Math.ceil(count / 3), 2.6, 3.4)
      .slice(0, count)
      .map((c, i) => {
        const name = PENDANT_KEYS[i] ?? `F${i + 1}`
        return key(c, name, name === 'ENTER' ? KEY_GREEN : i < 9 ? KEY_BLUE : KEY_GREY)
      })
      .join('')
  )
}

// ---------------------------------------------------------------- TP

/** Character displays show text, the others a picture on green or grey glass. */
const textScreen = (s: Scene, a: Area, o: { green?: boolean; lines?: boolean } = {}) =>
  o.lines
    ? field(grow(a, 3), GLASS, 1.2) +
      lcd(a.x, a.y, a.w, a.h, [s.model.name, '--------'], s.lamps.power, { back: '#A9C93A' })
    : display(s, a, 3, { mono: true }) +
      (o.green && s.lamps.power ? box(a.x, a.y, a.w, a.h, { fill: '#A9C93A', opacity: 0.4 }) : '')

/** Cross of arrows with ESC and ENTER in its corners. */
const cross = (a: Area, fill: string) => {
  const c = cells(a, 3, 3, 1.6, 2)
  return ['', 'up', 'ESC', 'left', '', 'right', '', 'down', 'ENTER']
    .map((name, i) => (name ? key(c[i]!, name, name in ARROWS ? fill : KEY_PALE, PRINT) : ''))
    .join('')
}

/** TP02G and TP04G-AS: light grey, small keys below and yellow arrows on the right. */
function tpSilver(s: Scene) {
  const { w, h, param } = s
  const lines = (s.model.screen?.px_height ?? 32) <= 32
  const [sw, sh] = lines ? [72, 22] : [67, 32]
  const a = { x: w * 0.41 - sw / 2, y: h * (lines ? 0.29 : 0.31) - sh / 2, w: sw, h: sh }
  // Six keys belong to the arrow group; the rest stand in two rows.
  const count = Math.max(0, param('keys', 16) - 6)
  const columns = Math.max(1, Math.ceil(count / 2))
  const names = Array.from({ length: count }, (_, i) => `F${i}`)
  const block = { x: w * 0.09, y: h * 0.62, w: w * 0.52, h: h * 0.28 }
  return (
    housing(0, 0, w, h, '#D5D7D8', 4) +
    outline({ x: 2.4, y: 2.4, w: w - 4.8, h: h - 4.8 }, '#8D969B', 0.35, 2.6) +
    recess(a.x - 5, a.y - 5, a.w + 10, a.h + 10, '#5B6368', 1.6) +
    textScreen(s, a, { green: true, lines }) +
    keys(cells(block, columns, 2, columns > 3 ? 3 : 6, 3.4), names, KEY_GREY) +
    cross({ x: w * 0.655, y: h * 0.46, w: w * 0.285, h: h * 0.44 }, '#F2C52B') +
    brand(w * 0.72, h * 0.13, 19, '#4B5358') +
    label(w * 0.72, h * 0.23, s.model.name, { size: 3.2, color: '#6B7379', max: w * 0.23 })
  )
}

const lampRow = (s: Scene, x: number, y: number) =>
  (
    [
      ['POWER', s.lamps.power, 'green'],
      ['ALARM', s.lamps.error, 'red'],
    ] as const
  )
    .map(
      ([name, lit, color], i) =>
        led(x, y + i * 11, lit, color, { r: 1.4 }) +
        label(x, y + 4.8 + i * 11, name, { size: 2.5, color: '#C3C8CB', anchor: 'middle' }),
    )
    .join('')

const TP_BLACK = '#222527'

/** TP04G-AL: blue function keys and pale control keys below a wide screen. */
function tpBlack(s: Scene) {
  const { w, h, param } = s
  const a = { x: w * 0.54 - 50.9, y: h * 0.32 - 17.6, w: 101.8, h: 35.2 }
  const columns = Math.max(1, Math.ceil(param('keys', 10) / 2))
  const row = (y: number) => cells({ x: w * 0.1, y, w: w * 0.8, h: h * 0.125 }, columns, 1, 6)
  const lower = ['ESC', 'left', 'up', 'down', 'ENTER']
  return (
    housing(0, 0, w, h, TP_BLACK, 4) +
    outline({ x: 2.6, y: 2.6, w: w - 5.2, h: h - 5.2 }, '#8D969B', 0.4, 2.6, 0.8) +
    textScreen(s, a) +
    outline(grow(a, 4.6), '#5E666B', 0.45, 1.6) +
    lampRow(s, w * 0.105, a.y + 7) +
    keys(
      row(h * 0.6),
      Array.from({ length: columns }, (_, i) => `F${i + 1}`),
      KEY_BLUE,
    ) +
    keys(row(h * 0.79), lower, KEY_PALE) +
    brand(a.x - 3, 8.4, 19)
  )
}

/** TP04G-BL, TP08G and TP04P: digits below the screen, control keys on the right. */
function tpNumeric(s: Scene) {
  const { w, h, model, param } = s
  const graphic = (model.screen?.px_height ?? 64) > 64
  const [sw, sh] = graphic ? [85.2, 45.4] : [101.8, 35.2]
  const width = w * 0.64
  const a = { x: w * 0.045 + (width - sw) / 2, y: 14, w: sw, h: sh }
  // 10 digits and 7 control keys; larger types add function keys above the digits.
  const more = Math.max(0, param('keys', 17) - 17)
  const top = a.y + a.h + 8.6
  const rows = cells({ x: w * 0.055, y: top, w: width - w * 0.02, h: h - 8 - top }, 5, more ? 3 : 2, 4.4, 4)
  const digits = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0']
  const upper = rows[0]!
  const pad = { x: w * 0.735, y: a.y, w: w * 0.215, h: h - 8 - a.y }
  const [c0, c1, c2, c3, c4, c5, wide] = cells(pad, 2, 4, 4.4, 4.4) as [Area, Area, Area, Area, Area, Area, Area]
  return (
    housing(0, 0, w, h, TP_BLACK, 4) +
    outline({ x: 2.6, y: 2.6, w: w - 5.2, h: h - 5.2 }, '#8D969B', 0.4, 2.6, 0.8) +
    textScreen(s, a) +
    line(w * 0.71, 8, w * 0.71, h - 8, '#5E666B', 0.4) +
    (more
      ? keys(
          cells({ x: upper.x, y: upper.y, w: width - w * 0.02, h: upper.h }, more, 1, 3.4),
          Array.from({ length: more }, (_, i) => `F${i + 1}`),
          KEY_BLUE,
        )
      : '') +
    keys(rows.slice(more ? 5 : 0), digits, KEY_PALE) +
    key(c0, 'up', KEY_BLUE) +
    key(c1, 'ESC', KEY_RED) +
    key(c2, 'down', KEY_BLUE) +
    key(c3, 'CLR', KEY_RED) +
    key(c4, 'left', KEY_BLUE) +
    key(c5, 'SHIFT', KEY_BLUE) +
    key({ ...wide, w: pad.w }, 'ENTER', KEY_GREEN) +
    brand(w * 0.055, 7.6, 18) +
    label(w * 0.045 + width - 3, 8.6, model.name, { size: 3, color: '#8D969B', anchor: 'end', max: 30 })
  )
}

/** TP70P: touch only, the name stands below the screen. */
function tpTouch(s: Scene) {
  const { w, h } = s
  const a = picture(s, [50, 47])
  return (
    housing(0, 0, w, h, '#2B2E30', 5) +
    outline({ x: 1.6, y: 1.6, w: w - 3.2, h: h - 3.2 }, '#FFFFFF', 0.4, 3.6, 0.2) +
    box(5, 5, w - 10, h - 10, { fill: '#17191B', r: 2.6, stroke: '#4A5156', sw: 0.35 }) +
    display(s, a, 2.4) +
    brand(w / 2, (a.y + a.h + 2.4 + h - 5) / 2, 25, '#D5DADD', 'middle')
  )
}

const tp: Template = (s) => {
  const body = s.param<string>('body', 'black')
  if (body === 'silver') return tpSilver(s)
  if (body === 'touch') return tpTouch(s)
  return body === 'black_numeric' ? tpNumeric(s) : tpBlack(s)
}

export const deltaHmi: Record<string, Template> = {
  'delta-dop-a': dopA,
  'delta-dop-b': dopB,
  'delta-dop-w': dopW,
  'delta-dop-103': dop103,
  'delta-dop-107': dop107,
  'delta-dop-110': dop110,
  'delta-dop-112': dop112,
  'delta-dop-107h': dop107h,
  'delta-dop-100l': dop100l,
  'delta-dop-300s': dop300s,
  'delta-tp': tp,
}
