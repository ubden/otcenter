import { box, disc, each, housing, label, lcd, led, path, type Scene, screen, type Template } from './kit.ts'

const PETROL = '#009999'
const TURQUOISE = '#7FD0CE'
const STEEL_BLUE = '#7590A3'
const BLACK = '#17191B'
const INK = '#30373C'
const WHITE = '#F2F5F6'
/** Function and digit keys, then system keys. */
const KEY = '#E3E5E6'
const SYSTEM = '#9DB0C2'

interface Area {
  x: number
  y: number
  w: number
  h: number
}
/** Left, right, top and bottom edge in percent of the front. */
type Pct = readonly [number, number, number, number]
type Point = readonly [number, number]
type Title = readonly [number, number, number]

const area = ({ w, h }: Scene, [x1, x2, y1, y2]: Pct): Area => ({
  x: (w * x1) / 100,
  y: (h * y1) / 100,
  w: (w * (x2 - x1)) / 100,
  h: (h * (y2 - y1)) / 100,
})
const grow = (a: Area, x: number, top = x, bottom = top): Area => ({
  x: a.x - x,
  y: a.y - top,
  w: a.w + 2 * x,
  h: a.h + top + bottom,
})
const field = (a: Area, fill: string, r = 1) => box(a.x, a.y, a.w, a.h, { fill, r })
const outline = (a: Area, stroke: string, sw = 0.4, r = 1) => box(a.x, a.y, a.w, a.h, { stroke, sw, r })

/** Splits an area into even cells; `gx` and `gy` are the gaps between them. */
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

/** Visible picture in its true size, from the diagonal and the pixels of the model. */
function picture({ w, h, model }: Scene, [cx, cy]: Point): Area {
  const inches = model.screen?.inches ?? 5.7
  const ratio = (model.screen?.px_width ?? 4) / (model.screen?.px_height ?? 3)
  const ph = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.95) / (ph * ratio), (h * 0.9) / ph)
  const a = { w: ph * ratio * k, h: ph * k }
  return { x: (w * cx) / 100 - a.w / 2, y: (h * cy) / 100 - a.h / 2, ...a }
}

/** `blue` is the blue mode glass of the old monochrome types. */
const show = (s: Scene, a: Area, o: { mono?: boolean; blue?: boolean; accent?: string } = {}) =>
  screen(a.x, a.y, a.w, a.h, s.lamps.power, o) +
  (o.blue && s.lamps.power ? box(a.x, a.y, a.w, a.h, { fill: '#1E4FA8', opacity: 0.42 }) : '')

/** The petrol maker's label (left blank) and the product line. Both keep their size on every front from 7 inch up. */
function header(s: Scene, left: number, right: number, cy: number, text: string, color: string) {
  const k = Math.max(0.65, Math.min(1, s.w / 214))
  return (
    box(left, cy - 3.9 * k, 30 * k, 7.8 * k, { fill: PETROL, r: 0.5 }) +
    box(left, cy - 3.9 * k, 30 * k, 0.5, { fill: '#FFFFFF', opacity: 0.25 }) +
    label(right, cy + 2 * k, text, { size: 5.4 * k, color, anchor: 'end', max: right - left - 36 * k })
  )
}

/** The header of the newer fronts: in line with the picture and centred in the strip above it. */
const titleOver = (s: Scene, a: Area, top: number, color = WHITE) =>
  header(s, a.x, a.x + a.w, (top + a.y) / 2, 'SIMATIC HMI', color)

/** The header of the older fronts, placed in percent: left, right and height. */
const titleAt = ({ w, h }: Scene, [x1, x2, y]: Title) => [(w * x1) / 100, (w * x2) / 100, (h * y) / 100] as const

/** The word TOUCH, read from top to bottom. */
function touchMark(a: Area, color: string) {
  const size = Math.min(a.w / 0.74, a.h / 3.6)
  return label(a.x + (a.w - size * 0.72) / 2, a.y, 'TOUCH', { size, color, rotate: 90 })
}

/** Key with the small dark lamp window in its corner. The lamp is never lit: its state is not read. */
function fKey(a: Area, name: string, fill = KEY) {
  const d = Math.min(a.w, a.h)
  return (
    box(a.x + 0.25, a.y + 0.5, a.w, a.h, { fill: '#000000', r: d * 0.08, opacity: 0.3 }) +
    box(a.x, a.y, a.w, a.h, { fill, r: d * 0.08, stroke: '#2B3136', sw: 0.25 }) +
    box(a.x + d * 0.1, a.y + d * 0.1, d * 0.28, d * 0.28, { fill: '#2A3034', r: 0.3 }) +
    label(a.x + a.w - d * 0.12, a.y + a.h - d * 0.16, name, {
      size: Math.min(d * 0.32, 4.6),
      anchor: 'end',
      color: INK,
      max: a.w - d * 0.2,
    })
  )
}
const fKeys = (list: Area[], first = 1) => list.map((a, i) => fKey(a, `F${first + i}`)).join('')

/** Keeps a key inside its cell from getting wider than it is high. */
const squarish = (a: Area, most = 1.15): Area => {
  const w = Math.min(a.w, a.h * most)
  const h = Math.min(a.h, a.w * most)
  return { x: a.x + (a.w - w) / 2, y: a.y + (a.h - h) / 2, w, h }
}

const ARROWS: Record<string, [turn: number, heads: number]> = {
  up: [0, 1],
  right: [90, 1],
  down: [180, 1],
  left: [270, 1],
  pgup: [0, 2],
  pgdn: [180, 2],
}
const LETTERS = ['', '', 'ABC', 'DEF', 'GHI', 'JKL', 'MNO', 'PQRS', 'TUV', 'WXYZ']

function padKey(a: Area, name: string, letters = false) {
  const digit = /^\d$/.test(name)
  const fill =
    name === 'ACK' ? '#F2D21B' : name === 'ENTER' ? '#1FAF54' : digit || /^[.()]|^\+/.test(name) ? KEY : SYSTEM
  const cx = a.x + a.w / 2
  const cy = a.y + a.h / 2
  const d = Math.min(a.w, a.h)
  const arrow = ARROWS[name]
  const sub = letters && digit ? LETTERS[Number(name)] : ''
  const size = digit ? d * 0.46 : name.length === 1 ? d * 0.5 : Math.min(d * 0.32, 4.4)
  return (
    box(a.x + 0.2, a.y + 0.45, a.w, a.h, { fill: '#000000', r: d * 0.1, opacity: 0.3 }) +
    box(a.x, a.y, a.w, a.h, { fill, r: d * 0.1, stroke: '#2B3136', sw: 0.2 }) +
    (arrow
      ? `<g transform="translate(${cx.toFixed(2)} ${cy.toFixed(2)}) rotate(${arrow[0]}) scale(${(d * 0.22).toFixed(3)})">${each(
          arrow[1],
          (i) => {
            const y = arrow[1] === 1 ? -0.7 : -1.2 + i * 1.2
            return path(`M0 ${y}L1 ${y + 1.2}H-1Z`, { fill: INK })
          },
        )}</g>`
      : label(cx, cy + size * 0.36 - (sub ? d * 0.12 : 0), name, {
          size,
          anchor: 'middle',
          color: name === 'ENTER' ? '#FFFFFF' : INK,
          weight: digit ? 400 : 600,
          max: a.w - 2.2,
        }) +
        label(cx, a.y + a.h - d * 0.12, sub ?? '', { size: d * 0.2, anchor: 'middle', color: INK, max: a.w - 1.2 }))
  )
}

/** Key block row by row. An empty name leaves a hole and an empty row makes a small gap. */
function keyPad(a: Area, rows: string[][], letters = false) {
  const columns = Math.max(...rows.map((r) => r.length))
  const unit = a.h / rows.reduce((sum, r) => sum + (r.length ? 1 : 0.35), 0)
  const step = a.w / columns
  let y = a.y
  return rows
    .map((row) => {
      const at = y
      y += unit * (row.length ? 1 : 0.35)
      return row
        .map((name, i) =>
          name
            ? padKey(
                squarish({ x: a.x + (i + 0.07) * step, y: at + unit * 0.07, w: step * 0.86, h: unit * 0.86 }),
                name,
                letters,
              )
            : '',
        )
        .join('')
    })
    .join('')
}

const DIGITS = [
  ['7', '8', '9'],
  ['4', '5', '6'],
  ['1', '2', '3'],
  ['0', '.', '+/-'],
]

/** Lower half of the upright key panels: digits, arrows, page keys and the right column. */
const padBelow = (s: Scene, top: number, bottom: string[]) =>
  keyPad(area(s, [8, 38, top, 97]), DIGITS) +
  keyPad(area(s, [42, 69, top, 86.5]), [
    ['', 'up', ''],
    ['left', '', 'right'],
    ['', 'down', ''],
  ]) +
  keyPad(area(s, [71, 80, top + 4, 82]), [['pgup'], ['pgdn']]) +
  keyPad(area(s, [82, 92, top, 97]), [['HELP'], ['ESC'], ['ACK'], ['ENTER']]) +
  keyPad(area(s, [40, 80, 88, 97]), [bottom])

// ---------------------------------------------------------------- old families

interface OldFace {
  edge?: string
  face?: string
  name?: string
  /** Darker strips on the left and right side, in percent. */
  strips?: number
}

/** Body of the panels before Comfort: a frame and a face inside a thin dark line. */
function oldBody(s: Scene, o: OldFace) {
  const { w, h } = s
  const { edge = '#C4C6C8', face = '#D4D6D8', strips = 0 } = o
  const side = (w * strips) / 100
  const inner = strips ? { x: side, y: 2.2, w: w - 2 * side, h: h - 4.4 } : { x: 4, y: 4, w: w - 8, h: h - 8 }
  return (
    housing(0, 0, w, h, edge, 3) +
    (strips
      ? each(2, (i) => box(i ? w - side : 0.6, 2.2, side - 0.6, h - 4.4, { fill: '#000000', opacity: 0.09, r: 1.5 }))
      : '') +
    field(inner, face, 1.6) +
    outline(inner, '#3A4146', 0.35, 1.6)
  )
}

interface OldTouch extends OldFace {
  field: Pct
  centre: Point
  touch?: Pct
  touchColor?: string
  keys?: { y: Point; count: number }
  title: Title
  titleColor?: string
  mono?: boolean
  blue?: boolean
}

function oldTouch(s: Scene, o: OldTouch) {
  const a = picture(s, o.centre)
  const row = o.keys && { x: a.x, y: (s.h * o.keys.y[0]) / 100, w: a.w, h: (s.h * (o.keys.y[1] - o.keys.y[0])) / 100 }
  return (
    oldBody(s, o) +
    field(area(s, o.field), TURQUOISE, 1.5) +
    outline(area(s, o.field), '#2F5F5E', 0.3, 1.5) +
    field(grow(a, 1.2), BLACK, 0.8) +
    show(s, a, o) +
    (row && o.keys ? fKeys(cells(row, o.keys.count, 1, Math.min(8, a.w * 0.045)).map((c) => squarish(c, 1.5))) : '') +
    header(s, ...titleAt(s, o.title), o.name ?? 'SIMATIC PANEL', o.titleColor ?? INK) +
    (o.touch ? touchMark(area(s, o.touch), o.touchColor ?? '#5FB9B6') : '')
  )
}

interface OldKeys extends OldFace {
  fields: Pct[]
  centre: Point
  /** Columns beside the screen: left edges, width, height range and keys in each. */
  side: { x: Point; w: number; y: Point; count: number }
  rows: { at: Pct; columns: number; count: number; ends?: boolean }
  title: Title
  pad?: Pct
  keys?: string[][]
  slots?: boolean
  blue?: boolean
}

/** 5 columns: digits with letters, system keys, arrows, and the ACK and ENTER column. */
const OLD_PAD = [
  ['7', '8', '9', 'INS', 'DEL'],
  ['4', '5', '6', 'A-Z', 'BSP'],
  ['1', '2', '3', '(', ')'],
  ['0', '.', '+/-', 'HOME', 'END'],
  [],
  ['TAB', 'SHIFT', 'CTRL', 'ALT', 'SPC'],
  [],
  ['pgup', '', 'up', '', 'HELP'],
  ['pgdn', 'left', '', 'right', 'ESC'],
  ['', '', 'down', '', 'ACK'],
  ['', '', '', '', 'ENTER'],
]

/**
 * Key panels of the old families. The keys that touch the screen are the soft
 * keys F1, F2, ... with odd numbers on the left; the others are K1, K2, ...
 */
function oldKeys(s: Scene, o: OldKeys) {
  const { side, rows } = o
  const a = picture(s, o.centre)
  const column = (k: 0 | 1, y: Point, count: number) =>
    cells(area(s, [side.x[k], side.x[k] + side.w, y[0], y[1]]), 1, count, 0, 2.6).map((c) => squarish(c))
  const lower = cells(area(s, rows.at), rows.columns, rows.count, 2.6).map((c) => squarish(c))
  const ends = ([0, 1] as const).map((k) => (rows.ends ? column(k, [rows.at[2], rows.at[3]], rows.count) : []))
  let extra = 0
  const kKey = (c: Area | undefined) => (c ? fKey(c, `K${++extra}`) : '')
  return (
    oldBody(s, o) +
    (o.slots
      ? each(4, (i) => {
          const cy = s.h * (i < 2 ? 0.15 : 0.85)
          return i % 2
            ? path(`M${s.w} ${cy - 3.5}h-5a3.5 3.5 0 0 0 0 7h5Z`, { fill: '#2A2F33' })
            : path(`M0 ${cy - 3.5}h5a3.5 3.5 0 0 1 0 7h-5Z`, { fill: '#2A2F33' })
        })
      : '') +
    o.fields.map((f) => field(area(s, f), TURQUOISE, 1.5)).join('') +
    field(grow(a, 1.4), BLACK, 0.8) +
    show(s, a, o) +
    ([0, 1] as const)
      .map((k) =>
        column(k, side.y, side.count)
          .map((c, i) => fKey(c, `F${2 * i + k + 1}`))
          .join(''),
      )
      .join('') +
    each(rows.count, (r) => {
      const row = lower.slice(r * rows.columns, (r + 1) * rows.columns)
      const middle = r ? '' : fKeys(row, 2 * side.count + 1)
      return kKey(ends[0]?.[r]) + (r ? row.map(kKey).join('') : middle) + kKey(ends[1]?.[r])
    }) +
    (o.pad ? keyPad(area(s, o.pad), o.keys ?? OLD_PAD, true) : '') +
    header(s, ...titleAt(s, o.title), o.name ?? 'SIMATIC PANEL', INK)
  )
}

const SIX_INCH: OldTouch = {
  strips: 6.5,
  field: [16, 84, 17, 83],
  centre: [50, 50],
  touch: [85.5, 92, 18, 47],
  title: [8.5, 91.5, 9],
}
const TEN_INCH: OldTouch = {
  field: [14, 86, 14, 86],
  centre: [50, 50],
  touch: [87.5, 93, 14.5, 38],
  title: [6, 93.5, 8.2],
}
const OP_SIX: OldKeys = {
  fields: [[7.8, 67.2, 11, 74.2]],
  centre: [37, 40],
  side: { x: [8.6, 61.4], w: 5, y: [17, 52], count: 4 },
  rows: { at: [18, 56, 65, 83.6], columns: 6, count: 2, ends: true },
  title: [8, 67, 6.6],
  pad: [70.5, 95, 9, 93],
}
const OP_TEN: OldKeys = {
  fields: [[9, 68, 10, 75]],
  centre: [38.5, 38.8],
  side: { x: [10, 62.6], w: 4.6, y: [11.6, 63], count: 6 },
  rows: { at: [16.6, 60.4, 67.6, 90], columns: 8, count: 3 },
  title: [9.2, 67.5, 6],
  pad: [71, 93.5, 12, 91],
  slots: true,
}

/** Grey key of the small membrane panels; the second function stands small in the corner. */
function foilKey(a: Area, name: string, second = '') {
  const fill = name === 'ACK' ? '#F6C945' : name === 'ENTER' ? '#2DB46A' : '#96979B'
  const digit = /^[\d.,]$/.test(name)
  const arrow = ARROWS[name]
  const words = name.split(' ')
  const size = digit ? 4.4 : 3.1
  const cx = a.x + a.w / 2
  const cy = a.y + a.h / 2 + (second ? 0.8 : 0)
  return (
    box(a.x, a.y, a.w, a.h, { fill, r: 0.5, stroke: '#7D7E82', sw: 0.2 }) +
    (arrow
      ? path(
          name === 'up'
            ? `M${cx} ${cy - 3}l3 5.4h-6Z`
            : name === 'down'
              ? `M${cx} ${cy + 3}l3 -5.4h-6Z`
              : name === 'left'
                ? `M${cx - 3} ${cy}l5.4 -3v6Z`
                : `M${cx + 3} ${cy}l-5.4 -3v6Z`,
          { fill: INK },
        )
      : words
          .map((word, i) =>
            label(cx, cy + size * 0.36 + (i - (words.length - 1) / 2) * 3.8, word, {
              size,
              anchor: 'middle',
              color: name === 'SHIFT' ? WHITE : INK,
              max: a.w - 1.4,
            }),
          )
          .join('')) +
    label(a.x + a.w - 0.9, a.y + 2.7, second, { size: 2.1, anchor: 'end', color: WHITE, max: a.w - 1.8 })
  )
}

/** Function key with its dark name tab. Only the K keys have a lamp; its state is not read. */
const tabKey = (x: number, y: number, d: number, name: string) =>
  box(x, y, d, d, { fill: '#96979B', r: 0.5, stroke: '#7D7E82', sw: 0.2 }) +
  box(x, y - d * 0.17, d * 0.4, d * 0.42, { fill: '#3A3F44', r: 0.3 }) +
  label(x + d * 0.06, y + d * 0.01, name, { size: d * 0.17, color: WHITE }) +
  (name.startsWith('K') ? box(x + d * 0.07, y + d * 0.07, d * 0.14, d * 0.14, { fill: '#6A7076' }) : '')

const grid = (x: number, y: number, pitch: number, d: number, rows: (string | [string, string])[][]) =>
  rows
    .map((row, r) =>
      row
        .map((key, c) => {
          const [name, second] = typeof key === 'string' ? [key, ''] : key
          return name ? foilKey({ x: x + c * pitch, y: y + r * pitch, w: d, h: d }, name, second) : ''
        })
        .join(''),
    )
    .join('')

/** OP 73 lies flat with 8 system keys; OP 77 stands upright with a digit block. Places in mm. */
const panels70: Template = (s) => {
  const { w, h, lamps } = s
  const flat = w > h
  const glass = flat ? { x: 24, y: 22, w: 81.8, h: 25.4 } : { x: 23, y: 23.8, w: 104, h: 42.6 }
  const blue = flat ? { x: 21.3, y: 39, w: 87.2, h: 17.7 } : { x: 18.7, y: 55.7, w: 112.2, h: 21.8 }
  const text = flat ? ['LINE 1', 'TEMP   72 C', 'RUN'] : ['LINE 1', 'TEMP   72 C', 'LEVEL  48 %', 'RUN']
  return (
    oldBody(s, { strips: 5.4, edge: '#C2C0BE', face: '#D2D0CD' }) +
    field(blue, TURQUOISE, 0.6) +
    lcd(glass.x + 0.8, glass.y + 0.8, glass.w - 1.6, glass.h - 1.6, text, lamps.power, {
      back: '#A9BC4E',
      ink: '#25301A',
    }) +
    (flat
      ? each(4, (i) => tabKey(27.8 + i * 20.1, 51.6, 14.2, `F${i + 1}`)) +
        grid(110.4, 12.8, 15.1, 14.3, [
          [
            ['left', 'DEL'],
            ['right', 'INS'],
          ],
          [
            ['up', 'TAB'],
            ['ESC', 'HELP'],
          ],
          [['down', '+/-'], 'ACK'],
          ['SHIFT', 'ENTER'],
        ])
      : each(
          4,
          (i) => tabKey(29 + i * 25.6, 70.8, 15.3, `F${i + 1}`) + tabKey(29 + i * 25.6, 90.6, 15.3, `K${i + 1}`),
        ) +
        path('M129.4 82l1.7 3h-3.4Z', { fill: '#E8C22E', stroke: INK, sw: 0.2 }) +
        led(129.4, 87.6, false, 'yellow', { w: 2.4, h: 2.4 }) +
        label(129.4, 94.6, 'HELP', { size: 2, anchor: 'middle', color: INK }) +
        led(129.4, 97.4, false, 'green', { w: 2.4, h: 2.4 }) +
        grid(15.6, 110.7, 16, 15, [
          [['7', 'E'], ['8', 'F'], '9'],
          [['4', 'C'], ['5', 'D'], '6'],
          [['1', 'A'], ['2', 'B'], '3'],
          [
            ['.', 'HOME'],
            ['0', 'END'],
            [',', '+/-'],
          ],
        ]) +
        grid(68.7, 108.8, 16.05, 15, [
          ['', 'up', ''],
          ['left', '', 'right'],
          ['', 'down', ''],
        ]) +
        grid(68.7, 158.8, 16.05, 15, [['SHIFT', 'INS DEL', 'TAB']]) +
        grid(118.7, 108.8, 16.05, 15, [['HELP'], ['ESC'], ['ACK']]) +
        foilKey({ x: 117.6, y: 157.6, w: 17.2, h: 17.2 }, 'ENTER')) +
    header(s, 9.6, w - 9.4, flat ? 8.3 : 9.8, 'SIMATIC PANEL', INK)
  )
}

const panels170: Template = (s) =>
  s.param('keys', false)
    ? oldKeys(s, {
        blue: true,
        fields: [
          [12, 88, 8.4, 49.5],
          [21, 79, 40, 57.8],
        ],
        centre: [50, 30],
        side: { x: [14.4, 79.4], w: 6.2, y: [13.5, 46.5], count: 4 },
        rows: { at: [24, 76, 50.4, 65], columns: 6, count: 2, ends: true },
        title: [12.5, 87.5, 4.8],
        pad: [11, 89, 68.4, 95],
        keys: [
          ['7', '8', '9', 'INS', 'DEL', 'pgup', 'up', '', 'HELP'],
          ['4', '5', '6', '+/-', 'BSP', 'left', 'HOME', 'right', 'ESC'],
          ['1', '2', '3', '.', 'A-Z', 'pgdn', 'down', 'END', 'ACK'],
          ['0', '(', ')', 'TAB', 'SHIFT', 'CTRL', 'ALT', 'SPC', 'ENTER'],
        ],
      })
    : oldTouch(s, { ...SIX_INCH, strips: 0, title: [6, 94, 9], blue: true })

const panels177: Template = (s) => {
  const keys = s.param<string>('keys', 'none')
  if (keys === 'four') {
    return oldTouch(s, {
      edge: '#A49CA0',
      face: '#B4AEB1',
      field: [10.5, 89.5, 12, 88.5],
      centre: [50, 40],
      keys: { y: [71, 86], count: 4 },
      title: [10.5, 89.5, 6.8],
    })
  }
  if (keys === 'full') {
    return (
      oldKeys(s, {
        strips: 6.5,
        fields: [
          [9.6, 90.4, 9.6, 52],
          [21.5, 78.5, 46, 72.4],
        ],
        centre: [50, 37.4],
        side: { x: [12.4, 80.6], w: 7, y: [15, 50], count: 4 },
        rows: { at: [24.6, 75.4, 63.6, 90], columns: 6, count: 3, ends: true },
        title: [9.6, 90.4, 5.4],
      }) + label(s.w * 0.738, s.h * 0.146, 'TOUCH', { size: 7.4, color: '#F2F8F8', anchor: 'end' })
    )
  }
  return oldTouch(s, { ...SIX_INCH, blue: /177A/.test(s.model.name) })
}

const panels270: Template = (s) => {
  const wide = s.w > 320
  if (s.param('keys', false)) return oldKeys(s, wide ? OP_TEN : OP_SIX)
  return oldTouch(s, wide ? TEN_INCH : { ...SIX_INCH, strips: 0, title: [6, 94, 9] })
}

const panels277: Template = (s) =>
  s.param('keys', false) ? oldKeys(s, { ...OP_SIX, face: '#CED2D5' }) : oldTouch(s, SIX_INCH)

const MULTI: OldFace = { edge: '#A3ADA6', face: '#CDD2CF', name: 'SIMATIC MULTI PANEL' }

const mp277: Template = (s) => {
  const wide = s.w > 400 || (s.w > 300 && !s.param('keys', false))
  if (!s.param('keys', false)) {
    return wide
      ? oldTouch(s, { ...TEN_INCH, ...MULTI })
      : oldTouch(s, {
          ...MULTI,
          field: [14.5, 85.5, 13.5, 86.5],
          centre: [50, 50],
          touch: [87, 92.6, 14, 45],
          title: [6, 93.5, 7.6],
        })
  }
  const rows = { columns: s.param('f_columns', 8), count: s.param('f_rows', 2) }
  const count = s.param('f_left', 5)
  return wide
    ? oldKeys(s, {
        ...OP_TEN,
        ...MULTI,
        side: { ...OP_TEN.side, count },
        rows: { ...rows, at: OP_TEN.rows.at },
      })
    : oldKeys(s, {
        ...MULTI,
        fields: [[7.4, 68.6, 11, 79.6]],
        centre: [38, 41],
        side: { x: [8.6, 62.6], w: 4.8, y: [13, 61], count },
        rows: { ...rows, at: [16.4, 59.6, 70.6, 89] },
        title: [7.6, 68.4, 6.2],
        pad: [71, 94, 11, 91],
      })
}

const mp377: Template = (s) => {
  if (s.param('keys', false)) {
    return oldKeys(s, {
      ...MULTI,
      fields: [[5.8, 71.4, 10, 82.9]],
      centre: [38.6, 43],
      side: { x: [6.8, 66.2], w: 4, y: [12.6, 70], count: 8 },
      rows: { at: [13, 64.2, 75, 90.4], columns: 10, count: 2 },
      title: [6, 71.2, 6],
      pad: [73, 94.6, 12, 91],
      slots: true,
    })
  }
  const a = picture(s, [50, 50])
  const { w, h } = s
  const rim = grow(a, 5)
  const big = w > 450
  return (
    oldBody(s, MULTI) +
    field(rim, TURQUOISE, 1.5) +
    outline(rim, '#59646A', 0.6, 1.5) +
    outline(grow(a, 2.4), '#59646A', 0.5) +
    field(grow(a, 1.2), BLACK, 0.8) +
    show(s, a) +
    header(s, w * 0.06, w * 0.94, (a.y - 5) * 0.56, 'SIMATIC MULTI PANEL', INK) +
    (big ? '' : touchMark({ x: a.x + a.w + 7, y: a.y, w: w - a.x - a.w - 14, h: h * 0.19 }, '#5FB9B6'))
  )
}

// ---------------------------------------------------------------- Basic Panels

const DARK_BASIC: OldFace = { edge: '#6E7074', face: '#7B7E82', strips: 5 }

const basic1: Template = (s) => {
  const { w, param } = s
  const count = param('f_keys', 0)
  const layout = param<string>('layout', 'ktp600')
  const mono = /mono/i.test(s.model.name)
  if (layout === 'kp300') {
    const a = picture(s, [39, 34.5])
    return (
      oldBody(s, { edge: '#B9BCBF', face: '#C9CCCE', strips: 5 }) +
      field(grow(a, 5), TURQUOISE, 1.5) +
      field(grow(a, 1.6), BLACK, 0.8) +
      show(s, a, { mono: true }) +
      fKeys(cells(area(s, [12, 66, 57.5, 90]), Math.ceil(count / 2) || 5, 2, 2.4).map((c) => squarish(c, 1.4))) +
      keyPad(area(s, [68.5, 92.5, 14, 47]), [
        ['', 'up', ''],
        ['left', '', 'right'],
        ['', 'down', ''],
      ]) +
      keyPad(area(s, [69, 92, 50, 91]), [
        ['TAB', 'ESC'],
        ['DEL', 'ACK'],
        ['HELP', 'ENTER'],
      ]) +
      header(s, ...titleAt(s, [12, 92, 8]), 'SIMATIC PANEL', INK)
    )
  }
  if (layout === 'kp400') {
    const a = picture(s, [50, 26])
    return (
      oldBody(s, DARK_BASIC) +
      field(area(s, [16, 84, 8.6, 60.5]), TURQUOISE, 1.5) +
      field(grow(a, 1.4), BLACK, 0.8) +
      show(s, a) +
      fKeys(cells(area(s, [19, 81, 42.6, 59.4]), Math.ceil(count / 2) || 4, 2, 5, 2.4).map((c) => squarish(c, 1.5))) +
      padBelow(s, 63.5, ['TAB', 'DEL', 'SHIFT', 'A-Z']) +
      header(s, ...titleAt(s, [16, 84, 4.8]), 'SIMATIC PANEL', WHITE)
    )
  }
  const layouts: Record<string, OldTouch> = {
    'ktp400-mono': {
      field: [16, 82.6, 11, 88.5],
      centre: [49.3, 41],
      touch: [84, 92, 13, 55],
      keys: { y: [71.5, 86], count },
      title: [16, 92, 6],
    },
    ktp400: {
      field: [9.6, 90.4, 11, 88.5],
      centre: [48.6, 39],
      touch: [85, 89.8, 17, 52],
      touchColor: '#3F6E6C',
      keys: { y: [71, 86], count },
      title: [9.6, 90.4, 6],
    },
    ktp600: {
      field: [16.6, 83.4, 10.6, 91],
      centre: [50, 44.6],
      touch: [84.6, 92, 11, 44],
      keys: { y: [77.6, 88.6], count },
      title: [16.6, 92, 6],
    },
    ktp1000: {
      field: [15.6, 84.4, 16.5, 91],
      centre: [50, 48.4],
      touch: [86, 92.4, 17.5, 46],
      keys: { y: [80.6, 88.6], count },
      title: [15.6, 92.4, 9],
    },
    tp1500: {
      field: [10.2, 89.8, 10.8, 89.2],
      centre: [50, 50],
      touch: [91, 95, 11.5, 31],
      title: [10.2, 89.8, 6],
    },
  }
  const o = layouts[layout] ?? layouts.ktp600!
  return oldTouch(s, { ...DARK_BASIC, strips: w > 380 ? 3.6 : 5, titleColor: WHITE, mono, ...o })
}

/** Function key of the second generation: only a white corner line and its name on the foil. */
const cornerKey = (a: Area, name: string) =>
  field(a, '#7F98AA', 1.2) +
  path(
    `M${(a.x + 1.2).toFixed(2)} ${(a.y + a.h * 0.5).toFixed(2)}V${(a.y + 1.2).toFixed(2)}H${(a.x + a.w * 0.5).toFixed(2)}`,
    { stroke: WHITE, sw: 0.7 },
  ) +
  label(a.x + 2.6, a.y + 1.6 + Math.min(4.2, a.h * 0.32), name, {
    size: Math.min(4.2, a.h * 0.32),
    color: WHITE,
    max: a.w - 4,
  })

const basic2: Template = (s) => {
  const { w, h } = s
  const wide = w > 300
  const small = w < 200
  const a = picture(s, small ? [50, 43.5] : wide ? [49.6, 47.2] : w > 240 ? [50, 46.4] : [50, 45.6])
  const f = area(s, wide ? [7, 93, 3, 95] : [8, 92, small ? 4 : 3, 95])
  const keyTop = a.y + a.h + Math.max(4.5, h * 0.03)
  const count = Math.max(1, s.param('f_keys', 8))
  const row = { x: a.x, y: keyTop, w: a.w, h: f.y + f.h - keyTop - 2.5 }
  return (
    housing(0, 0, w, h, '#9A9BA0', 3.5) +
    box(1.8, 1.8, w - 3.6, h - 3.6, { stroke: '#FFFFFF', sw: 0.5, r: 2.4, opacity: 0.35 }) +
    field(f, '#6E8799', 2) +
    outline(f, '#3F4E59', 0.35, 2) +
    field(grow(a, 2.4), BLACK, 1) +
    show(s, a) +
    cells(row, count, 1, 2.4)
      .map((c, i) => cornerKey(c, `F${i + 1}`))
      .join('') +
    titleOver(s, a, f.y - 2.4) +
    touchMark({ x: a.x + a.w + 4, y: a.y, w: f.x + f.w - a.x - a.w - 5.6, h: wide ? h * 0.13 : h * 0.27 }, '#A9BECC')
  )
}

// ---------------------------------------------------------------- Comfort Panels

const ALU = '#A9ABAC'

const comfortPad = (narrow: boolean) =>
  narrow
    ? [
        ...DIGITS,
        [],
        ['INS', 'DEL', 'A-Z'],
        ['TAB', 'CTRL', 'ALT'],
        ['SHIFT', 'HELP', 'ESC'],
        [],
        ['pgup', 'up', 'pgdn'],
        ['left', '', 'right'],
        ['', 'down', ''],
        [],
        ['ACK', '', 'ENTER'],
      ]
    : [
        ['7', '8', '9', 'INS'],
        ['4', '5', '6', 'DEL'],
        ['1', '2', '3', 'A-Z'],
        ['0', '.', '+/-', 'TAB'],
        [],
        ['SHIFT', 'CTRL', 'ALT', 'HELP'],
        [],
        ['pgup', 'up', '', 'ESC'],
        ['left', '', 'right', 'ACK'],
        ['pgdn', 'down', '', 'ENTER'],
      ]

/** Keys around the screen and a key pad on the right: KP700 to KP1500. */
function comfortKeys(s: Scene) {
  const { w, h, param } = s
  const a = picture(s, w < 330 ? [40, 41] : w < 400 ? [40, 41.6] : w < 470 ? [41, 43.4] : [45, 44.4])
  const left = param('f_left', 4)
  const right = param('f_right', 4)
  const columns = Math.ceil(param('f_bottom', 16) / 2)
  const top = h * 0.025
  const glass = { x: a.x - w * 0.013, y: top, w: a.w + w * 0.026, h: a.y + a.h + h * 0.018 - top }
  const kw = w * 0.05
  const gap = w * 0.008
  const edge = glass.x - gap * 2 - kw
  // Two rows of about square keys, as far as the front has room for them.
  const lowerY = glass.y + glass.h + h * 0.016
  const keyW = (glass.w - 2.6 * (columns - 1)) / columns
  const lower = { x: glass.x, y: lowerY, w: glass.w, h: Math.min(2 * keyW + 2.6, h * 0.945 - lowerY) }
  const blue = {
    x: edge,
    y: top * 0.75,
    w: glass.w + 2 * (glass.x - edge),
    h: lower.y + lower.h + h * 0.02 - top * 0.75,
  }
  const side = (x: number, count: number, first: number) =>
    cells({ x, y: a.y, w: kw, h: a.h }, 1, count, 0, 2.4)
      .map((c, i) => fKey(squarish(c), `F${first + 2 * i}`))
      .join('')
  const padX = blue.x + blue.w + w * 0.014
  const padY = Math.min(h * 0.1, a.y)
  const narrow = w - padX < 58
  return (
    field(blue, STEEL_BLUE, 2) +
    field(glass, BLACK, 1.2) +
    show(s, a) +
    titleOver(s, a, top) +
    side(glass.x - gap - kw, left, 1) +
    side(glass.x + glass.w + gap, right, 2) +
    fKeys(
      cells(lower, columns, 2, 2.6).map((c) => squarish(c)),
      left + right + 1,
    ) +
    keyPad({ x: padX, y: padY, w: w * 0.98 - padX, h: h * 0.95 - padY }, comfortPad(narrow))
  )
}

const comfort: Template = (s) => {
  const { w, h, param } = s
  const body = housing(0, 0, w, h, ALU, 3)
  const keypad = param<string>('keypad', 'none')
  if (keypad === 'right') return body + comfortKeys(s)
  const count = param('f_bottom', 0)
  if (keypad === 'below') {
    const a = picture(s, [50, 25.4])
    return (
      body +
      field(area(s, [9, 91, 1.6, 61.5]), STEEL_BLUE, 2) +
      field(area(s, [15, 85, 2.8, 42]), BLACK, 1.2) +
      show(s, a) +
      titleOver(s, a, h * 0.028) +
      fKeys(cells(area(s, [16, 84, 44, 60]), Math.ceil(count / 2) || 4, 2, 5, 2.4).map((c) => squarish(c, 1.5))) +
      padBelow(s, 63.5, ['TAB', 'DEL', 'SHIFT', 'CTRL', 'ALT'])
    )
  }
  if (count) {
    const a = picture(s, [50, 41.5])
    return (
      body +
      field(area(s, [6, 94, 2.4, 92]), STEEL_BLUE, 2) +
      field(area(s, [8.5, 91.5, 4, 70]), BLACK, 1.2) +
      show(s, a) +
      titleOver(s, a, h * 0.04) +
      touchMark({ x: a.x + a.w + 1.4, y: a.y, w: 6.4, h: 28 }, STEEL_BLUE) +
      fKeys(cells({ x: a.x, y: h * 0.735, w: a.w, h: h * 0.145 }, count, 1, 5).map((c) => squarish(c, 1.5)))
    )
  }
  // Touch only: from 15 inch up the picture sits closer to the edge.
  const large = w > 400
  const a = picture(s, large ? [50, 47.4] : [50, 49])
  const black = area(s, large ? [4, 96, 2, 92] : [8 - (w - 214) / 60, 92 + (w - 214) / 60, 2.4, 89])
  return (
    body +
    field(grow(black, w * 0.013, h * 0.005, h * 0.02), STEEL_BLUE, 2) +
    field(black, BLACK, 1.4) +
    show(s, a) +
    titleOver(s, a, black.y) +
    touchMark(
      { x: a.x + a.w + 2.4, y: a.y, w: Math.min(12, black.x + black.w - a.x - a.w - 4), h: Math.min(44, h * 0.27) },
      STEEL_BLUE,
    )
  )
}

const comfortOutdoor: Template = (s) => {
  const { w, h } = s
  const large = w > 400
  const f = area(s, large ? [4.5, 95.5, 3.5, 94] : [7, 93, 4, 91])
  const a = picture(s, large ? [50, 48.6] : [50, 50.4])
  const n = (v: number) => v.toFixed(2)
  const mitre = `M0 0L${n(f.x)} ${n(f.y)}M${w} 0L${n(f.x + f.w)} ${n(f.y)}M0 ${h}L${n(f.x)} ${n(f.y + f.h)}M${w} ${h}L${n(f.x + f.w)} ${n(f.y + f.h)}`
  const glass = grow(a, large ? 4 : 3)
  const cy = (f.y + glass.y) / 2
  return (
    housing(0, 0, w, h, '#8E9698', 2.5) +
    path(`M1.5 1H${n(w - 1.5)}L${n(f.x + f.w)} ${n(f.y)}H${n(f.x)}Z`, { fill: '#FFFFFF', opacity: 0.2 }) +
    path(`M1.5 ${n(h - 1)}H${n(w - 1.5)}L${n(f.x + f.w)} ${n(f.y + f.h)}H${n(f.x)}Z`, {
      fill: '#000000',
      opacity: 0.16,
    }) +
    path(mitre, { stroke: '#4B5254', sw: 0.35, opacity: 0.6 }) +
    field(f, '#C3C6CD', 1.6) +
    outline(f, '#3E4446', 0.6, 1.6) +
    field(glass, '#0C0E10', 1.6) +
    show(s, a) +
    header(s, glass.x, glass.x + glass.w - 7, cy, 'SIMATIC HMI', '#4A5156') +
    disc(glass.x + glass.w - 2.4, cy, 2, { fill: '#1C2023', stroke: '#7C8488', sw: 0.4 }) +
    disc(glass.x + glass.w - 3, cy - 0.6, 0.55, { fill: '#8FA3B5', opacity: 0.8 })
  )
}

// ---------------------------------------------------------------- glass fronts

/** One sheet of black glass inside a thin metal or plastic edge. */
function glassFront(
  s: Scene,
  /** `title`: left edge and height of the header in percent. */
  o: { edge: string; rim: number; text: string; title: Point; accent?: string },
) {
  const { w, h } = s
  const { edge, rim } = o
  const a = picture(s, [50, 50])
  // The larger fronts carry the header in line with the picture, the smaller ones further out.
  const outer = (w * o.title[0]) / 100
  const x = a.x - outer < w * 0.025 ? a.x : outer
  return (
    housing(0, 0, w, h, edge, 3) +
    box(rim, rim, w - 2 * rim, h - 2 * rim, { fill: '#0C0D0F', r: Math.max(3 - rim * 0.5, 0.8) }) +
    box(rim + 0.5, rim + 0.5, w - 2 * rim - 1, h - 2 * rim - 1, { stroke: '#FFFFFF', sw: 0.35, r: 2, opacity: 0.14 }) +
    // Edge of the display behind the glass, so that a dark screen still shows where it is.
    outline(grow(a, 0.7), '#2A2F33', 0.5, 0.5) +
    show(s, a, { accent: o.accent }) +
    header(s, x, w - x, (h * o.title[1]) / 100, 'SIMATIC HMI', o.text)
  )
}

const comfortPro: Template = (s) =>
  glassFront(s, { edge: '#474C50', rim: 1.6, text: '#8B9399', title: [6, s.h > 280 ? 5 : 6] })

const unifiedBasic: Template = (s) =>
  glassFront(s, {
    edge: '#8F9396',
    rim: 2.8,
    text: '#C6CCD0',
    accent: '#2F6F86',
    title: [s.w > 250 ? 9 : 13, s.w > 250 ? 8.4 : s.w > 200 ? 11 : 13.5],
  })

const unifiedComfort: Template = (s) =>
  glassFront(s, {
    edge: '#C6CACC',
    rim: 1.7,
    text: WHITE,
    accent: '#0F6E78',
    title: [5, s.w > 380 ? 5.8 : s.w > 250 ? 7 : 8.5],
  })

// ---------------------------------------------------------------- others

const mobile: Template = (s) => {
  const { w, h, param } = s
  const estop = param('estop', false)
  const top = estop ? (w < 220 ? 17 : 23) : 0
  const bh = h - top
  const a = picture(s, [50, ((top + bh * 0.49) / h) * 100])
  const perSide = Math.ceil(param('f_keys', 8) / 2)
  const r = 20
  s.shadow = { top, r }
  const sink = estop ? 12 : 7
  const face = { x: 7, y: top + sink, w: w - 14, h: bh - sink - 7 }
  const kw = Math.min(15, (a.x - face.x) * 0.52)
  const pitch = Math.min(kw * 1.3, (bh * 0.56) / perSide)
  const columns = [(face.x + a.x) / 2 - kw / 2, w - (face.x + a.x) / 2 - kw / 2]
  const cap = w * 0.19
  const keysTop = a.y + 1
  return (
    // The stop button stands on top of the body, seen from the side.
    (estop
      ? box(w / 2 - cap * 0.3, 7, cap * 0.6, top, { fill: '#8E1B14' }) +
        box(w / 2 - cap / 2, 0, cap, top * 0.5, { fill: '#D9261C', r: top * 0.22, stroke: '#5E0F0A', sw: 0.35 }) +
        box(w / 2 - cap / 2 + 2, 1.2, cap - 4, top * 0.1, { fill: '#FFFFFF', r: 1, opacity: 0.3 })
      : '') +
    // Bumper; the kit housing is made for small corners.
    box(0, top, w, bh, { fill: '#46545F', r, stroke: '#0B0F12', sw: 0.35 }) +
    box(0.6, top + 0.6, w - 1.2, bh - 1.2, { stroke: '#FFFFFF', sw: 0.5, r: r - 0.6, opacity: 0.2 }) +
    box(3, top + 3, w - 6, bh - 6, { fill: '#5F7180', r: r - 2.5 }) +
    (estop
      ? path(`M${w / 2 - cap * 0.66} ${top + 0.5}h${cap * 1.32}l-4 9.5h${-(cap * 1.32 - 8)}Z`, {
          fill: '#E8622A',
          stroke: '#7C2F10',
          sw: 0.3,
        }) + box(w / 2 - cap * 0.5, top - 2.6, cap, 4, { fill: '#E8622A', r: 1, stroke: '#7C2F10', sw: 0.3 })
      : '') +
    field(face, '#262C31', r - 7) +
    outline(face, '#0F1214', 0.4, r - 7) +
    outline(grow(a, 1.6), '#0D0F11', 1.2) +
    show(s, a) +
    titleOver(s, a, face.y, '#AEB8BF') +
    columns
      .map(
        (x, side) =>
          each(perSide, (i) =>
            fKey({ x, y: keysTop + i * pitch, w: kw, h: pitch * 0.82 }, `F${side * perSide + i + 1}`, '#B9C4CC'),
          ) +
          box(x, face.y + face.h - kw - 9, kw, kw, { fill: '#7F909D', r: 1.4, stroke: '#0F1214', sw: 0.3 }) +
          box(x + kw * 0.3, face.y + face.h - kw * 0.7 - 9, kw * 0.4, kw * 0.4, { stroke: '#E3E8EB', sw: 0.5, r: 0.4 }),
      )
      .join('')
  )
}

const keyPanel: Template = (s) => {
  const { w, h, param } = s
  const columns = param('columns', 2)
  const rows = param('rows', 4)
  const size = 25.5
  const block = columns > 2 ? area(s, [7, 93, 14, 88]) : area(s, [20, 80, 14, 88])
  const list = cells(
    block,
    columns,
    rows,
    (block.w - columns * size) / Math.max(columns - 1, 1),
    (block.h - rows * size) / Math.max(rows - 1, 1),
  )
  return (
    housing(0, 0, w, h, '#6B6A73', 2.5) +
    box(2, 2, w - 4, h - 4, { fill: '#C2C6CA', r: 1.4 }) +
    // Brushed metal
    path(Array.from({ length: Math.floor((h - 6) / 2) }, (_, i) => `M2.6 ${4 + i * 2}H${w - 2.6}`).join(''), {
      stroke: '#FFFFFF',
      sw: 0.5,
      opacity: 0.16,
    }) +
    header(
      s,
      columns > 2 ? block.x : w * 0.08,
      columns > 2 ? block.x + block.w : w * 0.92,
      h * 0.072,
      'SIMATIC HMI',
      '#4A5156',
    ) +
    list
      .map(
        (k) =>
          box(k.x + 0.3, k.y + 0.6, k.w, k.h, { fill: '#000000', r: 1.4, opacity: 0.28 }) +
          box(k.x, k.y, k.w, k.h, { fill: '#5A5870', r: 1.4, stroke: '#2C2B38', sw: 0.3 }) +
          box(k.x + 2.5, k.y + 2.5, k.w - 5, k.h - 5, { fill: '#CFDADA', r: 0.8, stroke: '#3D3B50', sw: 0.25 }) +
          box(k.x + 3.2, k.y + 3.2, k.w - 6.4, (k.h - 6.4) * 0.4, { fill: '#FFFFFF', r: 0.6, opacity: 0.32 }),
      )
      .join('')
  )
}

const ipc477e: Template = (s) => {
  const { w, h } = s
  const small = w < 450
  // The names round the diagonal up: the glass measures 18.5 and 21.5 inch.
  const k = small ? 1 : 0.975
  const full = picture(s, small ? [50, 46.6] : [50, 47.4])
  const a = grow(full, (full.w * (k - 1)) / 2, (full.h * (k - 1)) / 2)
  const edge = small ? 0.05 : 0.04
  const black = { x: w * edge, y: h * 0.022, w: w * (1 - 2 * edge), h: h * (small ? 0.822 : 0.85) }
  const flap = area(s, small ? [9, 20, 87.4, 94] : [7, 15, 89.4, 95])
  return (
    housing(0, 0, w, h, '#C9CCCB', 3) +
    box(1.6, 1.6, w - 3.2, h - 3.2, { stroke: '#FFFFFF', sw: 0.6, r: 2, opacity: 0.5 }) +
    field(grow(black, w * 0.011, h * 0.007, h * 0.012), '#8FBCCB', 2) +
    field(black, BLACK, 1.4) +
    show(s, a, { accent: '#2E5F73' }) +
    titleOver(s, a, black.y) +
    touchMark(
      { x: a.x + a.w + 2.4, y: a.y, w: Math.min(11, black.x + black.w - a.x - a.w - 4), h: h * 0.17 },
      '#8FBCCB',
    ) +
    // Flap over the USB port on the front.
    box(flap.x + 0.4, flap.y + 0.7, flap.w, flap.h, { fill: '#000000', r: 1.4, opacity: 0.25 }) +
    box(flap.x, flap.y, flap.w, flap.h, { fill: '#8D9496', r: 1.4, stroke: '#4B5254', sw: 0.35 }) +
    box(flap.x + flap.w - 6, flap.y + 2, 3.6, flap.h - 4, { fill: '#5E6668', r: 0.8 }) +
    label(flap.x + (flap.w - 6) / 2, flap.y + flap.h / 2 + 1.7, 'USB', {
      size: 4.6,
      anchor: 'middle',
      color: '#2C3335',
    })
  )
}

export const siemensHmi: Record<string, Template> = {
  'siemens-basic-panels-1': basic1,
  'siemens-basic-panels-2': basic2,
  'siemens-comfort': comfort,
  'siemens-comfort-outdoor': comfortOutdoor,
  'siemens-comfort-pro': comfortPro,
  'siemens-mobile-panels-2': mobile,
  'siemens-unified-basic': unifiedBasic,
  'siemens-unified-comfort': unifiedComfort,
  'siemens-key-panels': keyPanel,
  'siemens-panels-70': panels70,
  'siemens-panels-170': panels170,
  'siemens-panels-270': panels270,
  'siemens-panels-177': panels177,
  'siemens-panels-277': panels277,
  'siemens-mp-277': mp277,
  'siemens-mp-377': mp377,
  'siemens-ipc477e': ipc477e,
}
