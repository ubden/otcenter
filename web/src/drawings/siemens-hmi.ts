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

/** One or two arrow heads in the middle of a key. */
function arrowIn(a: Area, name: string) {
  const [turn, heads] = ARROWS[name]!
  const at = `translate(${(a.x + a.w / 2).toFixed(2)} ${(a.y + a.h / 2).toFixed(2)}) rotate(${turn})`
  return `<g transform="${at} scale(${(Math.min(a.w, a.h) * 0.22).toFixed(3)})">${each(heads, (i) => {
    const y = heads === 1 ? -0.7 : -1.2 + i * 1.2
    return path(`M0 ${y}L1 ${y + 1.2}H-1Z`, { fill: INK })
  })}</g>`
}

function padKey(a: Area, name: string) {
  const digit = /^\d$/.test(name)
  const fill =
    name === 'ACK' ? '#F2D21B' : name === 'ENTER' ? '#1FAF54' : digit || /^[.()]|^\+/.test(name) ? KEY : SYSTEM
  const cx = a.x + a.w / 2
  const cy = a.y + a.h / 2
  const d = Math.min(a.w, a.h)
  const arrow = ARROWS[name]
  const size = digit ? d * 0.46 : name.length === 1 ? d * 0.5 : Math.min(d * 0.32, 4.4)
  return (
    box(a.x + 0.2, a.y + 0.45, a.w, a.h, { fill: '#000000', r: d * 0.1, opacity: 0.3 }) +
    box(a.x, a.y, a.w, a.h, { fill, r: d * 0.1, stroke: '#2B3136', sw: 0.2 }) +
    (arrow
      ? arrowIn(a, name)
      : label(cx, cy + size * 0.36, name, {
          size,
          anchor: 'middle',
          color: name === 'ENTER' ? '#FFFFFF' : INK,
          weight: digit ? 400 : 600,
          max: a.w - 2.2,
        }))
  )
}

/** Key block row by row. An empty name leaves a hole and an empty row makes a small gap. */
function keyPad(a: Area, rows: string[][]) {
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
  /** Height of the edge above and below the face, in mm. */
  top?: number
}

/** Body of the panels before Comfort: a frame and a face inside a thin dark line. */
function oldBody(s: Scene, o: OldFace) {
  const { w, h } = s
  const { edge = '#C4C6C8', face = '#D4D6D8', strips = 0, top = 2.2 } = o
  const side = (w * strips) / 100
  const inner = strips ? { x: side, y: top, w: w - 2 * side, h: h - 2 * top } : { x: 4, y: 4, w: w - 8, h: h - 8 }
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
}

/** Open slots in the left and right edge for a 19 inch rack; `y` is their distance from the top as a part of the height. */
const rackSlots = ({ w, h }: Scene, y: number) =>
  each(4, (i) => {
    const cy = h * (i < 2 ? y : 1 - y)
    return i % 2
      ? path(`M${w} ${cy - 3.5}h-5a3.5 3.5 0 0 0 0 7h5Z`, { fill: '#2A2F33' })
      : path(`M0 ${cy - 3.5}h5a3.5 3.5 0 0 1 0 7h-5Z`, { fill: '#2A2F33' })
  })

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
    o.fields.map((f) => field(area(s, f), TURQUOISE, 1.5)).join('') +
    field(grow(a, 1.4), BLACK, 0.8) +
    show(s, a) +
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

/** Two arrow heads over the word; the arrow of the backspace key; the open box of the space key. */
const jump = (word: string, d: string) =>
  path(d, { fill: INK }) + label(0, 5.4, word, { size: 2.7, anchor: 'middle', color: INK, max: 12 })
const SIGNS: Record<string, string> = {
  HOME: jump('HOME', 'M0 -5.4l2 3.6h-4ZM0 -1.6l2 3.6h-4Z'),
  END: jump('END', 'M0 -1.8l2 -3.6h-4ZM0 2l2 -3.6h-4Z'),
  back: path('M-4 0l3.4 -1.5v1.1h4.6v0.8h-4.6v1.1Z', { fill: INK }),
  space: path('M-3.4 0.4v2h6.8v-2', { stroke: INK, sw: 0.5 }),
}

/** Grey key of the membrane panels; the second function stands small in the corner. */
function foilKey(a: Area, name: string, second = '', grey = '#96979B') {
  const fill = name === 'ACK' ? '#F6C945' : name === 'ENTER' ? '#2DB46A' : grey
  const digit = /^[\d.,/*+=#;-]$/.test(name)
  const arrow = ARROWS[name]
  const words = SIGNS[name] ? [] : name.split(' ')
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
    (SIGNS[name] ? `<g transform="translate(${cx.toFixed(2)} ${cy.toFixed(2)})">${SIGNS[name]}</g>` : '') +
    label(a.x + a.w - 0.9, a.y + 2.7, second, { size: 2.1, anchor: 'end', color: WHITE, max: a.w - 1.8 })
  )
}

/** Function key with its dark name tab. Not every key has a lamp; its state is not read. */
const tabKey = (x: number, y: number, d: number, name: string, fill = '#96979B', lamp = name.startsWith('K')) =>
  box(x, y, d, d, { fill, r: 0.5, stroke: '#7D7E82', sw: 0.2 }) +
  box(x, y - d * 0.17, d * 0.4, d * 0.42, { fill: '#3A3F44', r: 0.3 }) +
  label(x + d * 0.06, y + d * 0.01, name, { size: d * 0.17, color: WHITE }) +
  (lamp ? box(x + d * 0.07, y + d * 0.07, d * 0.14, d * 0.14, { fill: '#6A7076' }) : '')

const grid = (x: number, y: number, pitch: number, d: number, rows: (string | [string, string])[][], grey?: string) =>
  rows
    .map((row, r) =>
      row
        .map((key, c) => {
          const [name, second] = typeof key === 'string' ? [key, ''] : key
          return name ? foilKey({ x: x + c * pitch, y: y + r * pitch, w: d, h: d }, name, second, grey) : ''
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

const CURSOR = [
  ['', 'up', ''],
  ['left', '', 'right'],
  ['', 'down', ''],
]
const LETTER_KEYS: [string, string][][] = [[['/', 'A B']], [['*', 'I J']], [['-', 'Q R']], [['+', 'Y Z']]]
const DIGIT_KEYS: [string, string][][] = [
  [
    ['7', 'C D'],
    ['8', 'E F'],
    ['9', 'G H'],
  ],
  [
    ['4', 'K L'],
    ['5', 'M N'],
    ['6', 'O P'],
  ],
  [
    ['1', 'S T'],
    ['2', 'U V'],
    ['3', 'W X'],
  ],
  [
    ['.', ''],
    ['0', ''],
    [',', ''],
  ],
]
/** 36 system keys of the 6 and 8 inch types; `x` and `y` are the corner of the first key. */
const smallPad = (x: number, y: number, grey?: string) =>
  grid(x, y, 15.6, 14.7, LETTER_KEYS, grey) +
  grid(x + 18.7, y, 15.6, 14.7, [...DIGIT_KEYS, ['A-Z', '=', 'space']], grey) +
  grid(x + 18.7, y + 81.6, 15.6, 14.7, [['back', 'INS DEL', 'TAB']], grey) +
  grid(x - 7.4, y + 73.6, 15.9, 14.5, [['HOME'], ['END']], grey) +
  grid(x, y + 101, 15.4, 14.6, CURSOR, grey) +
  grid(x + 49.9, y + 101, 15.4, 14.6, [['HELP'], ['ESC'], ['ACK']], grey) +
  grid(x - 15.4, y + 151, 15.4, 14.6, [['FN', 'SHIFT', 'CTRL', 'ALT']], grey) +
  foilKey({ x: x + 48.6, y: y + 149.4, w: 17.6, h: 17.6 }, 'ENTER')

interface LargePad {
  /** First column, digits, and the top of both. */
  x: number
  digits: number
  y: number
  /** Height of the row with A-Z, of the arrows and of the last row. */
  middle: number
  arrows: number
  last: number
  /** HOME, and the distance to END. */
  home: readonly [x: number, y: number, pitch: number]
  shift: string[]
}

/** 38 system keys of the 10 and 12 inch types. */
const largePad = (p: LargePad, grey?: string) =>
  grid(p.x, p.y, 15.7, 15, [...LETTER_KEYS, ['=']], grey) +
  grid(p.digits, p.y, 15.7, 15, [...DIGIT_KEYS, ['#', ';', 'space']], grey) +
  grid(p.x, p.middle, 15.7, 15, [['A-Z']], grey) +
  grid(p.digits, p.middle, 15.7, 15, [['back', 'INS DEL', 'TAB']], grey) +
  grid(p.home[0], p.home[1], p.home[2], 15, [['HOME'], ['END']], grey) +
  grid(p.x, p.arrows, 15.9, 15, CURSOR, grey) +
  grid(p.digits + 31.4, p.arrows, 15.9, 15, [['HELP'], ['ESC'], ['ACK']], grey) +
  grid(p.x - 15.6, p.last, 15.8, 15, [p.shift], grey) +
  foilKey({ x: p.digits + 29.2, y: p.last - 1.1, w: 18.6, h: 18.6 }, 'ENTER')
const TEN_INCH_PAD: LargePad = {
  x: 364,
  digits: 394.2,
  y: 42.6,
  middle: 135,
  arrows: 196.4,
  last: 257.4,
  home: [335, 201.3, 22.9],
  shift: ['FN', 'SHIFT', 'CTRL', 'ALT'],
}

/** Warm grey of the 270 series, also taken for OP 170B. */
const WARM: OldFace = { edge: '#C2C0BE', face: '#D2D0CD', top: 8.5 }
/** Function keys of the 170 and 270 series, then function and system keys of the 277 and 377 series. */
const DARK_KEY = '#5A5F63'
const LIGHT_KEY = '#E9EBEC'
const BLUE_GREY = '#8299B0'

interface Membrane extends OldFace {
  centre: Point
  fields: Pct[]
  title: Title
  blue?: boolean
}

/** Key panels of the old families: function keys around the screen, system keys in blocks on the right or below. */
function membrane(s: Scene, o: Membrane, keys: string) {
  const a = picture(s, o.centre)
  return (
    oldBody(s, o) +
    o.fields.map((f) => field(area(s, f), TURQUOISE, 0.6)).join('') +
    field(grow(a, 1.2), BLACK, 0.8) +
    show(s, a, o) +
    keys +
    header(s, ...titleAt(s, o.title), o.name ?? 'SIMATIC PANEL', INK)
  )
}

const softRow = (fill: string, x: number, y: number, pitch: number, d: number, names: string[], lamp = true) =>
  names.map((name, i) => tabKey(x + i * pitch, y, d, name, fill, lamp)).join('')
/** F keys left and right of the screen, odd numbers on the left. */
const softSides = (fill: string, x: Point, y: number, pitch: number, d: number, count: number) =>
  each(count, (i) => softRow(fill, x[0], y + i * pitch, x[1] - x[0], d, [`F${2 * i + 1}`, `F${2 * i + 2}`]))
const names = (letter: string, first: number, last: number) =>
  Array.from({ length: last - first + 1 }, (_, i) => `${letter}${first + i}`)

/** 35 system keys. All places of the key panels are in mm and come from the dimension drawings. */
const op170 = (s: Scene) =>
  membrane(
    s,
    {
      ...WARM,
      blue: true,
      strips: 6.7,
      centre: [50, 30.6],
      fields: [
        [20.5, 79.5, 13.9, 41.5],
        [23.5, 76.5, 38, 55],
      ],
      title: [7.1, 92.6, 4.9],
    },
    softSides(DARK_KEY, [36.3, 189.2], 35.1, 18, 14.5, 4) +
      softRow(DARK_KEY, 36.3, 131.8, 152.9, 14.5, ['K1', 'K2']) +
      softRow(DARK_KEY, 63.6, 131.8, 19.6, 14.5, names('F', 9, 14), false) +
      softRow(DARK_KEY, 36.3, 151.2, 152.9, 14.5, ['K3', 'K10']) +
      softRow(DARK_KEY, 63.6, 151.2, 19.6, 14.5, names('K', 4, 9)) +
      grid(21.1, 178.4, 15.5, 14.6, [['back'], ['INS DEL'], ['TAB'], ['A-Z']]) +
      grid(49.2, 178.4, 15.5, 14.6, LETTER_KEYS) +
      grid(71.9, 178.4, 15.5, 14.6, DIGIT_KEYS) +
      grid(126, 178.4, 15.5, 14.6, [['HOME'], ['END'], ['='], ['space']]) +
      grid(154.5, 175.1, 15.5, 14.6, CURSOR) +
      grid(204.5, 175.1, 15.5, 14.6, [['HELP'], ['ESC'], ['ACK']]) +
      grid(154.5, 224.7, 15.5, 14.6, [['SHIFT', 'CTRL', 'ALT']]) +
      foilKey({ x: 203.2, y: 223.5, w: 17.2, h: 17.2 }, 'ENTER'),
  )

const panels170: Template = (s) =>
  s.param('keys', false) ? op170(s) : oldTouch(s, { ...SIX_INCH, strips: 0, title: [6, 94, 9], blue: true })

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

const op270small = (s: Scene) =>
  membrane(
    s,
    {
      ...WARM,
      strips: 5.3,
      centre: [36.2, 37.5],
      fields: [
        [13.4, 59, 17.1, 50.8],
        [15.6, 56.6, 45, 67.9],
      ],
      title: [5.9, 90.2, 6.4],
    },
    softSides(DARK_KEY, [26.7, 181], 34.8, 18, 14.7, 4) +
      softRow(DARK_KEY, 26.7, 131.8, 154.3, 14.7, ['K1', 'K2']) +
      softRow(DARK_KEY, 55.4, 131.8, 19.5, 14.7, names('F', 9, 14), false) +
      softRow(DARK_KEY, 26.7, 151.2, 154.3, 14.7, ['K3', 'K10']) +
      softRow(DARK_KEY, 55.4, 151.2, 19.5, 14.7, names('K', 4, 9)) +
      smallPad(213.8, 19.4),
  )

const op270large = (s: Scene) =>
  membrane(
    s,
    {
      ...WARM,
      strips: 3.8,
      centre: [39.1, 38.5],
      fields: [
        [12.3, 65.7, 13.6, 56],
        [14.1, 63.9, 50, 71.3],
      ],
      title: [9.3, 91.4, 8.4],
    },
    rackSlots(s, 0.12) +
      softSides(DARK_KEY, [53, 308.9], 42.6, 23.2, 15.6, 6) +
      softRow(DARK_KEY, 84.2, 211.7, 27.6, 15.6, names('F', 13, 20), false) +
      softRow(DARK_KEY, 84.2, 234.5, 27.6, 15.6, names('K', 1, 8)) +
      softRow(DARK_KEY, 84.2, 257.4, 27.6, 15.6, names('K', 9, 16)) +
      largePad(TEN_INCH_PAD),
  )

const panels270: Template = (s) => {
  const wide = s.w > 320
  if (s.param('keys', false)) return wide ? op270large(s) : op270small(s)
  return oldTouch(s, {
    ...WARM,
    ...(wide
      ? {
          strips: 5.4,
          field: [11.4, 89, 12.4, 87.6],
          centre: [50, 50],
          touch: [90, 94.3, 12.2, 27],
          title: [6.8, 93.5, 6.4],
        }
      : {
          strips: 7.6,
          field: [15.4, 84.3, 16.5, 86.8],
          centre: [50, 50],
          touch: [85, 92, 16, 46],
          title: [8.2, 91.7, 9.7],
        }),
  })
}

const panels277: Template = (s) =>
  s.param('keys', false)
    ? membrane(
        s,
        {
          face: '#CED2D5',
          top: 7,
          strips: 5,
          centre: [36.3, 39.8],
          fields: [
            [8.8, 63.8, 13.3, 63.1],
            [15.9, 56.8, 60, 73.8],
          ],
          title: [5.9, 92.9, 6.3],
        },
        softSides(LIGHT_KEY, [27.2, 182], 39, 18.2, 14.4, 4) +
          softRow(LIGHT_KEY, 27.2, 136.2, 154.8, 14.4, ['K1', 'K2']) +
          softRow(LIGHT_KEY, 56, 136.2, 19.5, 14.4, names('F', 9, 14), false) +
          softRow(LIGHT_KEY, 27.2, 155.9, 154.8, 14.4, ['K3', 'K10']) +
          softRow(LIGHT_KEY, 56, 155.9, 19.5, 14.4, names('K', 4, 9)) +
          smallPad(214.6, 19.2, BLUE_GREY),
      )
    : oldTouch(s, SIX_INCH)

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
  return wide
    ? membrane(
        s,
        {
          ...MULTI,
          top: 9.3,
          strips: 3.7,
          centre: [38.9, 38.6],
          fields: [[10.8, 67, 10, 73.7]],
          title: [4.2, 95.2, 6],
        },
        rackSlots(s, 0.12) +
          softSides(LIGHT_KEY, [52.3, 308.2], 43.5, 23.1, 15.5, 6) +
          softRow(LIGHT_KEY, 83.5, 212.9, 27.6, 15.5, names('F', 13, 20), false) +
          softRow(LIGHT_KEY, 83.5, 235.4, 27.6, 15.5, names('K', 1, 8)) +
          softRow(LIGHT_KEY, 83.5, 258, 27.6, 15.5, names('K', 9, 16)) +
          largePad({ ...TEN_INCH_PAD, digits: 393.3 }, BLUE_GREY),
      )
    : membrane(
        s,
        {
          ...MULTI,
          top: 7.3,
          strips: 4.4,
          centre: [37.9, 40.6],
          fields: [[8.9, 67.2, 12.4, 78.1]],
          title: [4.9, 94, 6.3],
        },
        softSides(LIGHT_KEY, [32.1, 228], 35.9, 20.4, 15.3, 5) +
          softRow(LIGHT_KEY, 59.4, 164.9, 20.1, 15.3, names('F', 11, 18), false) +
          softRow(LIGHT_KEY, 59.4, 186.1, 20.1, 15.3, names('K', 1, 8)) +
          smallPad(264.1, 28.6, BLUE_GREY),
      )
}

const mp377: Template = (s) => {
  if (s.param('keys', false)) {
    return membrane(
      s,
      {
        ...MULTI,
        top: 9.9,
        strips: 3.8,
        centre: [38.7, 43.2],
        fields: [[7, 70.3, 11.2, 89.5]],
        title: [4.2, 95.8, 5.1],
      },
      rackSlots(s, 0.12) +
        each(8, (i) => softRow(LIGHT_KEY, 35.6, 44.1 + i * 20.55, 287.3, 15.3, [`S${i + 1}`, `S${i + 9}`])) +
        softRow(LIGHT_KEY, 67.9, 239, 24.85, 15.3, names('F', 1, 10)) +
        softRow(LIGHT_KEY, 67.9, 260, 24.85, 15.3, names('F', 11, 20)) +
        largePad(
          {
            x: 374.3,
            digits: 398.7,
            y: 44.1,
            middle: 147.5,
            arrows: 204.1,
            last: 260,
            home: [342.6, 210, 20.4],
            shift: ['SHIFT', 'FN', 'CTRL', 'ALT'],
          },
          BLUE_GREY,
        ),
    )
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

/** The keys are fields of the foil. An angle marks each one, and a name in the style of a phone stands in it. */
const MARK = '#5F6E80'
const LETTERS: Record<string, string> = {
  '1': '\\@#',
  '2': 'ABC',
  '3': 'DEF',
  '4': 'GHI',
  '5': 'JKL',
  '6': 'MNO',
  '7': 'PQRS',
  '8': 'TUV',
  '9': 'WXYZ',
  '-': 'a/A',
  '0': '+-*/=',
  '.': '.,',
}
const NUMBERS = [
  ['1', '2', '3'],
  ['4', '5', '6'],
  ['7', '8', '9'],
  ['-', '0', '.'],
]
/** A name and the upper left corner; an empty name is a key that no document names. */
type AngleKey = readonly [name: string, x: number, y: number]
const keyRows = (names: string[][], x: number, y: number, step: number): AngleKey[] =>
  names.flatMap((row, r) => row.map((name, c) => [name, x + c * step, y + r * step] as const))

/** Window of a lamp that OTCenter cannot read, so it stays dark. */
const lampWindow = (x: number, y: number) => box(x, y, 2.6, 2.6, { fill: '#DDE2E5', r: 0.2 })

function angleKey([name, x, y]: AngleKey, d: number) {
  const color = { SHIFT: WHITE, ACK: '#F2D21B', ENTER: '#18954A' }[name]
  const middle = { size: 3.5, anchor: 'middle', color: color ?? INK, max: d - 2.4 } as const
  const [cx, cy] = [x + d / 2 - 0.4, y + d / 2]
  const letters = LETTERS[name]
  return (
    path(`M${(x + d).toFixed(2)} ${y.toFixed(2)}v${d}h${-d}`, { stroke: color ?? MARK, sw: 0.9 }) +
    (['-', 'HELP', 'ACK'].includes(name) ? lampWindow(x + 0.2, y - 0.2) : '') +
    (letters
      ? label(x + (name === '-' ? 3.3 : 0.5), y + 2.1, letters, { size: 2.3, color: INK }) +
        label(cx, cy + 2.2, name, { ...middle, size: 4.4 })
      : name === 'back'
        ? path(`M${(cx - 3.6).toFixed(2)} ${cy.toFixed(2)}h7.2`, { stroke: INK, sw: 0.7 }) +
          path(`M${(cx - 4.2).toFixed(2)} ${cy.toFixed(2)}l2.6 -1.5v3Z`, { fill: INK })
        : name === 'DEL'
          ? label(cx, cy - 0.5, 'INS', { ...middle, color: WHITE }) + label(cx, cy + 3.2, 'DEL', middle)
          : name && label(cx, cy + 1.2, name, middle))
  )
}

/** Arrow keys around an empty middle, whose upper left corner is given. */
const cursorKeys = ([x, y]: Point, step: number, d: number) =>
  (
    [
      ['up', 0, -1],
      ['right', 1, 0],
      ['down', 0, 1],
      ['left', -1, 0],
    ] as const
  )
    .map(([name, dx, dy]) => {
      const a = { x: x + dx * step, y: y + dy * step, w: d, h: d }
      const turn = ARROWS[name]![0]
      const at = `translate(${(a.x + d / 2).toFixed(2)} ${(a.y + d / 2).toFixed(2)}) rotate(${turn})`
      return `<g transform="${at}">${path(`M${-d / 2} ${d / 2}v${-d}h${d}v${d}`, { stroke: MARK, sw: 0.9 })}</g>${arrowIn(a, name)}`
    })
    .join('')

/** The two page keys share one frame; HOME and END are what they do together with SHIFT. */
const pageKeys = ([x, y]: Point, step: number, d: number) =>
  path(`M${x} ${y + d}v${-d}h${d}v${d}M${x} ${y + step}v${d}h${d}v${-d}`, { stroke: MARK, sw: 0.9 }) +
  label(x + d / 2, y + 3.4, 'HOME', { size: 2.9, color: WHITE, anchor: 'middle' }) +
  arrowIn({ x, y: y + 2, w: d, h: d }, 'pgup') +
  arrowIn({ x, y: y + step - 2, w: d, h: d }, 'pgdn') +
  label(x + d / 2, y + step + d - 1.5, 'END', { size: 2.9, color: WHITE, anchor: 'middle' })

/** Function key: the angle points to the picture, and its lamp sits on the corner. */
function angleF(x: number, y: number, d: number, n: number, mirrored = false) {
  const corner = mirrored ? x + d : x
  return (
    disc(x + d / 2 + (mirrored ? -0.8 : 0.8), y + d / 2 + 0.8, d * 0.38, {
      fill: '#6B8698',
      stroke: '#8CA3B2',
      sw: 0.3,
    }) +
    path(`M${(mirrored ? x : x + d).toFixed(2)} ${y.toFixed(2)}H${corner.toFixed(2)}v${d}`, {
      stroke: '#C2CAD0',
      sw: 0.9,
    }) +
    lampWindow(mirrored ? corner - 0.3 : corner - 2.3, y - 2.5) +
    label(mirrored ? corner - 0.9 : corner + 0.9, y - 0.8, `F${n}`, {
      size: 2.5,
      color: INK,
      anchor: mirrored ? 'end' : 'start',
    })
  )
}

/** Measured in the dimension drawings of the operating instructions, in millimetres from the upper left corner. */
interface ComfortFront {
  display: Area
  glass?: Area
  blue?: Area
  /** Height of the maker's label. */
  title: number
  /** Edge of a key. */
  d: number
  /** Function keys beside the picture: left and right column, first key and distance. */
  side?: { x: Point; y: number; step: number }
  /** Function keys below the picture: first key, distance and distance of the rows. */
  below: { x: number; y: number; step: number; row: number; columns: number }
  keys: AngleKey[]
  enter?: AngleKey
  cursor?: { at: Point; step: number }
  page?: { at: Point; step: number }
}
const at = (x: number, y: number, w: number, h: number): Area => ({ x, y, w, h })

/** KP700, KP900 and KP1200 have the same pad, only further to the right. */
const padRight = (x: number, y: number, edit: number, shift: Point, column: Point): AngleKey[] => [
  ...keyRows(NUMBERS, x, y, 15),
  ...keyRows([['back', 'TAB', 'DEL']], x, edit, 15),
  ...keyRows([['SHIFT', 'CTRL', 'ALT']], ...shift, 15),
  ...keyRows([['HELP'], ['ESC'], ['ACK']], ...column, 15),
]

const COMFORT_FRONTS: Record<string, ComfortFront> = {
  'KP400 Comfort': {
    display: at(27.5, 18.5, 97, 56),
    glass: at(22.6, 4, 107.2, 74.9),
    blue: at(11.1, 3.8, 130.2, 108),
    title: 9,
    d: 12.6,
    below: { x: 35.4, y: 83.4, step: 23.05, row: 16.9, columns: 4 },
    keys: [
      ...keyRows(NUMBERS, 9.9, 122.4, 14.25),
      ['back', 54, 150.7],
      ['TAB', 54, 164.9],
      ['DEL', 68.5, 164.9],
      ...keyRows([['SHIFT', 'CTRL', 'ALT']], 84.5, 164.9, 14.2),
      ...keyRows([['HELP'], ['ESC'], ['ACK']], 127.8, 122.7, 13.35),
    ],
    enter: ['ENTER', 128.2, 164.2],
    cursor: { at: [78.5, 135.6], step: 13.3 },
    page: { at: [111.6, 129.3], step: 13.2 },
  },
  'KTP400 Comfort': {
    display: at(21.4, 18.7, 97.2, 55.4),
    glass: at(12.6, 4, 114.2, 78.3),
    blue: at(10.3, 4, 119.2, 97),
    title: 9.7,
    d: 12.4,
    below: { x: 28.7, y: 88.5, step: 23.5, row: 0, columns: 4 },
    keys: [],
  },
  'KP700 Comfort': {
    display: at(46, 36.5, 154, 93.3),
    title: 10.5,
    d: 14.4,
    side: { x: [18.8, 212.7], y: 39.3, step: 18.3 },
    below: { x: 49.1, y: 141, step: 19.04, row: 19.1, columns: 8 },
    keys: padRight(231.2, 39.3, 104.5, [235.5, 125.5], [282.1, 78.8]),
    enter: ['ENTER', 281.5, 125.2],
    cursor: { at: [246.1, 160.2], step: 14.95 },
    page: { at: [282.1, 152.7], step: 14.8 },
  },
  'KP900 Comfort': {
    display: at(46.5, 36.5, 196.4, 118.6),
    title: 10.6,
    d: 14.4,
    side: { x: [19.5, 255.3], y: 39.9, step: 19.5 },
    below: { x: 52.4, y: 166.9, step: 24.35, row: 19.5, columns: 8 },
    keys: padRight(279.2, 39.9, 106.2, [284.4, 128.2], [331, 82]),
    enter: ['ENTER', 330.4, 127.9],
    cursor: { at: [293.9, 171.2], step: 14.95 },
    page: { at: [331, 163.8], step: 14.8 },
  },
  'KP1200 Comfort': {
    display: at(53, 41.6, 263.7, 165.2),
    title: 10.5,
    d: 14.4,
    side: { x: [25.6, 330], y: 45.3, step: 20.45 },
    below: { x: 60.1, y: 219.6, step: 26.2, row: 19.8, columns: 10 },
    keys: padRight(360.7, 45.3, 111.9, [366.4, 134.1], [412.8, 86.9]),
    enter: ['ENTER', 412.3, 133.6],
    cursor: { at: [375.8, 223.8], step: 14.95 },
    page: { at: [412.8, 216.3], step: 14.8 },
  },
  'KP1500 Comfort': {
    display: at(54.6, 36.7, 333.6, 209.1),
    title: 10.5,
    d: 13.9,
    side: { x: [20.1, 408.3], y: 41.6, step: 23 },
    below: { x: 65.2, y: 263.1, step: 33.15, row: 19.4, columns: 10 },
    // SHIFT, CTRL and ALT are the three keys without a name: the drawing does not tell which is which.
    keys: [
      ...keyRows(NUMBERS, 428.4, 28.2, 14.55),
      ...keyRows([['back', 'TAB', 'DEL']], 428.4, 92.4, 14.55),
      ...keyRows([['HELP'], ['ESC'], [''], ['', '']], 428.4, 164, 14.47),
      ['ACK', 459.4, 190.8],
    ],
    enter: ['ENTER', 458.3, 206],
    cursor: { at: [440, 268.4], step: 14.5 },
    page: { at: [459.4, 229.2], step: 14.8 },
  },
}

function comfortKeys(s: Scene, f: ComfortFront) {
  const { display: a, d, side, below } = f
  const [left, right, count] = [s.param('f_left', 0), s.param('f_right', 0), s.param('f_bottom', 0)]
  const glass = f.glass ?? at(a.x - 5.6, 4, a.w + 11.2, a.y + a.h + 1.6)
  const blue =
    f.blue ??
    at(
      side ? side.x[0] - 0.4 : glass.x,
      2.8,
      side ? side.x[1] - side.x[0] + d + 0.8 : glass.w,
      below.y + below.row + d - 2.2,
    )
  return (
    field(blue, '#8096A6', 1.2) +
    field(glass, BLACK, 0.8) +
    show(s, a) +
    header(s, a.x, a.x + a.w, f.title, 'SIMATIC HMI', WHITE) +
    (side
      ? each(left, (i) => angleF(side.x[0], side.y + i * side.step, d, 1 + 2 * i, true)) +
        each(right, (i) => angleF(side.x[1], side.y + i * side.step, d, 2 + 2 * i))
      : '') +
    each(count, (i) =>
      angleF(
        below.x + (i % below.columns) * below.step,
        below.y + Math.floor(i / below.columns) * below.row,
        d,
        left + right + 1 + i,
      ),
    ) +
    f.keys.map((k) => angleKey(k, d)).join('') +
    (f.enter ? angleKey(f.enter, d + 2.9) : '') +
    (f.cursor ? cursorKeys(f.cursor.at, f.cursor.step, d) : '') +
    (f.page ? pageKeys(f.page.at, f.page.step, d) : '')
  )
}

const comfort: Template = (s) => {
  const { w, h } = s
  // A fine groove runs around the foil.
  const body =
    housing(0, 0, w, h, ALU, 3) + box(3.7, 3.7, w - 7.4, h - 7.4, { stroke: '#5C6164', sw: 0.35, r: 1, opacity: 0.7 })
  const foil = COMFORT_FRONTS[s.model.name]
  if (foil) {
    const { x, w: pw, y } = foil.display
    const touch = s.param('touch', false) ? at(x + pw, y, 8.2, 27.3) : undefined
    return (
      body +
      comfortKeys(s, foil) +
      (touch ? field(touch, '#8096A6', 0) + touchMark({ ...touch, x: touch.x + 0.9, w: 6.4 }, INK) : '')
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
    // Measured for 7, 9 and 12 inch (p. 208 to 210); the drawings of the larger ones leave the label out.
    (w > 400 ? titleOver(s, a, black.y) : header(s, a.x, a.x + a.w, w > 300 ? 18.7 : 11.3, 'SIMATIC HMI', WHITE)) +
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
