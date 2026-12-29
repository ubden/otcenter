/**
 * Shelly relays, meters, plugs and wall displays. Outlines, the order of the terminals and
 * the print on the housings are measured from the pictures and wiring diagrams of the maker.
 */
import type { Pin } from '../api/types.ts'
import {
  box,
  cover,
  disc,
  each,
  group,
  label,
  led,
  line,
  part,
  path,
  recess,
  type Scene,
  screen,
  screw,
  seam,
  type Template,
  type TextStyle,
} from './kit.ts'
import { pinTitle } from './pcb.ts'

type Point = [x: number, y: number]

const f = (v: number) => String(Math.round(v * 100) / 100)
const HOLE = '#0A0D0E'

const pinsOf = (s: Scene, row = 0): Pin[] => s.model.pins[row]?.pins ?? []
const contact = (p: Pin | undefined, art: string) => part('pin', art, p ? pinTitle(p) : '')

/** Screw with one slot, as in the older terminal blocks and on the rail devices. */
const slotted = (cx: number, cy: number, r: number, turn = -35, metal = '#B4BBC0') =>
  disc(cx, cy, r + 0.3, { fill: '#000000', opacity: 0.55 }) +
  disc(cx, cy, r, { fill: metal, stroke: '#000000', sw: 0.15 }) +
  group(cx, cy, box(-r * 0.88, -r * 0.16, r * 1.76, r * 0.32, { fill: '#39424A' }), turn)

/** Outline with small round corners. */
function outline(points: Point[], r: number) {
  const corners = points.map(([x, y], i) => {
    const to = ([a, b]: Point): Point => {
      const d = Math.hypot(a - x, b - y)
      const k = Math.min(r, d / 2) / d
      return [x + (a - x) * k, y + (b - y) * k]
    }
    const [from, on] = [to(points.at(i - 1)!), to(points[(i + 1) % points.length]!)]
    return `${f(from[0])} ${f(from[1])}Q${f(x)} ${f(y)} ${f(on[0])} ${f(on[1])}`
  })
  return `M${corners.join('L')}Z`
}

/** A body of any outline with a shadow of the same shape. */
function shaped(s: Scene, d: string, fill: string, edge = '#0B0F12') {
  s.shadow = { top: s.h, r: 0 }
  return group(0.8, 1.4, path(d, { fill: '#000000', opacity: 0.18 })) + path(d, { fill, stroke: edge, sw: 0.35 })
}

/* ---- print ---- */

const GLYPH: Record<string, number> = { '-': 0.33, ' ': 0.28, '.': 0.28, ',': 0.28, '/': 0.28, '~': 0.58, '@': 1.02 }
const wide = (text: string) =>
  [...text].reduce((sum, c) => sum + (GLYPH[c] ?? (/[A-Z]/.test(c) ? 0.68 : /[lij:]/.test(c) ? 0.25 : 0.55)), 0)

/** Text with the sign for direct current, which few fonts have: a line above three dashes. */
function rating(x: number, y: number, text: string, s: TextStyle = {}) {
  const { size = 2, color = '#FFFFFF', anchor = 'start', weight } = s
  const pieces = text.split('⎓')
  const sign = size * 0.62
  const widths = pieces.map((p) => wide(p) * size)
  const total = widths.reduce((a, b) => a + b, 0) + (pieces.length - 1) * (sign + size * 0.16)
  let at = anchor === 'start' ? x : anchor === 'middle' ? x - total / 2 : x - total
  return pieces
    .map((p, i) => {
      const word = label(at, y, p, { size, color, weight, max: widths[i] })
      at += widths[i]!
      if (i === pieces.length - 1) return word
      const [x0, y0] = [at + size * 0.08, y - size * 0.36]
      at += sign + size * 0.16
      const dash = sign * 0.26
      return (
        word +
        path(
          `M${f(x0)} ${f(y0)}h${f(sign)}` +
            [0, 1, 2].map((k) => `M${f(x0 + k * (sign - dash) * 0.5)} ${f(y0 + size * 0.2)}h${f(dash)}`).join(''),
          { stroke: color, sw: size * 0.08 },
        )
      )
    })
    .join('')
}

/** A dashed line through these points, along the axes only. */
function dashed(points: Point[], stroke: string, sw = 0.18) {
  let d = ''
  for (const [i, [x, y]] of points.slice(1).entries()) {
    const [a, b] = points[i]!
    const far = Math.abs(x - a) + Math.abs(y - b)
    const count = Math.max(1, Math.round(far / 0.9))
    const step = far / count
    const way = x === a ? (l: number) => `v${f(Math.sign(y - b) * l)}` : (l: number) => `h${f(Math.sign(x - a) * l)}`
    for (let k = 0; k < count; k++) {
      const t = (k * step) / far
      d += `M${f(a + (x - a) * t)} ${f(b + (y - b) * t)}${way(step * 0.55)}`
    }
  }
  return path(d, { stroke, sw })
}
const dashedBox = (x: number, y: number, w: number, h: number, stroke: string) =>
  dashed(
    [
      [x, y],
      [x + w, y],
      [x + w, y + h],
      [x, y + h],
      [x, y],
    ],
    stroke,
  )

const wire = (d: string, stroke: string) => path(d, { stroke, sw: 0.18 })
const dot = (x: number, y: number, fill: string) => disc(x, y, 0.35, { fill })
const lampSign = (x: number, y: number, ink: string, r = 1.5) => {
  const k = r * Math.SQRT1_2
  return (
    disc(x, y, r, { stroke: ink, sw: 0.18 }) +
    wire(`M${f(x - k)} ${f(y - k)}L${f(x + k)} ${f(y + k)}M${f(x + k)} ${f(y - k)}L${f(x - k)} ${f(y + k)}`, ink)
  )
}
/** Contact between a wire from above that ends at y and one that goes on 2.9 lower. */
const switchSign = (x: number, y: number, ink: string) => wire(`M${f(x - 1.15)} ${f(y)}L${f(x)} ${f(y + 2.9)}`, ink)
const minusSign = (x: number, y: number, ink: string) =>
  path(`M${f(x)} ${f(y - 0.7)}V${f(y + 0.55)}M${f(x - 0.8)} ${f(y + 0.55)}h1.6`, { stroke: ink, sw: 0.24 })
const plusSign = (x: number, y: number, ink: string) =>
  path(`M${f(x - 0.65)} ${f(y)}h1.3M${f(x)} ${f(y - 0.65)}v1.3`, { stroke: ink, sw: 0.26 })

/* ---- flush modules, third and fourth generation ---- */

interface Look {
  body: string
  block: string
  gen: string
  ink: string
}

/** Row of names under the terminals: a line below, short walls between the cells. */
function names(cells: [x0: number, x1: number, text: string][], y0: number, y1: number, ink: string, size: number) {
  const walls = [...new Set(cells.flatMap(([a, b]) => [f(a), f(b)]))].map((x) => `M${x} ${f(y0)}V${f(y1)}`)
  return (
    path(cells.map(([a, b]) => `M${f(a)} ${f(y1)}H${f(b)}`).join('') + walls.join(''), { stroke: ink, sw: 0.18 }) +
    cells
      .map(([a, b, text]) =>
        label((a + b) / 2, y1 - (y1 - y0) * 0.2, text, { size, color: ink, anchor: 'middle', max: b - a - 0.5 }),
      )
      .join('')
  )
}

const badge = (x: number, y: number, w: number, h: number, look: Look) =>
  box(x, y, w, h, { fill: look.ink, r: h * 0.32 }) +
  label(x + w / 2, y + h * 0.74, look.gen, {
    size: h * 0.72,
    weight: 700,
    anchor: 'middle',
    color: look.body,
    max: w - 1,
  })
const wordmark = (
  x: number,
  y: number,
  w: number,
  size: number,
  color: string,
  anchor: TextStyle['anchor'] = 'start',
) => label(x, y, 'Shelly', { size, color, weight: 700, anchor, max: w })

/** Moulded terminal block; `slots` are the places that hold a terminal. */
function block(
  s: Scene,
  x: number,
  w: number,
  h: number,
  first: number,
  pitch: number,
  y: number,
  r: number,
  fill: string,
) {
  const pins = pinsOf(s)
  const slots = s.param<number[]>(
    'slots',
    pins.map((_, i) => i),
  )
  const places = Math.round((w - 1) / pitch)
  return (
    box(x - 0.3, 0, w + 0.6, h + 0.4, { fill: '#000000', opacity: 0.35, r: 0.4 }) +
    box(x, 0.1, w, h, { fill, r: 0.3 }) +
    box(x, 0.1, w, 0.9, { fill: '#000000', opacity: 0.3 }) +
    each(places, (i) => box(first + i * pitch - pitch * 0.3, 0.1, pitch * 0.6, 0.55, { fill: HOLE, opacity: 0.75 })) +
    each(places - 1, (i) => line(first + (i + 0.5) * pitch, 1, first + (i + 0.5) * pitch, h, '#000000', 0.2, 0.28)) +
    box(x, h - 0.4, w, 0.5, { fill: '#000000', opacity: 0.25 }) +
    pins
      .map((p, i) => {
        const cx = first + slots[i]! * pitch
        return contact(
          p,
          disc(cx, y, r + 0.4, { fill: '#0E1113', opacity: 0.85 }) +
            screw(cx, y, r, [35, 10, 62, 25, 48, 5, 70][i % 7]),
        )
      })
      .join('')
  )
}

/** The wide module: lower corners cut off, terminal block sunk into the upper edge. */
function wideBody(s: Scene, look: Look, cut: number, x0: number, x1: number, step: number) {
  const { w, h } = s
  const at = (m: number) =>
    outline(
      [
        [m, m],
        [w - m, m],
        [w - m, cut - m * 0.4],
        [x1 - m * 0.4, h - m],
        [x0 + m * 0.4, h - m],
        [m, cut - m * 0.4],
      ],
      1.6,
    )
  return (
    shaped(s, at(0), look.body) +
    path(at(0.7), { stroke: '#FFFFFF', sw: 0.45, opacity: 0.2 }) +
    path(`M${f(w - 0.5)} ${f(cut)}L${f(x1)} ${f(h - 0.5)}H${f(x0)}`, { stroke: '#000000', sw: 0.7, opacity: 0.18 }) +
    seam(0.4, step, w - 0.4, step)
  )
}

const edge = (i: number) => 3.3 + 5.1 * i
const cell = (a: number, b: number, text: string): [number, number, string] => [edge(a), edge(b), text]
const mid = (i: number) => 5.7 + 5.06 * i
/** White cell under a name, for the poles of a DC supply. */
const pole = (a: number, b: number, sign: typeof plusSign, { ink, body }: Look) =>
  box(edge(a), 10.9, edge(b) - edge(a), 2.9, { fill: ink }) + sign((edge(a) + edge(b)) / 2, 12.35, body)

const faces: Record<string, (look: Look) => string> = {
  '1': (look) => {
    const { ink, body } = look
    return (
      names(
        [cell(0, 1, 'O'), cell(1, 2, 'I'), cell(3, 4, 'SW'), cell(5, 6, 'L'), cell(6, 7, 'N')],
        8.4,
        10.9,
        ink,
        2.1,
      ) +
      label((edge(4) + edge(5)) / 2, 10.4, '12V', { size: 2.1, color: ink, anchor: 'middle', max: 4.6 }) +
      dashedBox(edge(4), 8.4, edge(5) - edge(4), 5.7, ink) +
      plusSign((edge(4) + edge(5)) / 2, 12.35, ink) +
      pole(5, 6, minusSign, look) +
      pole(6, 7, plusSign, look) +
      dashedBox(edge(5), 14.1, edge(6) - edge(5), 3, ink) +
      minusSign(mid(5) + 0.3, 15.5, ink) +
      wire(`M${f(mid(0))} 10.9V13.7M${f(mid(0))} 16.7V19.7M${f(mid(1))} 10.9V19.7`, ink) +
      lampSign(mid(0), 15.2, ink) +
      wire(`M${f(mid(3))} 10.9V14.2M${f(mid(3))} 17.1V19H${f(mid(5) + 0.3)}V17.1`, ink) +
      switchSign(mid(3), 14.2, ink) +
      rating(2, 22.7, '16A/240V~', { size: 2.1, color: ink }) +
      rating(2.5, 25.7, '10A/30V⎓', { size: 2.1, color: ink }) +
      dashedBox(21.2, 20, 15.8, 3, ink) +
      rating(29.1, 22.3, '12V⎓', { size: 2.1, color: ink, anchor: 'middle' }) +
      rating(29.1, 25.4, '110-240V~', { size: 2.1, color: ink, anchor: 'middle' }) +
      box(21.2, 26.1, 15.8, 3, { fill: ink }) +
      rating(29.1, 28.4, '24-48V⎓', { size: 2.1, color: body, anchor: 'middle' }) +
      wordmark(9.7, 33.7, 15, 4.7, ink) +
      badge(25.6, 30.6, 7.6, 3, look)
    )
  },
  '1pm': (look) => {
    const { ink, body } = look
    const [l, n] = [(edge(2) + edge(5)) / 2, (edge(5) + edge(7)) / 2]
    return (
      names([cell(0, 1, 'O'), cell(1, 2, 'SW'), cell(2, 5, 'L'), cell(5, 7, 'N')], 8.4, 10.9, ink, 2.1) +
      pole(2, 5, minusSign, look) +
      line(edge(5), 10.9, edge(5), 13.8, body, 0.2) +
      pole(5, 7, plusSign, look) +
      wire(`M${f(mid(0))} 10.9V13.7M${f(mid(0))} 16.7V20.4H${f(n)}V13.8`, ink) +
      lampSign(mid(0), 15.2, ink) +
      wire(`M${f(mid(1))} 10.9V14.2M${f(mid(1))} 17.1V18.2H${f(l)}V13.8`, ink) +
      switchSign(mid(1), 14.2, ink) +
      line(edge(5), 10.9, edge(5), 13.8, body, 0.2) +
      rating(1.4, 24.3, '16A/240V~', { size: 2.1, color: ink }) +
      rating(2, 27.3, '10A/30V⎓', { size: 2.1, color: ink }) +
      rating(30.9, 24, '110-240V~', { size: 2.1, color: ink, anchor: 'middle' }) +
      box(23.1, 24.8, 15.5, 3, { fill: ink }) +
      rating(30.9, 27.1, '24-30V⎓', { size: 2.1, color: body, anchor: 'middle' }) +
      wordmark(9.4, 33.3, 15, 4.7, ink) +
      badge(25.5, 30.3, 7.6, 3, look)
    )
  },
  '2pm': (look) => {
    const { ink, body } = look
    const [o1, l, o2, s1, s2, n] = [mid(0), (edge(1) + edge(3)) / 2, mid(3), mid(4), mid(5), mid(6)] as const
    return (
      names(
        [cell(0, 1, 'O1'), cell(1, 3, 'L'), cell(3, 4, 'O2'), cell(4, 5, 'S1'), cell(5, 6, 'S2'), cell(6, 7, 'N')],
        8.4,
        10.9,
        ink,
        2.1,
      ) +
      pole(1, 3, minusSign, look) +
      pole(6, 7, plusSign, look) +
      wire(
        `M${f(o1)} 10.9V13.6M${f(o1)} 16.2V19.4H22.2A0.6 0.6 0 0 1 23.4 19.4H${f(n - 0.6)}V13.8` +
          `M${f(o2)} 10.9V13.6M${f(o2)} 16.2V19.4M${f(l)} 13.8V17.7H${f(o2 - 0.6)}A0.6 0.6 0 0 1 ${f(o2 + 0.6)} 17.7H22.2A0.6 0.6 0 0 1 23.4 17.7H${f(s2)}V16.6` +
          `M${f(s1)} 10.9V13.7M${f(s1)} 16.6V17.7M${f(s2)} 10.9V13.7`,
        ink,
      ) +
      lampSign(o1, 14.9, ink, 1.3) +
      lampSign(o2, 14.9, ink, 1.3) +
      switchSign(s1, 13.7, ink) +
      switchSign(s2, 13.7, ink) +
      dot(s1, 17.7, ink) +
      dot(o2, 19.4, ink) +
      dashed(
        [
          [3.9, 10.9],
          [3.9, 23.9],
          [11.4, 23.9],
        ],
        ink,
      ) +
      dashed(
        [
          [22.8, 10.9],
          [22.8, 23.9],
          [15.2, 23.9],
        ],
        ink,
      ) +
      dashed(
        [
          [13.3, 25.8],
          [13.3, 28.5],
          [37.6, 28.5],
          [37.6, 13.8],
        ],
        ink,
      ) +
      disc(13.3, 23.9, 1.9, { fill: body, stroke: ink, sw: 0.2 }) +
      label(13.3, 24.6, 'M', { size: 2, color: ink, anchor: 'middle', weight: 600 }) +
      // Both ways round the motor, for a shutter.
      wire('M12.5 21.4L11.9 21.6M11.6 21.8L11.2 22.2M14.1 21.4L14.7 21.6M15 21.8L15.4 22.2', ink) +
      path('M10.65 23.4L10.7 22L11.45 22.35ZM15.95 23.4L15.9 22L15.15 22.35Z', { fill: ink }) +
      box(23, 21.4, 14, 2.7, { fill: body }) +
      rating(30, 23.7, '110-240V~', { size: 2.1, color: ink, anchor: 'middle' }) +
      box(23.4, 24.6, 13, 3, { fill: ink }) +
      rating(29.9, 26.9, '24V⎓', { size: 2.1, color: body, anchor: 'middle' }) +
      wordmark(9.2, 33.4, 15, 4.7, ink) +
      badge(25.5, 30.4, 7.6, 3, look)
    )
  },
  i4: (look) => {
    const { ink } = look
    const l = (edge(4) + edge(6)) / 2
    return (
      names(
        [cell(0, 1, 'SW4'), cell(1, 2, 'SW3'), cell(2, 3, 'SW2'), cell(3, 4, 'SW1'), cell(4, 6, 'L'), cell(6, 7, 'N')],
        8.1,
        10.5,
        ink,
        2,
      ) +
      wire(
        `${[0, 1, 2, 3].map((i) => `M${f(mid(i))} 10.5V13M${f(mid(i))} 15.9V18.6`).join('')}M${f(mid(0))} 18.6H${f(l)}V10.5`,
        ink,
      ) +
      each(4, (i) => switchSign(mid(i), 13, ink) + (i ? dot(mid(i), 18.6, ink) : '')) +
      rating(37, 24.3, '110-240V~', { size: 2.2, color: ink, anchor: 'end', weight: 600 }) +
      wordmark(9.6, 32.5, 15, 4.7, ink) +
      badge(25.5, 29.5, 7.6, 3, look)
    )
  },
  dimmer: (look) => {
    const { ink } = look
    const at = (i: number) => 3.9 + 5 * i
    const wall = (i: number) => 1.4 + 5 * i
    const push = (x: number) =>
      wire(`M${f(x)} 12.4V14M${f(x)} 16.3V18.2M${f(x + 0.7)} 13.9V16.4M${f(x + 0.7)} 15.15h0.6`, ink)
    return (
      names(
        [
          [wall(0), wall(1), ''],
          [wall(1), wall(2) - 0.2, ''],
        ],
        9.9,
        12.4,
        ink,
        2.1,
      ) +
      names(
        [
          [wall(3), wall(4), 'S2'],
          [wall(4), wall(5), 'O'],
          [wall(5), wall(6), 'S1'],
          [wall(6), wall(7), 'L'],
          [wall(7), wall(8) + 0.4, 'N'],
        ],
        9.9,
        12.4,
        ink,
        2.1,
      ) +
      path(`M${f(at(0) - 0.7)} 11.2h1.4`, { stroke: ink, sw: 0.26 }) +
      plusSign(at(1), 11.2, ink) +
      wire(`M${f(at(0))} 12.4V14.6M${f(at(1))} 12.4V14.6`, ink) +
      box(1.4, 14.6, 9.7, 13, { stroke: ink, sw: 0.18, r: 0.7 }) +
      path(`M${f(at(0) - 0.7)} 16h1.4`, { stroke: ink, sw: 0.26 }) +
      plusSign(at(1), 16, ink) +
      rating(6.2, 19.4, '0-10 V', { size: 2, color: ink, anchor: 'middle' }) +
      label(9.6, 24.1, 'L', { size: 2.1, color: ink, anchor: 'end' }) +
      label(9.6, 26.8, 'N', { size: 2.1, color: ink, anchor: 'end' }) +
      push(at(3)) +
      push(at(5)) +
      wire(
        `M${f(at(3))} 18.2H${f(at(4) - 0.6)}A0.6 0.6 0 0 1 ${f(at(4) + 0.6)} 18.2H${f(at(6))}V12.4` +
          `M${f(at(4))} 12.4V17.6M${f(at(4))} 18.2V23.4H11.1M${f(at(7))} 12.4V26.1H11.1`,
        ink,
      ) +
      dot(at(5), 18.2, ink) +
      rating(39.6, 29.4, '110-240 V~ 50/60 Hz', { size: 2, color: ink, anchor: 'end' }) +
      wordmark(9.1, 34.1, 15, 4.7, ink) +
      badge(25.5, 31.1, 7.6, 3, look)
    )
  },
}

const small = (look: Look, cells: string[], rows: string[]) => {
  const { ink } = look
  const wall = [3.7, 9, 14.4, 19.7, 25, 30.3]
  const y0 = rows.length > 3 ? 13.6 : 13.2
  return (
    names(
      cells.flatMap((text, i) => (text ? [[wall[i]!, wall[i + 1]!, text] as [number, number, string]] : [])),
      8.4,
      10.7,
      ink,
      2.3,
    ) +
    rows.map((text, i) => rating(17, y0 + i * 2.65, text, { size: 1.95, color: ink, anchor: 'middle' })).join('') +
    wordmark(5.2, 26.3, 15, 4.6, ink) +
    badge(21.4, 23.2, 7.8, 3, look)
  )
}
const minis: Record<string, { cells: string[]; rows: (g: string, v: string) => string[] }> = {
  '1-mini': {
    cells: ['SW', 'O', 'I', 'L', 'N'],
    rows: (g, v) => [
      `Shelly 1 Mini ${g}`,
      `110-240 ${v} 50/60 Hz`,
      `max. 8 A / 2000W @ 240 ${v}`,
      `max. 5 A / 150 W @ 30 ${v === 'V~' ? 'V⎓' : 'VDC'}`,
    ],
  },
  '1pm-mini': {
    cells: ['SW', 'O', '', 'L', 'N'],
    rows: (g, v) => [`Shelly 1PM Mini ${g}`, `110-240 ${v} 50/60 Hz`, `max. 8 A / 2000 W @ 240 ${v}`],
  },
  'pm-mini': {
    cells: ['O', 'O', '', 'L', 'N'],
    rows: (g, v) => [`Shelly PM Mini ${g}`, `110-240 ${v} 50/60 Hz`, `max. 16 A / 3840 W @ 240 ${v}`],
  },
}

const bodies: Record<string, Record<string, string>> = {
  Gen4: { '1': '#0B7DEB', '1pm': '#EC1C2E', '2pm': '#1E2022', i4: '#FF7A22', dimmer: '#2D10BC' },
  Gen3: { '1': '#1C53B9', '1pm': '#D4172E', '2pm': '#1B1D1F', i4: '#FF8C0A', 'pm-mini': '#D4D8DD' },
}

function flush(gen: 'Gen3' | 'Gen4'): Template {
  return (s) => {
    const face = s.param<string>('face', '1')
    if (face === 'plug') return plug(s, 'matter')
    const body = bodies[gen]![face] ?? bodies[gen]![face.replace('-mini', '')]!
    const light = face === 'pm-mini'
    const look: Look = {
      body,
      gen,
      block: gen === 'Gen3' ? '#17191B' : face === 'i4' ? '#C9C7CF' : '#83878A',
      ink: light ? '#2A3036' : '#E3EDF5',
    }
    const mini = minis[face]
    if (mini) {
      const d = outline(
        [
          [0, 0],
          [s.w, 0],
          [s.w, s.h],
          [0, s.h],
        ],
        2.6,
      )
      return (
        shaped(s, d, body) +
        box(0.7, 0.7, s.w - 1.4, s.h - 1.4, { stroke: '#FFFFFF', sw: 0.45, r: 2, opacity: 0.22 }) +
        box(1.5, s.h - 1.1, s.w - 3, 0.8, { fill: '#000000', opacity: 0.16, r: 0.4 }) +
        seam(0.4, 7.6, s.w - 0.4, 7.6) +
        block(s, 3.7, 26.7, 6.9, 6.5, 5.3, 4, 1.8, look.block) +
        small(
          look,
          mini.cells,
          mini.rows(gen, gen === 'Gen3' ? 'VAC,' : 'V~').map((x) => x.replace(/,$/, '')),
        )
      )
    }
    const dimmer = face === 'dimmer'
    return (
      wideBody(s, look, dimmer ? 28.2 : 27.6, dimmer ? 10.6 : 9.4, dimmer ? 34 : 32.7, dimmer ? 8.4 : 7.4) +
      (dimmer
        ? block(s, 0.7, 41.4, 7.2, 3.9, 5, 4.6, 1.75, look.block)
        : block(s, 3, 36.1, 6.6, 5.7, 5.06, 3.9, 1.75, look.block)) +
      faces[face]!(look)
    )
  }
}

/* ---- plugs ---- */

/** Earth sign in a ring. */
const earth = (x: number, y: number, ink: string) =>
  disc(x, y, 1.35, { stroke: ink, sw: 0.16 }) +
  path(
    `M${f(x)} ${f(y - 0.9)}V${f(y)}M${f(x - 0.75)} ${f(y)}h1.5M${f(x - 0.48)} ${f(y + 0.35)}h0.96M${f(x - 0.22)} ${f(y + 0.7)}h0.44`,
    { stroke: ink, sw: 0.16 },
  )

/** Socket CEE 7/3 behind the clear light ring, from the front. */
function plug(s: Scene, print: 'matter' | 'plain' | 'first') {
  const [c, r] = [s.w / 2, s.w / 2]
  s.shadow = { top: 0, r }
  const well = 19.3
  // Clear steps left and right, with the groove that guides a plug.
  const steps = (side: 1 | -1) => {
    const x = (d: number) => f(c + side * d)
    const rim = 18.9
    const out = Math.sqrt(rim ** 2 - 8.8 ** 2)
    return path(
      `M${x(out)} ${f(c - 8.8)}A${rim} ${rim} 0 0 ${side > 0 ? 1 : 0} ${x(out)} ${f(c + 8.8)}H${x(15)}V${f(c + 3.6)}H${x(17.3)}V${f(c - 3.6)}H${x(15)}V${f(c - 8.8)}Z`,
      { fill: '#D9E3EB', stroke: '#8D99A3', sw: 0.25 },
    )
  }
  const clip = (y: number, side: 1 | -1) =>
    box(c - 2.7, y - 1.9, 5.4, 3.8, { fill: '#3A4147', r: 0.5 }) +
    box(c - 1.9, y - 1.9, 3.8, 3.8, { fill: '#C9CED2', r: 0.4, stroke: '#5F686F', sw: 0.2 }) +
    box(c - 1.9, side > 0 ? y - 1.4 : y + 0.6, 3.8, 0.8, { fill: '#FFFFFF', opacity: 0.6 })
  const hole = (x: number) =>
    disc(x, c, 2.9, { fill: '#DFE3E6', stroke: '#99A2A9', sw: 0.25 }) +
    disc(x, c, 2.45, { fill: '#7D858B' }) +
    path(`M${f(x - 2.45)} ${f(c)}A2.45 2.45 0 0 1 ${f(x + 2.45)} ${f(c)}A2.45 1.7 0 0 0 ${f(x - 2.45)} ${f(c)}Z`, {
      fill: '#23292D',
    })
  const ink = '#4A535A'
  return (
    (print === 'first'
      ? disc(c, c, r, { fill: '#D9DCDF', stroke: '#6E777E', sw: 0.3 }) +
        each(72, (i) => group(c, c, box(r - 1, -0.3, 1, 0.6, { fill: '#8F989F', opacity: 0.6 }), i * 5)) +
        disc(c, c, r - 1, { fill: '#F2F4F5' })
      : disc(c, c, r, { fill: '#F0F2F4', stroke: '#6E777E', sw: 0.35 })) +
    // Its colour stands for the load or the radio state, which OTCenter does not know.
    part(
      'lamp',
      disc(c, c, r - (print === 'first' ? 1.1 : 0.3), { fill: '#D3DEE7', stroke: '#93A1AD', sw: 0.25 }) +
        disc(c, c, r - (print === 'first' ? 1.7 : 1.1), { stroke: '#FFFFFF', sw: 0.5, opacity: 0.85 }) +
        disc(c, c, well + 0.4, { fill: '#B7C4CF', stroke: '#7E8C98', sw: 0.25 }),
      'LED',
      false,
    ) +
    disc(c, c, well, { fill: '#DCE2E7' }) +
    disc(c, c, well - 1.1, { fill: '#F7F8F9', stroke: '#AEB8C0', sw: 0.25 }) +
    steps(-1) +
    steps(1) +
    clip(c - 16.6, 1) +
    clip(c + 16.6, -1) +
    contact(pinsOf(s)[0], hole(c - 9.5) + hole(c + 9.5)) +
    (print === 'plain'
      ? ''
      : print === 'matter'
        ? earth(c, c - 12.6, ink) +
          wordmark(c, c - 6.6, 15.5, 4.9, '#2D8FD5', 'middle') +
          label(c, c - 3.1, 'Plug S MTR', { size: 2.9, color: ink, anchor: 'middle', max: 14.5 }) +
          label(c + 8.8, c + 6.1, '12', { size: 2.1, color: ink, anchor: 'middle' }) +
          line(c + 6.9, c + 6.6, c + 10.7, c + 6.6, ink, 0.2) +
          label(c + 8.8, c + 8.7, '230', { size: 2.1, color: ink, anchor: 'middle' }) +
          earth(c, c + 12.6, ink)
        : wordmark(c, c - 6, 15, 4.8, '#23292D', 'middle') +
          disc(c, c, 1.2, { fill: '#D9DDE0', stroke: '#A5AEB5', sw: 0.2 }) +
          label(c, c + 8.6, '2500W', { size: 2.7, color: '#23292D', anchor: 'middle' }) +
          label(c, c + 11.4, 'max', { size: 2.7, color: '#23292D', anchor: 'middle' }))
  )
}

/* ---- Pro, one module wide ---- */

const slimColor: Record<string, string> = {
  blue: '#0F5EC2',
  red: '#CF2743',
  gray: '#5B5A66',
  black: '#1D1D20',
  white: '#ECECF1',
}

/** Terminals of the rail devices; the lower blue blocks have an empty place on the left. */
function tier(pins: Pin[], y: number, h: number, kind: 'green' | 'blue' | 'jack') {
  if (kind === 'jack') {
    return pins
      .map((p, i) =>
        contact(
          p,
          box(1.9 + i * 7.8, y, 7.4, h, { fill: '#17191B', r: 0.5, stroke: '#000000', sw: 0.2 }) +
            box(3 + i * 7.8, y + h * 0.18, 5.2, h * 0.62, { fill: '#2B2F32', r: 0.3 }) +
            box(4.2 + i * 7.8, y + h * 0.34, 2.8, h * 0.4, { fill: '#000000', r: 0.2 }) +
            box(1.9 + i * 7.8, y, 7.4, 0.4, { fill: '#FFFFFF', opacity: 0.18 }),
        ),
      )
      .join('')
  }
  const fill = kind === 'green' ? '#2F8F4B' : '#1F74C4'
  const xs = kind === 'green' ? [6, 13] : [9.7, 14.9]
  return (
    box(1.2, y, 16.6, h, { fill, r: 0.3, stroke: '#0B0F12', sw: 0.2 }) +
    box(1.2, y, 16.6, 0.5, { fill: '#FFFFFF', opacity: 0.25 }) +
    box(1.2, y + h - 0.9, 16.6, 0.9, { fill: '#000000', opacity: 0.2 }) +
    (kind === 'green' ? '' : box(1.9, y + 1, 4.9, h - 2.2, { fill: '#000000', opacity: 0.12, r: 0.3 })) +
    line(kind === 'green' ? 9.5 : 7.1, y + 0.4, kind === 'green' ? 9.5 : 7.1, y + h - 0.4, '#000000', 0.2, 0.35) +
    (kind === 'green' ? '' : line(12.3, y + 0.4, 12.3, y + h - 0.4, '#000000', 0.2, 0.35)) +
    xs.map((x, i) => contact(pins[i], slotted(x, y + h * 0.5, kind === 'green' ? 1.9 : 1.75, i ? -20 : -50))).join('')
  )
}

function slim(s: Scene): string {
  const { w, h } = s
  const color = s.param<string>('body', 'blue')
  const body = slimColor[color]!
  const white = color === 'white'
  const ink = white ? '#33363B' : '#F1F4F7'
  const row = (id: string) =>
    pinsOf(
      s,
      s.model.pins.findIndex((r) => r.id === id),
    )
  const lower = row('top, lower tier')
  const jacks = row('bottom, upper tier').some((p) => p.name === 'IA')
  const last = row('bottom, lower tier')
  const lamps: [string, number, boolean, 'red' | 'blue' | 'green'][] = [
    ['Power', 28.4, s.lamps.power, 'red'],
    ['Wi-Fi', 32.3, false, 'blue'],
    ['LAN', 36.3, false, 'green'],
  ]
  if (!white) lamps.push([lower.length ? 'Out 1' : 'Out', 40.2, false, 'red'])
  if (lower.length && !white) lamps.push(['Out 2', 44.1, false, 'red'])
  if (white && !lower.length) lamps.push(['Out', 40.2, false, 'red'])
  if (white) lamps.push(['Count', 44.1, false, 'red'])
  const deep = (y: number, height: number, shade: number) =>
    box(0, y, w, height, { fill: body }) + box(0, y, w, height, { fill: '#000000', opacity: shade })
  s.shadow.r = 0.8
  return (
    box(6.4, h - 0.4, 6.2, 1.9, { fill: white ? '#D5D5DC' : '#24282C', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(0, 0, w, h, { fill: body, r: 0.8 }) +
    deep(0.2, 8.2, white ? 0.09 : 0.2) +
    tier(row('top, upper tier'), 0.8, 7.2, 'green') +
    deep(8.4, 8.3, white ? 0.05 : 0.12) +
    seam(0.2, 8.4, w - 0.2, 8.4) +
    (lower.length
      ? tier(lower, 9.1, 7.2, 'green')
      : cover(1.3, 9.2, 16.4, 7, body, 0.6) +
        box(3.3, 10.6, 12.4, 4.6, { fill: '#000000', opacity: white ? 0.06 : 0.14, r: 0.4 }) +
        disc(3.1, 15.1, 0.45, { fill: HOLE, opacity: 0.8 }) +
        disc(15.9, 15.1, 0.45, { fill: HOLE, opacity: 0.8 })) +
    seam(0.2, 16.7, w - 0.2, 16.7) +
    // Front plate, the part that looks out of the cover of the cabinet.
    box(0, 23.4, w, 46.9, { fill: body, stroke: '#0B0F12', sw: 0.3, r: 0.9 }) +
    box(0.3, 23.7, w - 0.6, 46.3, { stroke: '#FFFFFF', sw: 0.4, r: 0.7, opacity: 0.25 }) +
    box(1.2, 24.7, w - 2.4, 44.4, { stroke: '#000000', sw: 0.2, r: 0.7, opacity: 0.45 }) +
    lamps
      .map(
        ([name, y, lit, c]) =>
          label(12.6, y + 0.85, name, { size: 2.35, color: ink, anchor: 'end', weight: 600 }) +
          led(14.7, y, lit, c, { r: 0.7, off: white ? '#5C6167' : '#A9B2BA', name }),
      )
      .join('') +
    wordmark(w / 2, 53.6, 14.2, 4.6, ink, 'middle') +
    part(
      'button',
      disc(w / 2, 59.4, 4.1, { fill: '#000000', opacity: 0.25 }) +
        disc(w / 2, 59.2, 3.9, { fill: body, stroke: '#000000', sw: 0.25 }) +
        path(`M${f(w / 2 - 3.3)} 58.2A3.6 3.6 0 0 1 ${f(w / 2 + 3.3)} 58.2`, {
          stroke: '#FFFFFF',
          sw: 0.35,
          opacity: 0.35,
        }),
      'Reset',
    ) +
    label(w / 2, 66.6, 'Reset', { size: 2.4, color: ink, anchor: 'middle', weight: 600 }) +
    // Lower steps: switch inputs or current transformers, the LAN socket below them, supply.
    deep(70.5, 16.4, white ? 0.05 : 0.12) +
    box(0, 70.3, w, 1.1, { fill: '#000000', opacity: 0.22 }) +
    tier(row('bottom, upper tier'), jacks ? 78 : 78.8, jacks ? 7.4 : 7, jacks ? 'jack' : 'blue') +
    part(
      'ethernet',
      box(2.6, 85.9, 13.8, 1.5, { fill: '#B4BBC0', r: 0.25, stroke: '#000000', sw: 0.2 }) +
        box(3.5, 86.7, 12, 0.55, { fill: '#14181B' }),
      'LAN',
    ) +
    deep(87.4, h - 87.6, white ? 0.12 : 0.25) +
    seam(0.2, 87.4, w - 0.2, 87.4) +
    tier(last, 87.9, 5.7, last[0]?.name === 'IC' ? 'jack' : 'blue') +
    box(0, 0, w, h, { stroke: '#0B0F12', sw: 0.35, r: 0.8, opacity: 0.6 })
  )
}

/* ---- Pro, three modules wide ---- */

/** Round hole with the screw of a green terminal deep inside. */
const well = (p: Pin | undefined, x: number, y: number, r: number, turn: number) =>
  contact(
    p,
    disc(x, y, r, { fill: '#050607', stroke: '#3A4045', sw: 0.2 }) +
      disc(x, y + 0.15, r * 0.76, { fill: '#2B6B45' }) +
      disc(x, y + 0.2, r * 0.6, { fill: '#8D969B' }) +
      group(x, y + 0.2, box(-r * 0.55, -r * 0.12, r * 1.1, r * 0.24, { fill: '#1C2226' }), turn),
  )

function proWide(s: Scene): string {
  const { w, h } = s
  const four = s.model.digital_outputs === 4
  const [top, bottom] = [pinsOf(s, 0), pinsOf(s, 1)]
  const ink = '#E9EDF0'
  const xTop = four ? [5.2, 15.8, 26.4, 37, 47.8] : [6.9, 12.8, 23.8, 29.7, 40.2, 46.1]
  const xLow = [23.7, 29.7, 35.8, 41.7, 47.8]
  const print = { size: 2.2, color: ink, anchor: 'middle', weight: 600 } as const
  s.shadow.r = 1.2
  const lampRow = (y: number, all: [string, number, boolean, 'red' | 'green'][]) =>
    all
      .map(
        ([name, x, lit, c]) =>
          led(x, y, lit, c, { r: 1, off: c === 'red' ? '#6B2A2C' : '#24553A', name }) +
          label(x + 2.1, y + 0.8, name, { size: 2.3, color: ink, weight: 600 }),
      )
      .join('')
  const key = (x: number, name: string, over: string) =>
    part(
      'button',
      box(x - 3, 66.5, 6, 2.8, { fill: '#0A0B0D', r: 1.4, stroke: '#4A5157', sw: 0.25 }) +
        box(x - 2.1, 66.9, 4.2, 0.5, { fill: '#FFFFFF', opacity: 0.18, r: 0.25 }),
      name,
    ) + over
  return (
    box(22, h - 0.3, 9, 1.8, { fill: '#24282C', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(0, 0, w, h, { fill: '#121315', r: 1.2, stroke: '#000000', sw: 0.35 }) +
    // Three depths: terminals, shoulder, front.
    box(0.3, 0.3, w - 0.6, 15.2, { fill: '#1A1C1F', r: 1 }) +
    box(0.3, 80.5, w - 0.6, 15.2, { fill: '#1A1C1F', r: 1 }) +
    box(0.2, 15.5, w - 0.4, 9.3, { fill: '#232629' }) +
    box(0.2, 15.5, w - 0.4, 0.7, { fill: '#FFFFFF', opacity: 0.16 }) +
    box(0.2, 71.2, w - 0.4, 9.3, { fill: '#17191B' }) +
    box(0.2, 79.7, w - 0.4, 0.8, { fill: '#000000', opacity: 0.5 }) +
    box(0, 24.7, w, 46.6, { fill: '#0C0D0F', r: 0.8, stroke: '#000000', sw: 0.35 }) +
    box(0.4, 25.1, w - 0.8, 45.8, { stroke: '#FFFFFF', sw: 0.35, r: 0.7, opacity: 0.2 }) +
    path(`M${f(w * 0.62)} 25.3H${f(w - 0.6)}V${f(51)}Z`, { fill: '#FFFFFF', opacity: 0.045 }) +
    top
      .map((p, i) => well(p, xTop[i]!, 9.9, four ? 2.4 : 2.1, i * 25 - 40) + label(xTop[i]!, 5.6, p.name, print))
      .join('') +
    bottom.map((p, i) => well(p, xLow[i]!, 85.6, 2.1, i * 25 - 40) + label(xLow[i]!, 91.6, p.name, print)).join('') +
    part(
      'ethernet',
      box(3.2, h - 1.2, 15.6, 1.5, { fill: '#B4BBC0', r: 0.25, stroke: '#000000', sw: 0.2 }) +
        box(4.4, h - 0.55, 13.2, 0.6, { fill: '#050607' }),
      'LAN',
    ) +
    label(11, 91.6, 'LAN', print) +
    (four
      ? part(
          'display',
          box(10.6, 30, 36.4, 30.9, { fill: '#000000', r: 0.6 }) +
            box(11.1, 30.5, 35.4, 29.9, { fill: '#33383B', r: 0.3 }) +
            path('M29 30.5H39L30 60.4H20Z', { fill: '#FFFFFF', opacity: 0.05 }),
        ) +
        label(8.6, 58.6, 'Shelly', { size: 8.4, color: ink, weight: 700, rotate: -90, max: 25 }) +
        key(19.1, '▲', wire('M17.8 64.6L19.1 63.3L20.4 64.6', ink)) +
        key(28.4, '▼', wire('M27.1 63.4L28.4 64.7L29.7 63.4', ink)) +
        key(37.7, 'OK', label(37.7, 64.9, 'OK', { size: 2.2, color: ink, anchor: 'middle', weight: 600 }))
      : lampRow(31.4, [
          ['OUT 3', 8.4, false, 'red'],
          ['OUT 2', 24.2, false, 'red'],
          ['OUT 1', 40, false, 'red'],
        ]) +
        wordmark(11.2, 50.7, 24, 9.4, ink) +
        label(32.4, 44, 'PRO', { size: 1.7, color: ink, weight: 600 }) +
        label(37.4, 50.7, '3', { size: 9.4, color: ink, weight: 700 }) +
        lampRow(59.4, [
          ['LAN', 8.4, false, 'green'],
          ['WI-FI', 24.2, false, 'green'],
          ['POWER', 40, s.lamps.power, 'red'],
        ]) +
        part(
          'button',
          box(24, 66.8, 6.4, 2.9, { fill: '#121416', r: 1.45, stroke: '#4A5157', sw: 0.25 }) +
            box(25, 67.2, 4.4, 0.5, { fill: '#FFFFFF', opacity: 0.18, r: 0.25 }),
          'RESET',
        ) +
        label(32, 69.1, 'RESET', { size: 2.3, color: ink, weight: 600 }))
  )
}

/* ---- Plus Uni, a bare board ---- */

const WIRES = [
  '#D8262C',
  '#17191B',
  '#F4F5F6',
  '#F2C81E',
  '#1E6FC2',
  '#8B9298',
  '#1C9A6C',
  '#6B3FA0',
  '#F07C1C',
  '#7A3F22',
]

function uni(s: Scene): string {
  const { w, h } = s
  const [ribbon, outputs] = [pinsOf(s, 0), pinsOf(s, 1)]
  const print = '#59636A'
  const chip = (x: number, y: number, a: number, b: number, text = '') =>
    box(x - 0.45, y + b * 0.18, a + 0.9, b * 0.64, { fill: '#B9C0C5' }) +
    box(x, y, a, b, { fill: '#1B1E21', r: 0.15 }) +
    label(x + a / 2, y + b * 0.72, text, { size: b * 0.62, color: '#D5DADD', anchor: 'middle', max: a - 0.3 })
  const upright = (x: number, y: number, a: number, b: number) =>
    box(x + a * 0.15, y - 0.55, a * 0.7, b + 1.1, { fill: '#B9C0C5' }) + box(x, y, a, b, { fill: '#1B1E21', r: 0.2 })
  const tiny = (x: number, y: number, turn = 0, fill = '#1F2326') =>
    group(x, y, box(-0.75, -0.4, 1.5, 0.8, { fill: '#C3C9CD' }) + box(-0.4, -0.4, 0.8, 0.8, { fill }), turn)
  const can = (x: number, text: string) =>
    box(x, 14.8, 8.2, 6, { fill: '#C9CDD0', r: 0.9, stroke: '#7B848A', sw: 0.2 }) +
    box(x + 0.2, 15.7, 7.8, 1.6, { fill: '#FFFFFF', opacity: 0.75, r: 0.6 }) +
    box(x + 0.2, 19.2, 7.8, 1.4, { fill: '#6E777D', opacity: 0.35, r: 0.6 }) +
    label(x + 4.1, 18.8, text, { size: 1.4, color: '#4A5359', anchor: 'middle', max: 7 })
  s.shadow.r = 0.4
  return (
    outputs.map((_, i) => box(39.2, [0.5, 4.4, 14.8, 18.9][i]!, 3.6, 1.6, { fill: '#1B1E21', r: 0.6 })).join('') +
    box(0, 0, w, h, { fill: '#EEF1F4', r: 0.4, stroke: '#7D878D', sw: 0.3 }) +
    // Socket of the ribbon with its ten coloured wires; wire 1 is the lowest.
    ribbon
      .map((p, i) =>
        contact(p, box(-2.9, 16.4 - i * 1.43, 2.4, 1.2, { fill: WIRES[i]!, r: 0.4, stroke: '#39424A', sw: 0.15 })),
      )
      .join('') +
    box(-1.4, 3.1, 1.9, 14.9, { fill: '#FBFBF7', r: 0.3, stroke: '#8D969B', sw: 0.25 }) +
    chip(2.2, 0.8, 3, 1.5, '473') +
    chip(2.2, 3.9, 3, 1.5, '473') +
    chip(2.2, 7, 3, 1.5, '473') +
    chip(6.9, 0.9, 1.9, 1.5) +
    chip(6.9, 4.1, 1.9, 1.5) +
    label(6.8, 3.4, 'D22', { size: 1, color: print }) +
    label(6.8, 6.6, 'D21', { size: 1, color: print }) +
    chip(1.7, 9.7, 3.4, 1.6) +
    upright(1.4, 12.2, 2.4, 3.3) +
    upright(4.4, 12.2, 2.4, 3.3) +
    label(1, 18.3, 'D18', { size: 1.1, color: print }) +
    chip(3.7, 17.6, 2.6, 2.3) +
    tiny(9.4, 9.4, 20) +
    tiny(9.8, 11.2, 20) +
    chip(7.6, 12.2, 1.7, 1.2) +
    tiny(11, 2.6, 90, '#B59A6A') +
    tiny(15.2, 4.4, 60, '#B59A6A') +
    label(13.4, 11.2, 'UNI_2 V0.1.4', { size: 1.45, color: print, rotate: -90, max: 9.6 }) +
    group(
      17.6,
      9.8,
      box(-3, -3, 6, 6, { fill: '#B9C0C5' }) +
        box(-2.7, -2.7, 5.4, 5.4, { fill: '#191C1F', r: 0.2 }) +
        disc(-1.9, -1.9, 0.3, { fill: '#5B646A' }),
      20,
    ) +
    group(
      22.9,
      5.9,
      box(-1.9, -1.5, 3.8, 3, { fill: '#D9C7A4', stroke: '#7A6A4C', sw: 0.2, r: 0.3 }) +
        box(-1.3, -0.95, 2.6, 1.9, { fill: '#C2AD86', r: 0.2 }),
      70,
    ) +
    // Antenna socket with the thin black cable that leaves to the right.
    path('M17.6 1.7C23 2.6 30 1.4 42.8 2.9', { stroke: '#17191B', sw: 0.8 }) +
    disc(17, 1.7, 1.2, { fill: '#D9A93E', stroke: '#7A5C1C', sw: 0.2 }) +
    disc(17, 1.7, 0.45, { fill: '#8A6A24' }) +
    tiny(27.6, 4.9, 0) +
    chip(26.8, 7.4, 1.9, 1.7) +
    tiny(30.6, 8.7, 90, '#B59A6A') +
    tiny(33.3, 9.3, 0) +
    tiny(36.6, 9.2, 0) +
    can(10, '150µF 35V') +
    can(18.3, '150µF 35V') +
    disc(9, 15.4, 0.7, { fill: '#C3C9CD', stroke: '#7B848A', sw: 0.2 }) +
    disc(28.1, 19.4, 0.7, { fill: '#C3C9CD', stroke: '#7B848A', sw: 0.2 }) +
    upright(33.2, 2, 2.7, 3.2) +
    upright(33.2, 15.8, 2.7, 3.2) +
    label(33.9, 7.2, 'D7', { size: 1, color: print }) +
    label(32.6, 16.6, 'D6', { size: 1, color: print, anchor: 'end' }) +
    box(29.4, 11, 9.6, 2.1, { fill: '#202427', r: 0.2 }) +
    each(7, (i) => disc(30.2 + i * 1.33, 12.05, 0.32, { fill: '#8D969B' })) +
    label(29, 12.5, 'J13', { size: 1, color: print, anchor: 'end' }) +
    led(38.6, 8.8, false, 'red', { w: 0.8, h: 1.2, off: '#E8D9A8' }) +
    // OUT 1 lies on the side of the capacitors and of wire 1.
    outputs
      .map((p, i) => {
        const y = [19.7, 15.6, 5.2, 1.3][i]!
        return contact(p, disc(38.7, y, 0.95, { fill: '#9AA3A9' }) + disc(38.5, y - 0.2, 0.55, { fill: '#E3E7E9' }))
      })
      .join('')
  )
}

/* ---- first generation ---- */

/** Marks every device of the first generation carries: danger, CE, RoHS, waste bin. */
function marks(x: number[], y: number, ink: string, body: string, k = 1) {
  const [a, b, c, d] = x as [number, number, number, number]
  return (
    path(`M${f(a + 3.4 * k)} ${f(y)}l${f(3.4 * k)} ${f(5.3 * k)}h${f(-6.8 * k)}z`, { fill: ink }) +
    path(
      `M${f(a + 3.7 * k)} ${f(y + 1.4 * k)}l${f(-1.1 * k)} ${f(2 * k)}h${f(0.9 * k)}l${f(-0.6 * k)} ${f(1.6 * k)}l${f(1.6 * k)} ${f(-2.2 * k)}h${f(-0.9 * k)}z`,
      { fill: body },
    ) +
    label(b, y + 5.1 * k, 'CE', { size: 6.4 * k, color: ink, max: 7.7 * k }) +
    label(c, y + 3 * k, 'RoHS', { size: 3.5 * k, color: ink, weight: 600, max: 9 * k }) +
    label(c, y + 5.1 * k, 'COMPLIANT', { size: 1.65 * k, color: ink, max: 9 * k }) +
    // Crossed-out bin with the bar below.
    path(
      `M${f(d + 0.8 * k)} ${f(y - 0.9 * k)}h${f(2.6 * k)}l${f(-0.4 * k)} ${f(3.6 * k)}h${f(-1.8 * k)}z` +
        `M${f(d + 0.5 * k)} ${f(y - 0.9 * k)}h${f(3.2 * k)}M${f(d)} ${f(y - 1.5 * k)}l${f(4.2 * k)} ${f(4.8 * k)}M${f(d + 4.2 * k)} ${f(y - 1.5 * k)}l${f(-4.2 * k)} ${f(4.8 * k)}`,
      { stroke: ink, sw: 0.22 },
    ) +
    box(d + 0.1 * k, y + 4 * k, 4 * k, 1.1 * k, { fill: ink })
  )
}

/** Blue terminal block of the first generation. */
function blueBlock(s: Scene, x: number, y: number, w: number, h: number, xs: number[], cy: number, r: number) {
  return (
    box(x, y, w, h, { fill: '#1C6FBE', r: 0.2, stroke: '#0B0F12', sw: 0.25 }) +
    box(x, y, w, 0.8, { fill: '#000000', opacity: 0.25 }) +
    xs
      .slice(1)
      .map((b, i) => box((xs[i]! + b) / 2 - 0.25, y + 0.3, 0.5, h - 0.8, { fill: '#0C2D50', r: 0.2 }))
      .join('') +
    pinsOf(s)
      .map((p, i) => contact(p, slotted(xs[i]!, cy, r, [-40, 30, -35, -20, -60, 25, -10][i % 7])))
      .join('')
  )
}

function round(s: Scene): string {
  const pm = s.model.id.endsWith('1pm')
  const body = pm ? '#C01F31' : '#0B43C6'
  const ink = pm ? '#EFC4C6' : '#BFD0F4'
  const xs = [10.7, 15.4, 20.2, 25, 29.8]
  const shape = 'M8.2 0H32.8A20.5 20.5 0 0 1 27.6 36H13.4A20.5 20.5 0 0 1 8.2 0Z'
  const nameAt = [8.5, 14, 19.4, 24.6, 30.2]
  return (
    shaped(s, shape, body) +
    path('M8.6 0.7H32.4A19.9 19.9 0 0 1 27.4 35.3H13.6A19.9 19.9 0 0 1 8.6 0.7Z', {
      stroke: '#FFFFFF',
      sw: 0.45,
      opacity: 0.2,
    }) +
    recess(8.1, 2, 24.4, 5, '#101316', 0.3) +
    blueBlock(s, 8.7, 2.5, 23.2, 4.2, xs, 4.9, 1.6) +
    pinsOf(s)
      .map((p, i) => {
        const [name, sign] = p.name.split('(') as [string, string | undefined]
        return (
          label(nameAt[i]!, 9.8, name, { size: 2.4, color: ink, anchor: 'middle', weight: 600 }) +
          label(nameAt[i]! + 1, 9.6, sign ? `(${sign}` : '', { size: 1.3, color: ink, weight: 600 })
        )
      })
      .join('') +
    line(4.4, 10.4, 36.6, 10.4, ink, 0.2) +
    rating(20.5, 12.3, pm ? 'Shelly1PM 110-240V~ /24-60V⎓' : 'Shelly1 v3 110-240V~ /24-60V⎓/12V⎓', {
      size: 1.75,
      color: ink,
      anchor: 'middle',
      weight: 600,
    }) +
    rating(20.5, 14.4, '50/60Hz, 50mA max, relay output 16A', { size: 1.75, color: ink, anchor: 'middle' }) +
    label(19.5, 16.5, 'Shelly®', { size: 1.75, color: ink, anchor: 'middle', weight: 600 }) +
    marks([3.6, 11, 20.4, 31], 17, ink, body) +
    // Covers over the programming contacts and, on the Shelly 1, the jumper for the supply voltage.
    cover(14.2, 31.7, 13.8, 3.2, body, 0.5) +
    group(36.1, 25.3, cover(-1.6, -3.9, 3.2, 7.8, body, 0.5), 28)
  )
}

function black(s: Scene): string {
  const em = s.model.id.endsWith('em')
  const { w, h } = s
  const body = em ? '#433E43' : '#141416'
  const ink = '#C9CED6'
  const xs = em ? [4.3, 9.2, 14.2, 19.1, 24.1, 29, 34] : [4.6, 9.6, 14.6, 19.7, 24.7, 29.7, 34.7]
  const [cut, x0, x1] = em ? [26.8, 9.4, 30] : [27.5, 8, 30.6]
  const at = (m: number) =>
    outline(
      [
        [m, m],
        [w - m, m],
        [w - m, cut],
        [x1, h - m],
        [x0, h - m],
        [m, cut],
      ],
      1,
    )
  const text = (y: number, t: string, size: number, weight = 400) =>
    rating(w / 2, y, t, { size, color: ink, anchor: 'middle', weight })
  return (
    shaped(s, at(0), body) +
    path(at(0.6), { stroke: '#FFFFFF', sw: 0.4, opacity: 0.18 }) +
    box(1.5, 0, 36.3, 6, { fill: '#000000', opacity: 0.5 }) +
    blueBlock(s, 1.8, 0.1, 35.7, 5.5, xs, 3, 1.75) +
    seam(0.4, 6.7, w - 0.4, 6.7) +
    pinsOf(s)
      .map((p, i) => label(xs[i]!, 8.9, p.name, { size: 1.75, color: ink, anchor: 'middle', weight: 600, max: 4.6 }))
      .join('') +
    line(1.8, 9.6, 37.2, 9.6, ink, 0.2) +
    (em
      ? text(12, 'Shelly®EM', 1.9, 600) +
        text(14.4, '~110-240V, 2 channel energy meter', 1.65) +
        text(16.7, 'Relay output: ~110-240V, max 2A', 1.65) +
        text(19, 'www.shelly.cloud', 1.65, 600)
      : text(11.6, 'Shelly®2.5', 1.75, 600) +
        text(13.7, '~110-240V, 2x10A, max 10A per channel', 1.55) +
        text(15.8, '⎓30-50V, 2x10A, max 10A per channel, -20°÷40°C', 1.42) +
        text(18, 'Switch input: up to 50V DC; up to 240V AC', 1.5) +
        text(20.2, 'Shelly® by Allterco Robotics Ltd.', 1.65, 600) +
        label(11.3, 25.1, 'cULus', { size: 1.6, color: ink, anchor: 'middle', weight: 600 }) +
        label(11.3, 27.1, 'LISTED', { size: 1.2, color: ink, anchor: 'middle' })) +
    marks(em ? [3.6, 10.6, 19.4, 29.8] : [2.4, 14, 22.8, 32.4], em ? 21.8 : 22.6, ink, body, 0.88)
  )
}

/** Shelly 3EM on its side, the way its wiring diagram shows it. */
function em3(s: Scene): string {
  const body = '#DEDCD6'
  const ink = '#6E7276'
  const [left, right] = [pinsOf(s, 0), pinsOf(s, 1)]
  const shape =
    'M0 11Q0 5.2 8 5.2H12.4Q13.6 0 21 0H52Q59.4 0 60.6 5.2H65Q73 5.2 73 11V50Q73 57 66 57H56Q54 57 54 55V50H20V55Q20 57 18 57H7Q0 57 0 50Z'
  const slot = (x: number, color: 'green' | 'red') =>
    led(x, 3.5, false, color, { w: 5, h: 0.9, off: color === 'green' ? '#7FA58C' : '#B08583' })
  return (
    // Loop that pulls the clip off the rail.
    box(70, 47.4, 5.6, 7.4, { fill: '#CFCDC7', r: 2.4, stroke: '#7E8488', sw: 0.3 }) +
    box(73, 49.2, 1.4, 3.8, { fill: '#F4F5F6', r: 0.7, stroke: '#7E8488', sw: 0.2 }) +
    shaped(s, shape, body, '#6F757A') +
    // Rail groove between the two feet, seen a little from above.
    box(20.2, 50, 33.6, 3.2, { fill: '#B4B2AC' }) +
    box(20.2, 50, 33.6, 0.8, { fill: '#000000', opacity: 0.25 }) +
    path('M12.8 5.2H60.2', { stroke: '#000000', sw: 0.35, opacity: 0.35 }) +
    path('M12.8 5.7H60.2', { stroke: '#FFFFFF', sw: 0.5, opacity: 0.6 }) +
    path('M17 1Q18.6 0.7 21 0.7H52Q54.4 0.7 56 1', { stroke: '#FFFFFF', sw: 0.5, opacity: 0.75 }) +
    slot(21.5, 'green') +
    slot(51.5, 'red') +
    path('M4 9.6Q4 8.4 8 8.4H65Q69 8.4 69 9.6', { stroke: '#FFFFFF', sw: 0.6, opacity: 0.55 }) +
    path('M0.8 47Q8 48.6 20 48.6H54Q65 48.6 72.2 47', { stroke: '#000000', sw: 0.35, opacity: 0.22 }) +
    path('M20 48.9V55M54 48.9V55', { stroke: '#000000', sw: 0.3, opacity: 0.35 }) +
    left
      .map((p, i) => {
        const y = 11.2 + i * 6.05
        return (
          contact(
            p,
            disc(8.8, y, 2.2, { fill: '#C6C4BE', stroke: '#8D9296', sw: 0.25 }) +
              disc(8.8, y, 1.9, { fill: '#1D5A38' }) +
              slotted(8.8, y, 1.3, i * 20 - 45),
          ) + label(12.8, y + 0.9, p.name, { size: 2.5, color: ink, weight: 600 })
        )
      })
      .join('') +
    right
      .map((p, i) => {
        const y = 13.5 + i * 7.93
        return (
          contact(
            p,
            path(`M73 ${f(y - 2.3)}H71.4Q70 ${f(y - 2.3)} 70 ${f(y)}Q70 ${f(y + 2.3)} 71.4 ${f(y + 2.3)}H73Z`, {
              fill: '#1B1E21',
              stroke: '#6F757A',
              sw: 0.25,
            }) + box(71.2, y - 0.9, 1.8, 1.8, { fill: '#000000', r: 0.5 }),
          ) + label(68, y + 0.9, p.name, { size: 2.5, color: ink, anchor: 'end', weight: 600 })
        )
      })
      .join('')
  )
}

const first: Template = (s) => {
  const kind = s.model.id.split('.').at(-1)!
  if (kind === 'plug-s') return plug(s, 'first')
  if (kind === '3em') return em3(s)
  return kind === 'em' || kind === '2-5' ? black(s) : round(s)
}

/* ---- wall displays: glass from edge to edge ---- */

/** Home screen with tiles; what the real one shows is up to its owner, so no values. */
function home(x: number, y: number, w: number, h: number, lit: boolean, square: boolean) {
  if (!lit) return screen(x, y, w, h, false)
  const gap = 1.3
  const bar = 8.6
  const [cols, rows] = square ? [3, 5] : [6, 4]
  const [cw, ch] = [(w - gap) / cols, (h - bar - gap) / rows]
  const area = (c: number, r: number, tall: number) =>
    [x + gap + c * cw, y + gap + r * ch, cw - gap, tall * ch - gap] as const
  const value = (c: number, r: number) => {
    const [a, b, tw, th] = area(c, r, 1)
    return (
      box(a, b, tw, th, { fill: '#3A4148', r: 1.2 }) +
      box(a + 1.6, b + 1.6, tw * 0.45, 1.1, { fill: '#8E99A2', r: 0.5 }) +
      box(a + tw * 0.45, b + th - 5.4, tw * 0.55 - 1.6, 3.6, { fill: '#EDF1F4', r: 0.8 })
    )
  }
  const tile = (c: number, r: number, on: boolean) => {
    const [a, b, tw, th] = area(c, r, 2)
    const ink = on ? '#39424A' : '#C9D1D7'
    return (
      box(a, b, tw, th, { fill: on ? '#DDE2E6' : '#2A3036', r: 1.2 }) +
      // A light bulb.
      disc(a + tw / 2, b + th * 0.24, th * 0.11, { stroke: ink, sw: 0.55 }) +
      box(a + tw / 2 - th * 0.045, b + th * 0.36, th * 0.09, th * 0.06, { fill: ink, r: 0.3 }) +
      box(a + tw * 0.22, b + th * 0.5, tw * 0.56, 1.1, { fill: ink, opacity: 0.7, r: 0.5 }) +
      box(a + 1.8, b + th * 0.68, tw - 3.6, th * 0.22, { fill: on ? '#FFFFFF' : '#414A52', r: 1 })
    )
  }
  const weather = (c: number, r: number, tall: number) => {
    const [a, b, tw, th] = area(c, r, tall)
    const [cx, cy] = [a + tw / 2, b + th * 0.36]
    return (
      box(a, b, tw, th, { fill: '#5C7F9C', r: 1.2 }) +
      box(a + 1.8, b + 2, tw * 0.5, 1.1, { fill: '#FFFFFF', opacity: 0.8, r: 0.5 }) +
      disc(cx + 1.8, cy - 1.6, 2.2, { fill: '#F2C94C' }) +
      disc(cx - 1.6, cy + 0.2, 1.9, { fill: '#F4F6F8' }) +
      disc(cx + 1.2, cy + 0.5, 1.6, { fill: '#F4F6F8' }) +
      box(cx - 3.4, cy + 0.4, 6.2, 1.8, { fill: '#F4F6F8', r: 0.9 }) +
      box(cx - tw * 0.22, b + th * 0.54, tw * 0.44, 3.4, { fill: '#FFFFFF', opacity: 0.9, r: 0.8 }) +
      box(cx - tw * 0.3, b + th * 0.72, tw * 0.6, 1.1, { fill: '#FFFFFF', opacity: 0.6, r: 0.5 })
    )
  }
  const tiles = square
    ? each(3, (i) => value(i, 0)) +
      tile(0, 1, false) +
      tile(1, 1, true) +
      tile(0, 3, true) +
      tile(1, 3, true) +
      weather(2, 1, 4)
    : each(4, (i) => value(0, i)) +
      weather(1, 0, 4) +
      each(4, (i) => tile(2 + i, 0, i === 1 || i === 2) + tile(2 + i, 2, i === 0 || i === 3))
  const nav = y + h - bar / 2
  return part(
    'screen',
    box(x, y, w, h, { fill: '#101316' }) +
      tiles +
      disc(x + w / 2 - 3.4, nav, 2.9, { fill: '#2468C6' }) +
      path(`M${f(x + w / 2 - 5)} ${f(nav + 0.1)}l1.6-1.5 1.6 1.5h-0.5v1.3h-2.2v-1.3z`, { fill: '#FFFFFF' }) +
      disc(x + w / 2 + 3.8, nav, 2.9, { fill: '#2A3036' }) +
      disc(x + w / 2 + 3.8, nav, 1, { stroke: '#C9D1D7', sw: 0.5 }) +
      box(x + w - 13, nav - 1.3, 11, 2.6, { fill: '#EDF1F4', opacity: 0.85, r: 0.8 }),
  )
}

const wallDisplay: Template = (s) => {
  const { w, h } = s
  const square = w === h || w < 100
  const r = square ? 3 : 4.5
  const [sw, sh] = square ? [71.8, 71.8] : [156.8, 78.4]
  const x = square ? (w - sw) / 2 : 7.4
  const y = (h - sh) / 2
  s.shadow.r = r
  return (
    box(0, 0, w, h, { fill: '#2B2F33', r, stroke: '#0B0F12', sw: 0.35 }) +
    box(0.6, 0.6, w - 1.2, h - 1.2, { fill: '#0B0C0E', r: r - 0.5, stroke: '#6B747B', sw: 0.2 }) +
    path(`M${f(w * 0.7)} 0.8H${f(w - r)}Q${f(w - 0.8)} 0.8 ${f(w - 0.8)} ${f(r)}V${f(h * 0.4)}Z`, {
      fill: '#FFFFFF',
      opacity: 0.05,
    }) +
    home(x, y, sw, sh, s.lamps.power, square) +
    (square
      ? ''
      : disc(3.5, h / 2 - 1.5, 0.55, { fill: '#1E2327', stroke: '#4A5258', sw: 0.15 }) +
        disc(3.5, h / 2 + 1.4, 0.35, { fill: '#1E2327', stroke: '#4A5258', sw: 0.15 }))
  )
}

export const shelly: Record<string, Template> = {
  'shelly-pro': (s) => (s.w > 30 ? proWide(s) : slim(s)),
  'shelly-pro-em': slim,
  'shelly-gen4': flush('Gen4'),
  'shelly-gen3': flush('Gen3'),
  'shelly-plus': (s) => (s.model.id.endsWith('uni') ? uni(s) : plug(s, 'plain')),
  'shelly-gen1': first,
  'shelly-wall-display': wallDisplay,
}
