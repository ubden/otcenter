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
const between = (x1: number, x2: number, y1: number, y2: number): Area => ({ x: x1, y: y1, w: x2 - x1, h: y2 - y1 })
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

/** Ellipse, turned by `angle` degrees. */
const oval = (cx: number, cy: number, rx: number, ry: number, s: Style, angle = 0) =>
  group(cx, cy, path(`M${f(-rx)} 0A${f(rx)} ${f(ry)} 0 1 1 ${f(rx)} 0A${f(rx)} ${f(ry)} 0 1 1 ${f(-rx)} 0Z`, s), angle)

/**
 * Lamps of the touch panels. The operation lamp blinks with the data traffic,
 * which OTCenter does not see, so it stays dark.
 */
const panelLamps = (s: Scene, names: string[], at: number[], y: number, off = '#4A5258') =>
  names
    .map((name, i) => {
      const x = (s.w * (at[i] ?? (at[0] ?? 80) + i * 4)) / 100
      const cy = (s.h * y) / 100
      const shape = { w: 3.4, h: 1.5, off, name: name.toUpperCase() }
      if (name === 'power') return led(x, cy, s.lamps.power, 'green', shape)
      if (name === 'alarm') return led(x, cy, s.lamps.error, 'red', shape)
      return led(x, cy, false, 'blue', shape)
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

/** Plain front with one coloured line above the screen, or two thin ones. */
function topLine(s: Scene, centre: Point, o: { y: number; sw: number; color: string; logo: Point; twin?: boolean }) {
  const { w, h } = s
  const a = picture(s, centre)
  const y = (h * o.y) / 100
  return (
    slate(s, '#2D3033') +
    display(s, a, 2) +
    box(a.x - 2, y - o.sw / 2, a.w + 4, o.sw, { fill: o.color }) +
    (o.twin ? box(a.x - 2, y + o.sw * 1.5, a.w + 4, o.sw, { fill: o.color }) : '') +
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
  // The 107SV keeps the large front, the 107PV has the narrow one.
  if (bezel === 'top_line')
    return s.w > 200
      ? topLine(s, [49.9, 49.9], { y: 19.7, sw: 2, color: '#8D969B', logo: [14, 15] })
      : topLine(s, [50, 50], { y: 14.4, sw: 2, color: '#8D969B', logo: [11, 8.6] })
  if (bezel === 'thin_frame') {
    return s.param<string>('logo', 'top_left') === 'bottom_center'
      ? thinFrame(s, [3.5, 96.5, 4, 96], [50, 46.6], [50, 90.6], { middle: true })
      : thinFrame(s, [4, 96, 5, 95], [50, 51], [11, 11.4])
  }
  // The 8 inch front is almost filled by its screen, so the line moves outwards.
  return framed(s, s.w > 220 ? [7, 93, 8, 92] : [7.5, 92.5, 13, 87])
}

const dop110: Template = (s) => {
  const bezel = s.param<string>('bezel', 'framed')
  if (bezel === 'thin_frame') return thinFrame(s, [3, 97, 4, 96], [50, 51], [9, 9.6])
  if (bezel === 'top_line')
    return topLine(s, [49.8, 49.6], { y: 14.4, sw: 0.7, twin: true, color: '#8D969B', logo: [9, 9.6] })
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

/** The narrow front of the catalogue: a strip between two lines at the top, a flush glass, the series name beside it. */
const dop100l: Template = (s) => {
  const { w, h } = s
  const a = picture(s)
  const large = w > 250
  const glass = large ? { x: 17.2, y: 37.8, w: 236.9, h: 143.4 } : { x: 19.6, y: 27.5, w: 169.2, h: 105.9 }
  const [upper, lower] = large ? [6, 9] : [3.5, 6.7]
  const name = large ? { x: 19.6, y: 29, w: 30 } : { x: 21.9, y: 20, w: 24 }
  return (
    housing(0, 0, w, h, '#1A1C1F', 4) +
    outline({ x: 1, y: 1, w: w - 2, h: h - 2 }, '#8D969B', 0.3, 3.2, 0.5) +
    box(1.4, upper, w - 2.8, lower - upper, { fill: '#1B6FA3' }) +
    field(glass, '#2A3033', 1) +
    outline(glass, '#4A5156', 0.35, 1) +
    display(s, a, 0.8, { accent: '#22647F' }) +
    brand(name.x, name.y, name.w) +
    label(glass.x + glass.w + 3.1, a.y, 'DOP-100L', { size: 4, color: '#8D969B', rotate: 90 })
  )
}

const dop300s: Template = (s) => {
  const { w, h } = s
  const a = picture(s, w > 250 ? [49.6, 51] : [50, 53])
  const glass = grow(a, 5)
  return (
    housing(0, 0, w, h, '#26292C', 4) +
    outline({ x: 1, y: 1, w: w - 2, h: h - 2 }, '#8D969B', 0.3, 3.2, 0.5) +
    field({ x: 2.6, y: 2.6, w: w - 5.2, h: h - 5.2 }, '#141618', 2.4) +
    box(1.4, 2.6, w - 2.8, Math.min(3.4, h * 0.024), { fill: '#1478C8' }) +
    field(glass, '#424B4D', 1) +
    display(s, a, 0.8, { accent: '#22647F' }) +
    brand(glass.x, (glass.y + 6) / 2, w > 250 ? 24 : 18) +
    label(w - 4 - (w - 4 - a.x - a.w) / 2 - 1, a.y, 'DOP-300S', {
      size: Math.min(3, (w - a.x - a.w) * 0.24),
      color: '#8D969B',
      rotate: 90,
    })
  )
}

// ---------------------------------------------------------------- DOP-A, B and W

/** Measures of the DOP-A fronts in the quick start, in millimetres from the upper left corner. */
interface OldFront {
  /** The line around the screen and the keys; on the AS type the edge of its foil. */
  frame: Area
  opening: Area
  lamp: Point
  /** Left end and middle of the maker's name. */
  name: Point
  /** Centre of the column, of the first and of the last key. */
  keys: { x: number; first: number; last: number }
}
const AS57: OldFront = {
  frame: between(13.3, 171.7, 19.6, 125),
  opening: between(25, 145.1, 26.6, 117.5),
  lamp: [11.4, 36.8],
  name: [93.5, 130.4],
  keys: { x: 158, first: 40, last: 103.6 },
}
const A57: OldFront = {
  frame: between(14.7, 169.4, 17.8, 125),
  opening: between(25.2, 145.6, 26, 117),
  lamp: [11.2, 36],
  name: [24.5, 17.2],
  keys: { x: 156.8, first: 35, last: 107.8 },
}
const A80: OldFront = {
  frame: between(22.5, 224, 19.1, 159),
  opening: between(38.7, 197.3, 30, 148.6),
  lamp: [17.5, 32],
  name: [42.5, 18.3],
  keys: { x: 209, first: 37.9, last: 141.1 },
}
const A10: OldFront = {
  frame: between(19.5, 283.8, 19, 203.1),
  opening: between(36.1, 254.4, 30, 192.7),
  lamp: [17.1, 31.3],
  name: [40.8, 17.6],
  keys: { x: 266.7, first: 38, last: 182.3 },
}

/** Silver front with a column of foil keys beside the screen. Only the power lamp is on the front. */
const dopA: Template = (s) => {
  const { w, h, model, param } = s
  const slim = model.name.startsWith('DOP-AS')
  const q = slim ? AS57 : w > 290 ? A10 : w > 240 ? A80 : A57
  const names = param<string[]>('keys', [])
  const step = (q.keys.last - q.keys.first) / Math.max(1, names.length - 1)
  const a = grow(q.opening, -1.2)
  const mono = /[BG]STD/.test(model.name)
  // The B in the name stands for the blue one-colour screen.
  const tint = /BSTD/.test(model.name) && s.lamps.power
  const width = slim ? 19.7 : 22
  const [o, r] = [grow(q.opening, 2.6, 1.6), q.frame]
  const middle = o.x + o.w / 2
  return (
    housing(0, 0, w, h, '#C4C7C9', 7) +
    outline(grow({ x: 0, y: 0, w, h }, -4.6), '#8F979C', 0.5, 4) +
    outline(grow({ x: 0, y: 0, w, h }, -5.2), '#FFFFFF', 0.5, 3.6, 0.5) +
    (slim
      ? field(r, '#D6D9DA', 1) + outline(r, '#8F979C', 0.4, 1)
      : path(
          `M${f(q.name[0] + width + 2)} ${f(r.y)}H${f(r.x + r.w)}V${f(r.y + r.h)}H${f(r.x)}V${f(r.y)}H${f(q.name[0] - 2)}`,
          { stroke: '#6F767B', sw: 0.5 },
        ) +
        // The border of the screen swells at the top and at the bottom.
        path(
          `M${f(o.x)} ${f(o.y)}Q${f(middle)} ${f(o.y - 5.6)} ${f(o.x + o.w)} ${f(o.y)}V${f(o.y + o.h)}Q${f(middle)} ${f(o.y + o.h + 5.6)} ${f(o.x)} ${f(o.y + o.h)}Z`,
          { fill: '#9AA1A6', stroke: '#565E63', sw: 0.4 },
        )) +
    display(s, a, 1.2, { mono }) +
    (tint ? box(a.x, a.y, a.w, a.h, { fill: '#1E4FA8', opacity: 0.42 }) : '') +
    brand(q.name[0], q.name[1], width, '#4B5358', slim ? 'middle' : 'start') +
    // Lamp and word interrupt the line.
    (slim
      ? ''
      : box(q.lamp[0], q.lamp[1] - 1.6, 11.1, 3.2, { fill: '#C4C7C9' }) +
        disc(q.lamp[0], q.lamp[1], 3.2, { fill: '#C4C7C9', stroke: '#6F767B', sw: 0.4 })) +
    led(q.lamp[0], q.lamp[1], s.lamps.power, 'green', { r: slim ? 1 : 1.7, off: '#7D868C', name: 'POWER' }) +
    label(q.lamp[0] + (slim ? 1.8 : 3.8), q.lamp[1] + 0.7, 'POWER', { size: 1.9, color: '#4B5358', weight: 700 }) +
    names
      .map((name, i) => {
        const [x, y] = [q.keys.x, q.keys.first + i * step]
        if (slim) {
          return (
            box(x - 9.3, y - 4.3, 19, 9.5, { fill: '#000000', r: 4.7, opacity: 0.25 }) +
            box(x - 9.5, y - 4.75, 19, 9.5, { fill: '#EDEFF0', r: 4.7, stroke: '#4B5358', sw: 0.4 }) +
            keyMark(x, y, 10, name, PRINT, 14)
          )
        }
        return (
          oval(x + 0.2, y + 0.5, 7.6, 6.2, { fill: '#000000', opacity: 0.28 }, -32) +
          oval(x, y, 7.6, 6.2, { fill: '#DDE0E1', stroke: '#4B5358', sw: 0.4 }, -32) +
          oval(x + 0.5, y + 0.2, 6, 4.9, { fill: '#F1F3F4', stroke: '#9AA1A6', sw: 0.3 }, -32) +
          keyMark(x + 0.4, y, 10.5, name, PRINT, 9)
        )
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

/** The whole frame is ribbed; the name stands on a small smooth plate at the upper left. */
function fullRibs(s: Scene, leds: string[]) {
  const { w, h } = s
  const wide = w > 220
  const a = picture(s, [50, 50])
  const width = nameWidth(w)
  const plate = { x: w * 0.142 - 1.5, y: h * (wide ? 0.095 : 0.153) - 3.6, w: width + 3, h: 7.2 }
  const lampAt = wide ? [75.9, 80.5, 82.7] : leds.length > 1 ? [63.9, 68.7, 71.3] : [71.4]
  const y = wide ? 93 : 88.4
  const last = lampAt[leds.length - 1] ?? lampAt[0]!
  const lamps = {
    x: (w * lampAt[0]!) / 100 - 3,
    y: (h * y) / 100 - 2,
    w: (w * (last - lampAt[0]!)) / 100 + 6,
    h: 4,
  }
  return (
    housing(0, 0, w, h, '#303336', 3) +
    ribs(grow({ x: 0, y: 0, w, h }, -3), 2.2) +
    outline(grow({ x: 0, y: 0, w, h }, -3), '#0B0F12', 0.4, 2, 0.8) +
    field(grow(a, 4), '#303336', 0.6) +
    outline(grow(a, 4), '#0B0F12', 0.4, 0.6, 0.8) +
    display(s, a, 1.6) +
    field(plate, '#303336', 1) +
    brand(plate.x + 1.5, plate.y + plate.h / 2, width) +
    field(lamps, '#1B1D1F', 1) +
    panelLamps(s, leds, lampAt, y)
  )
}

/** Ribbed too, with the name centred below the screen and the lamp beside it: DOP-B05S100 and the 515 types of the B07. */
function centredRibs(s: Scene, leds: string[]) {
  const { w, h } = s
  const small = (s.model.screen?.inches ?? 7) < 6
  const a = picture(s, small ? [50, 50] : [49.9, 47.7])
  const width = nameWidth(w)
  const lamp: Point = small ? [7.5, 34.3] : [93.5, 68.5]
  const [x, y, middle] = [(w * lamp[0]) / 100, (h * lamp[1]) / 100, h * (small ? 0.889 : 0.939)]
  return (
    housing(0, 0, w, h, '#303336', 3.4) +
    ribs(grow({ x: 0, y: 0, w, h }, -4.1), 2) +
    outline(grow({ x: 0, y: 0, w, h }, -4.1), '#0B0F12', 0.4, 2.4, 0.8) +
    field(grow(a, 2.9, 2.6), '#303336', 0.5) +
    outline(grow(a, 2.9, 2.6), '#0B0F12', 0.4, 0.5, 0.8) +
    display(s, a, 1) +
    field({ x: w / 2 - width / 2 - 1.5, y: middle - 3.2, w: width + 3, h: 6.4 }, '#303336', 1) +
    brand(w / 2, middle, width, '#D5DADD', 'middle') +
    field({ x: x - 2.4, y: y - 1.5, w: small ? 14.4 : 4.8, h: 3 }, '#303336', 0.4) +
    panelLamps(s, leds, [lamp[0]], lamp[1]) +
    (small ? label(x + 2.8, y + 0.8, 'POWER', { size: 2.2, color: '#C3C8CB', weight: 700 }) : '')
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
    box(strip.x, strip.y, strip.w, strip.h, { fill: '#5B6267', r: strip.h / 2, stroke: '#33393D', sw: 0.4 }) +
    box(strip.x + strip.h / 2, strip.y + 0.8, strip.w - strip.h, 0.6, { fill: '#000000', r: 0.3, opacity: 0.3 }) +
    panelLamps(s, leds, [75, 78.9, 81], 77, '#6E777D') +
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
  const bezel = s.param<string>('bezel', 'ribs')
  if (bezel === 'side_ribs') return sideRibs(s, leds)
  if (bezel === 'silver_keys') return silverKeys(s, leds)
  return s.param<string>('logo', 'top_left') === 'bottom_center' ? centredRibs(s, leds) : fullRibs(s, leds)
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

/**
 * Outline of the handheld body after the front view of the sheet, `d` inside its outer edge: peak above the stop button,
 * sloping down to the right, sides slightly round, lower edge hollow. The last two numbers of a point say how it moves
 * for 1 mm of `d`.
 */
function shell(w: number, h: number, d: number) {
  const p = (x: number, y: number, dx: number, dy: number) =>
    `${f((x * w) / 257.4 + dx * d)} ${f((y * h) / 170.3 + dy * d)}`
  return (
    `M${p(24.7, 24.7, 0, 1)}L${p(112.6, 24.7, 0, 1)}` +
    `C${p(132, 24.7, 0.75, 1)} ${p(146, 0, 0.75, 1)} ${p(170.8, 0, 0, 1)}` +
    `C${p(175.6, 0, 0, 1)} ${p(180.5, 0.8, -0.31, 0.95)} ${p(185, 2.3, -0.31, 0.95)}L${p(237.7, 19.8, -0.31, 0.95)}` +
    `C${p(246, 22.6, -0.67, 0.83)} ${p(251, 29, -0.92, 0.54)} ${p(252.5, 38.2, -0.98, 0.17)}` +
    `Q${p(261.5, 91, -1, 0)} ${p(254.1, 153.5, -0.99, -0.12)}` +
    `C${p(252.9, 163.5, -0.95, -0.49)} ${p(244, 171.4, -0.21, -1)} ${p(233.7, 170.3, 0.16, -1)}` +
    `Q${p(129, 153.7, 0, -1)} ${p(24.7, 170.3, -0.16, -1)}` +
    `C${p(14.9, 171.4, 0.21, -1)} ${p(5, 164, 0.95, -0.49)} ${p(3.3, 151.8, 0.99, -0.12)}` +
    `Q${p(-3.65, 97, 1, 0)} ${p(4, 41.5, 0.99, 0.14)}` +
    `C${p(5, 31.5, 0.93, 0.5)} ${p(13.5, 24.7, 0.37, 1)} ${p(24.7, 24.7, 0, 1)}Z`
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

/** What the types with a D-sub plug (ZM) have on the corner keys instead. */
const FREE_KEYS: Record<string, string> = { MENU: 'F1', ESC: 'F2', 'PRE.': 'F3', NEXT: 'F4' }

const dop107h: Template = (s) => {
  const { w, h, lamps, param } = s
  // The shadow has the shape of the body, not of a rectangle.
  s.shadow = { top: h, r: 0 }
  const a = picture(s, [41.8, 58.2])
  const count = Math.max(1, param('function_keys', PENDANT_KEYS.length))
  const pad = area(s, [76.6, 94.1, 33.4, 82.6])
  const power = { x: w * 0.535, y: h * 0.26 }
  const free = s.model.name.endsWith('ZM')
  return (
    // Cable, leaving through the lower right corner.
    path(`M${f(w - 24)} ${f(h - 24)}L${f(w - 2.8)} ${f(h - 2.8)}`, { stroke: '#0E1011', sw: 7.6 }) +
    path(`M${f(w - 24)} ${f(h - 24)}L${f(w - 5.4)} ${f(h - 5.4)}`, { stroke: '#3A4044', sw: 10 }) +
    group(0.8, 1.4, path(shell(w, h, 0), { fill: '#000000', opacity: 0.18 })) +
    path(shell(w, h, 0.2), { fill: '#24272A', stroke: '#0B0F12', sw: 0.4 }) +
    path(shell(w, h, 0.9), { stroke: '#FFFFFF', sw: 0.4, opacity: 0.2 }) +
    path(shell(w, h, 4), { fill: '#4A4E52', stroke: '#14181A', sw: 0.35 }) +
    path(shell(w, h, 4.7), { stroke: '#FFFFFF', sw: 0.45, opacity: 0.2 }) +
    field(grow(a, 6), '#3B3F43', 2.4) +
    outline(grow(a, 6), '#23272A', 0.4, 2.4) +
    display(s, a, 2.6) +
    brand(a.x - 2, h * 0.25, 25) +
    stopButton(w * 0.664, h * 0.163, h * 0.103) +
    (param('handwheel', false) ? handwheel(w * 0.831, h * 0.193, h * 0.094) : '') +
    led(power.x, power.y, lamps.power, 'green', { r: 1.1, name: 'POWER' }) +
    path(`M${f(power.x - 1.3)} ${f(power.y - 5.4)}a2 2 0 1 0 2.6 0M${f(power.x)} ${f(power.y - 6.4)}v2.4`, {
      stroke: '#C9CFD2',
      sw: 0.5,
    }) +
    field(grow(pad, 1.6), '#33373A', 2.4) +
    cells(pad, 3, Math.ceil(count / 3), 2.6, 3.4)
      .slice(0, count)
      .map((c, i) => {
        const usual = PENDANT_KEYS[i] ?? `F${i + 1}`
        const name = (free && FREE_KEYS[usual]) || usual
        return key(c, name, name === 'ENTER' ? KEY_GREEN : i < 9 ? KEY_BLUE : KEY_GREY)
      })
      .join('')
  )
}

// ---------------------------------------------------------------- TP

/** Character displays show text, the others a picture on green or grey glass. */
const textScreen = (s: Scene, a: Area, o: { rim?: number; green?: boolean; lines?: boolean } = {}) => {
  const rim = o.rim ?? 1.8
  return o.lines
    ? field(grow(a, rim), GLASS, 1.2) +
        lcd(a.x, a.y, a.w, a.h, [s.model.name, '--------'], s.lamps.power, { back: '#A9C93A' })
    : display(s, a, rim, { mono: true }) +
        (o.green && s.lamps.power ? box(a.x, a.y, a.w, a.h, { fill: '#A9C93A', opacity: 0.4 }) : '')
}

const KEY_SKY = '#4E97CF'
const KEY_YELLOW = '#EDB82F'
const TP_BLACK = '#26292B'

/** Body with four mitred sides and a flat field in the middle. */
const tpBody = ({ w, h }: Scene, fill: string, foil = fill) => {
  const inner = between(6, w - 6, 5.8, h - 5.8)
  return (
    housing(0, 0, w, h, fill, 1.6) +
    bevel(between(0.3, w - 0.3, 0.3, h - 0.3), inner, 0.8) +
    field(inner, foil, 0.8) +
    outline(inner, '#0B0F12', 0.35, 0.8, 0.5)
  )
}

/** Key cut in two by a diagonal, with a name in each half. */
function splitKey(a: Area, upper: string, lower: string, fills: [string, string], colors: [string, string]) {
  const { x, y, w, h } = a
  const triangle: Point[] = [
    [x + 0.5, y + 0.5],
    [x + w - 1, y + 0.5],
    [x + 0.5, y + h - 1],
  ]
  return (
    key(a, '', fills[1]) +
    polygon(triangle, { fill: fills[0] }) +
    label(x + 0.9, y + h * 0.36, upper, { size: w * 0.3, color: colors[0], weight: 700 }) +
    label(x + w - 1.1, y + h * 0.87, lower, {
      size: w * (lower.length > 1 ? 0.33 : 0.5),
      color: colors[1],
      weight: 700,
      anchor: 'end',
    })
  )
}

/** The four yellow arrow keys around a centre. Up and down have a second name for turning pages. */
const pointers = (cx: number, cy: number) =>
  [['Up', 'Pg Up'], ['Right'], ['Pg Dn', 'Down'], ['Left']]
    .map((names, i) => {
      const out = i === 1 || i === 2 ? 9.6 : -9.6
      const [dx, dy] = i % 2 ? [out, 0] : [0, out]
      const two = names.length > 1
      return (
        group(
          cx,
          cy,
          path('M0 -17.5L5.9 -8.8V-6.2H-5.9V-8.8Z', { fill: KEY_YELLOW, stroke: '#F7F4EC', sw: 0.5 }),
          i * 90,
        ) +
        names
          .map((name, k) =>
            label(cx + dx, cy + dy + (two ? k * 2.5 - 0.5 : 0.8), name, {
              size: two ? 2 : 2.3,
              color: '#5A5140',
              weight: 600,
              anchor: 'middle',
            }),
          )
          .join('') +
        (two ? line(cx - 2.4, cy + dy, cx + 2.4, cy + dy, '#5A5140', 0.2) : '')
      )
    })
    .join('')

/** TP02G-AS1 and TP04G-AS2, in millimetres after their sheets: a dark band behind the display, yellow arrows beside it. */
function tpSilver(s: Scene) {
  const { w, h } = s
  const lines = (s.model.screen?.px_height ?? 32) <= 32
  const a = lines ? { x: 29.5, y: 30.8, w: 72, h: 22 } : { x: 32, y: 32.4, w: 67, h: 32 }
  const dark = lines ? '#6D7877' : '#54626A'
  const lamps = [
    ['ALARM', s.lamps.error, 'red'],
    ['RS-232', false, 'yellow'],
    ['RS-485', false, 'green'],
  ] as const
  const small = (x: number, y: number): Area => ({ x, y, w: 11, h: 11 })
  const round = (x: number, y: number, rx: number, name: string, fill: string) =>
    oval(x + 0.2, y + 0.5, rx, 4.6, { fill: '#000000', opacity: 0.3 }) +
    oval(x, y, rx, 4.6, { fill, stroke: '#F7F4EC', sw: 0.45 }) +
    keyMark(x, y, 9.5, name, name === 'Shift' ? KEY_YELLOW : WHITE, rx * 1.7)
  return (
    tpBody(s, '#CFCBC4') +
    field(lines ? between(6, w - 6, 29, 54.3) : between(6, w - 6, 28.5, 68.3), dark, 0) +
    textScreen(s, a, { rim: 1, green: true, lines }) +
    brand(17.4, lines ? 16.4 : 15.4, 20, '#5A6064') +
    label(17.4, lines ? 24.6 : 23.6, lines ? 'TP02' : 'TP04', { size: 5, color: '#6F7579', spacing: 1.6 }) +
    lamps
      .map(
        ([name, lit, color], i) =>
          led(115, 13.8 + i * 6, lit, color, { r: 1.3, off: '#F2F0EC', name }) +
          label(118.4, 14.6 + i * 6, name, { size: 2.4, color: '#5A6064' }),
      )
      .join('') +
    (lines
      ? key({ x: 9.5, y: 59.4, w: 11, h: 11 }, 'Esc', KEY_RED) +
        each(5, (i) =>
          splitKey(small(24.8 + i * 15.3, 59.4), `F${i}`, `${i}`, [KEY_YELLOW, dark], ['#5A5140', KEY_YELLOW]),
        ) +
        each(5, (i) =>
          splitKey(small(15 + i * 15.3, 74.7), `F${i + 5}`, `${i + 5}`, [KEY_YELLOW, dark], ['#5A5140', KEY_YELLOW]),
        ) +
        key({ x: 91.5, y: 74.7, w: 11, h: 11 }, 'Enter', KEY_GREEN) +
        pointers(120.2, h * 0.748)
      : round(18.4, 59.8, 6, 'Esc', KEY_RED) +
        round(18.4, 80.6, 6, 'Shift', dark) +
        each(5, (i) =>
          splitKey(
            { x: 30 + i * 14.85, y: 76.1, w: 11.6, h: 9.2 },
            `F${i}`,
            `F${i + 5}`,
            ['#D9DADA', dark],
            ['#4B5358', KEY_YELLOW],
          ),
        ) +
        round(116.8, 80.6, 11.9, 'Enter', KEY_GREEN) +
        pointers(119.9, 48.4))
  )
}

/** The two lamps at the left of the display, each with its name below. */
const lampRow = (s: Scene, x: number, y: number, step: number) =>
  (
    [
      ['POWER', s.lamps.power, 'green'],
      ['ALARM', s.lamps.error, 'red'],
    ] as const
  )
    .map(
      ([name, lit, color], i) =>
        led(x, y + i * step, lit, color, { w: 3, h: 2, name }) +
        label(x, y + 4.3 + i * step, name, { size: 2.3, color: '#C3C8CB', anchor: 'middle' }),
    )
    .join('')

/** TP04G-AL: function keys and a row of control keys below a wide screen. */
function tpBlack(s: Scene) {
  const row = (y: number) => cells(between(30.5, 133.1, y, y + 12.2), 5, 1, 2.1)
  const lower = ['ESC', 'down', 'up', 'left', 'ENT']
  const fills = [KEY_RED, KEY_SKY, KEY_SKY, KEY_SKY, KEY_GREEN]
  return (
    tpBody(s, TP_BLACK) +
    outline(grow({ x: 0, y: 0, w: s.w, h: s.h }, -9), '#8D969B', 0.3, 0.8, 0.5) +
    textScreen(s, { x: 31.2, y: 21.7, w: 101.8, h: 35.2 }, { green: true }) +
    lampRow(s, 20.4, 23, 9.6) +
    keys(row(65.2), ['F1', 'F2', 'F3', 'F4', 'F5'], KEY_PALE) +
    row(81.5)
      .map((a, i) => key(a, lower[i]!, fills[i]))
      .join('') +
    brand(31.2, 15.6, 20)
  )
}

/** TP04G-BL and TP04P: two rows of digits below the screen, the control keys on the right. */
function tpNumeric(s: Scene) {
  const digits = Array.from({ length: 10 }, (_, i) => String(i))
  const [left, right] = [135, 149.4]
  const at = (x: number, y: number, h = 12.4): Area => ({ x, y, w: 12.6, h })
  return (
    tpBody(s, TP_BLACK) +
    textScreen(s, { x: 26.1, y: 22, w: 101.8, h: 35.2 }, { green: true }) +
    lampRow(s, 16.6, 25, 8.4) +
    keys(cells(between(26, 128, 64, 92.4), 5, 2, 2, 3.4), digits, KEY_PALE) +
    key(at(left, 22), 'F', KEY_PALE) +
    key(at(right, 22), 'ESC', KEY_RED) +
    key(at(left, 45), 'left', KEY_SKY) +
    key(at(right, 45), 'right', KEY_SKY) +
    key(at(left, 63.4), 'up', KEY_SKY) +
    key(at(left, 80), 'down', KEY_SKY) +
    key(at(right, 63.4, 29), 'ENT', KEY_GREEN) +
    brand(26.1, 15.4, 20)
  )
}

/** TP08G: function keys with a field for their names, and a block of 19 keys on the right. */
function tpGraphic(s: Scene) {
  const [xs, ys] = [
    [128.5, 143.8, 158.7, 174],
    [22, 39.3, 57, 74.2, 91.6],
  ]
  const at = (column: number, row: number, h = 13.4): Area => ({ x: xs[column]!, y: ys[row]!, w: 13.4, h })
  const split = (i: number, letter: string, digit: string) =>
    splitKey(at(i % 3, 1 + Math.floor(i / 3)), letter, digit, [KEY_PALE, '#B9C0C5'], [PRINT, PRINT])
  return (
    tpBody(s, TP_BLACK) +
    outline(between(12, s.w - 11, 10.5, s.h - 12), '#8D969B', 0.3, 0.6, 0.5) +
    textScreen(s, { x: 32.6, y: 26, w: 85.2, h: 45.4 }, { rim: 3.4, green: true }) +
    lampRow(s, 19.2, 25.9, 8.9) +
    each(5, (i) => {
      const x = 32.6 + i * 17.7
      return (
        key({ x, y: 81.4, w: 14.4, h: 13.4 }, `F${i + 1}`, KEY_SKY) + box(x, 97, 14.4, 7.8, { fill: '#0E1012', r: 0.6 })
      )
    }) +
    keys([at(0, 0), at(1, 0), at(2, 0)], ['7', '8', '9'], KEY_PALE) +
    [
      ['D', '4'],
      ['E', '5'],
      ['F', '6'],
      ['A', '1'],
      ['B', '2'],
      ['C', '3'],
    ]
      .map(([letter, digit], i) => split(i, letter!, digit!))
      .join('') +
    keys([at(0, 3), at(1, 3), at(2, 3)], ['0', '.', '±'], KEY_PALE) +
    key(at(3, 0), 'ESC', KEY_RED) +
    keys([at(3, 1), at(3, 2)], ['up', 'down'], KEY_PALE) +
    key(at(3, 3, 30.8), 'ENT', KEY_GREEN) +
    keys([at(0, 4), at(1, 4), at(2, 4)], ['SHIFT', 'CLR', 'left'], KEY_SKY) +
    brand(28.3, 16.6, 22)
  )
}

/** TP70P: touch only. The frame is brushed across, a silver line runs around the screen, the name stands below. */
function tpTouch(s: Scene) {
  const { w, h } = s
  const a = picture(s, [49.9, 51.2])
  const width = 21
  return (
    housing(0, 0, w, h, '#3A3E42', 1.6) +
    ribs(grow({ x: 0, y: 0, w, h }, -2), 2.8) +
    outline(grow({ x: 0, y: 0, w, h }, -2), '#0B0F12', 0.4, 1, 0.7) +
    display(s, a, 2.4) +
    outline(grow(a, 3.6), '#E3E6E8', 1.6, 0.4) +
    field({ x: w / 2 - width / 2 - 2, y: h * 0.922 - 3.2, w: width + 4, h: 6.4 }, '#33373B', 1) +
    brand(w / 2, h * 0.922, width, '#E3E6E8', 'middle')
  )
}

const tp: Template = (s) => {
  const body = s.param<string>('body', 'black')
  if (body === 'silver') return tpSilver(s)
  if (body === 'touch') return tpTouch(s)
  if (body === 'black_numeric') return (s.model.screen?.px_height ?? 64) > 64 ? tpGraphic(s) : tpNumeric(s)
  return tpBlack(s)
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
