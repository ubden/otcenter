/**
 * Circuit boards without a housing. Each is drawn from the places of its own parts and pins in the
 * library, so the picture shows the real order of the pins and the real place of every socket.
 */
import type { PinRow } from '../api/types.ts'
import { box, contact, disc, label, line, type PartKind, part, type Scene, type Template } from './kit.ts'
import { type BoardPart, boardPart, METAL, pinRow, pinTitle, type RowStyle } from './pcb.ts'

/** Outline of the board in the drawing; an antenna may stand out over it. */
interface Outline {
  x: number
  y: number
  w: number
  h: number
  r?: number
  /** Corners of a board that is no plain rectangle, clockwise from the upper left, each with its radius. */
  corners?: [number, number, number][]
  color: string
}

/** Lettering on the board: place, text, size and turn. */
type Print = [number, number, string, number?, number?]

/** Parts that are one thing for a person, such as a battery holder: what it is, its name, first and last part. */
type Whole = [PartKind, string, number, number]

const n = (v: number) => v.toFixed(2)

/** Closed line through corners, each rounded with its radius. */
function rounded(corners: [number, number, number][]) {
  const toward = ([x, y]: number[], [a, b]: number[], r: number) => {
    const len = Math.hypot(a! - x!, b! - y!) || 1
    return `${n(x! + ((a! - x!) * r) / len)} ${n(y! + ((b! - y!) * r) / len)}`
  }
  return `${corners
    .map((c, i) => {
      const before = corners.at(i - 1)!
      const after = corners[(i + 1) % corners.length]!
      return `${i ? 'L' : 'M'}${toward(c, before, c[2])}Q${n(c[0])} ${n(c[1])} ${toward(c, after, c[2])}`
    })
    .join('')}Z`
}

/** Board with real holes and slots (`cuts`), so that the page shows through them. */
function plate(
  { x, y, w, h, r = 1, corners, color }: Outline,
  holes: [number, number, number][],
  ring: string,
  wide: number,
  cuts: [number, number, number, number][] = [],
) {
  const shape: [number, number, number][] = corners?.map(([a, b, c]) => [x + a, y + b, c]) ?? [
    [x, y, r],
    [x + w, y, r],
    [x + w, y + h, r],
    [x, y + h, r],
  ]
  const outline = rounded(shape)
  const round = holes
    .map(
      ([cx, cy, d]) =>
        `M${n(cx - d / 2)} ${n(cy)}a${n(d / 2)} ${n(d / 2)} 0 1 0 ${n(d)} 0a${n(d / 2)} ${n(d / 2)} 0 1 0 ${n(-d)} 0Z`,
    )
    .concat(cuts.map(([a, b, c, d]) => `M${n(a)} ${n(b)}h${n(c)}v${n(d)}h${n(-c)}Z`))
    .join('')
  return (
    `<path d="${outline}" transform="translate(0.8 1.4)" opacity="0.18"/>` +
    `<path d="${outline}${round}" fill="${color}" fill-rule="evenodd" stroke="#000000" stroke-width="0.2"/>` +
    (corners
      ? ''
      : box(x + 0.3, y + 0.3, w - 0.6, h - 0.6, {
          stroke: '#FFFFFF',
          sw: 0.18,
          r: Math.max(r - 0.3, 0),
          opacity: 0.22,
        })) +
    (ring === 'none' ? [] : holes)
      .map(
        ([cx, cy, d]) =>
          `<circle cx="${n(cx)}" cy="${n(cy)}" r="${n(d / 2 + wide / 2)}" fill="none" stroke="${ring}" stroke-width="${n(wide)}"/>`,
      )
      .join('')
  )
}

/** Width of a name at letter size 1. */
const letters = (name: string) => [...name].reduce((sum, c) => sum + (/[A-Z@]/.test(c) ? 0.7 : 0.55), 0)

/** Names of the pins of an upright row, as far as the next part leaves room for them. */
function pinNames(s: Scene, parts: BoardPart[], holes: [number, number, number][], outline: Outline, ink: string) {
  // `names` "each" is for pads that fill the gaps between the pins: every name stands beside its own pad,
  // upright where room is short.
  const each = s.param<boolean | 'each'>('names', true) === 'each'
  const rim = each && s.param<string>('ring', METAL) === 'none' ? 0.1 : 0.9
  const obstacles = [
    ...s.param<Print[]>('print', []).map(([x, y, text, size = 1.8, rotate]) => {
      const wide = letters(text) * size
      return rotate
        ? { x: x - size, y: y - wide, w: size, h: wide }
        : { x, y: y - size * 0.75, w: wide, h: size * 0.75 }
    }),
    ...parts
      .filter((p) => p.k !== 'frame')
      // The legs of a chip stand out over its body.
      .map((p) => {
        if (p.k !== 'chip' || p.n === 0) return p
        const x = p.side === 'top' || p.side === 'bottom' ? 0 : p.side && each ? 1 : 0.5
        const y = p.side === 'left' || p.side === 'right' ? 0 : 0.5
        return { x: p.x - x, y: p.y - y, w: p.w + 2 * x, h: p.h + 2 * y }
      }),
    ...holes.map(([cx, cy, d]) => ({ x: cx - d / 2 - rim, y: cy - d / 2 - rim, w: d + 2 * rim, h: d + 2 * rim })),
    ...s.model.pins.flatMap((row) =>
      row.pins.flatMap((p) => (p.x != null && p.y != null ? [{ x: p.x - 1.3, y: p.y - 0.6, w: 2.6, h: 1.2 }] : [])),
    ),
  ]
  // Rows whose names stand on the part itself or in the list of printed texts.
  const quiet = s.param<string[]>('quiet', [])
  const columns = s.model.pins
    .filter((row) => !quiet.includes(row.id))
    .map((row) => row.pins.filter((p) => p.x != null && p.y != null))
    .filter((placed) => placed.length > 2 && placed.every((p) => Math.abs(p.x! - placed[0]!.x!) < 0.1))
  const step = outline.corners?.at(-1)
  const taken = columns.some((placed) => {
    const last = placed.reduce((a, b) => (b.y! > a.y! ? b : a))
    const [left, low] = [last.x! - 1.3, last.y! + 1.8]
    return (
      low > outline.y + outline.h ||
      (step && left < outline.x + 1 && low > outline.y + step[1]) ||
      parts.some((o) => o.x < left + 2.6 && o.x + o.w > left && o.y < low && o.y + o.h > last.y! + 0.8)
    )
  })
  const next = taken ? -0.9 : 1.65
  // Boards that print another name than the pin map of their vendor; the title keeps the name of the map.
  const printed = s.param<Record<string, string>>('printed', {})
  const bare = (name: string) => name.replace(/^(GP)?IO(?=\d)/, '')
  const rows = columns.map((placed) => {
    const right = placed[0]!.x! < outline.x + outline.w / 2
    const places = placed.map((p) => {
      const [x, y] = [p.x! + (right ? 1.45 : -1.45), p.y!]
      const limit = obstacles
        .filter((o) => o.y < y + 0.7 && o.y + o.h > y - 0.7)
        .map((o) => (right ? o.x : -(o.x + o.w)))
        .filter((v) => v > (right ? x : -x) - 0.4)
      const room = Math.min(right ? outline.x + outline.w : -outline.x, ...limit) - (right ? x : -x) - 0.2
      return { p, x, y, room, name: printed[p.name] ?? p.name }
    })
    // Where room is short the numbers stand alone, as most boards print them.
    if (places.some(({ p, room }) => p.name !== bare(p.name) && room < letters(p.name) * 1.2))
      for (const q of places) q.name = bare(q.p.name)
    return { right, places, pitch: Math.abs(placed[1]!.y! - placed[0]!.y!) }
  })
  // Names stand beside their pins; squeezed letters stay readable down to two thirds of their width.
  // Without that room they stand upright along the row, or small between the pins: under their pin,
  // or on the whole board above it where something is close under a last pin.
  const fits = ({ name, room }: { name: string; room: number }) => room >= letters(name) * 0.68
  const slim = (q: { room: number }) => q.room >= 0.2
  const beside = rows.every(({ places }) => places.filter((q) => !fits(q)).length < 3)
  const upright = rows.every(({ places }) => places.every(slim))
  return rows
    .map(({ right, places, pitch }) => {
      const mixed = each && places.filter(fits).length >= places.length / 2
      const size = Math.min(1.45, Math.max(1.15, Math.min(...places.filter(fits).map((q) => q.room / letters(q.name)))))
      const anchor = right ? 'start' : 'end'
      return places
        .map((q) => {
          const { p, x, y, room, name } = q
          if ((each ? mixed : beside) && fits(q)) {
            const own = Math.min(size, Math.max(0.85, room / letters(name)))
            return label(x, y + own * 0.35, name, { size: own, color: ink, anchor, max: room })
          }
          const long = pitch * 0.88
          if (each) {
            const high = Math.min(1.05, (long / letters(name)) * 1.35, (room + 0.55) / 0.74)
            const foot = right ? p.x! + 1 + high * 0.74 : p.x! - 1
            return label(foot, y, name, { size: high, color: ink, anchor: 'middle', max: long * 0.95, rotate: -90 })
          }
          if (upright || (beside && slim(q))) {
            const high = Math.min(1.2, long / letters(name))
            const foot = right ? p.x! + 1 + high * 0.74 : p.x! - 1
            return label(foot, y, name, { size: high, color: ink, anchor: 'middle', max: long, rotate: -90 })
          }
          // Over a first pin close to the edge there is no room: its name stands beside it, along the edge.
          if (pitch >= 2.5 && next < 0 && y + next - 0.75 < outline.y)
            return label(p.x! + (right ? 1 : -1), outline.y + 0.9, name, {
              size: 0.8,
              color: ink,
              anchor: right ? 'start' : 'end',
              max: 3,
            })
          return pitch < 2.5 ? '' : label(p.x!, y + next, name, { size: 1.05, color: ink, anchor: 'middle', max: 2.3 })
        })
        .join('')
    })
    .join('')
}

/**
 * Screws of a bus, which `technical` explains as a whole: the heads are one block, their seats are the pins of
 * the library. The page opens the smallest thing under the pointer, so the block is the smaller one.
 */
const busRow = (row: PinRow) => {
  const at = row.pins.flatMap((p) => (p.x != null && p.y != null ? [[p, p.x, p.y] as const] : []))
  return (
    at.map(([p, x, y]) => part('pin', disc(x, y, 1.5, { fill: '#0F1214', opacity: 0.55 }), pinTitle(p))).join('') +
    part(
      'terminals',
      at
        .map(([, x, y], i) =>
          contact(
            i,
            disc(x, y, 1.25, { fill: '#C9CFD3', stroke: '#000000', sw: 0.12 }) +
              line(x - 0.85, y + 0.45, x + 0.85, y - 0.45, '#4A5359', 0.36),
          ),
        )
        .join(''),
      row.id,
    )
  )
}

const board: Template = (s) => {
  const outline = s.param<Outline>('board', { x: 0, y: 0, w: s.w, h: s.h, color: '#16191B' })
  const parts = s.param<BoardPart[]>('parts', [])
  const holes = s.param<[number, number, number][]>('holes', [])
  const rows = s.param<Record<string, RowStyle>>('rows', {})
  const ink = s.param('ink', '#E8ECEE')
  // The board throws a shadow of its own shape; sockets may stand far out over it.
  s.shadow = { top: s.h, r: 0 }
  // Screens and mounted boards lie above everything else.
  const above = (p: BoardPart) => p.k === 'display' || p.k === 'board'
  const below = parts.map((p) => (above(p) ? '' : boardPart(p, s.lamps)))
  for (const [kind, name, from, to] of s.param<Whole[]>('whole', [])) {
    below[from] = part(kind, below.slice(from, to + 1).join(''), name)
    below.fill('', from + 1, to + 1)
  }
  return (
    plate(outline, holes, s.param('ring', METAL), s.param('ring_width', 0.9), s.param('cuts', [])) +
    below.join('') +
    s.model.pins
      .map((row) =>
        rows[row.id] === 'screw' && row.id === 'RS485' ? busRow(row) : pinRow(row, rows[row.id] ?? 'header', outline),
      )
      .join('') +
    parts
      .filter(above)
      .map((p) => boardPart(p, s.lamps))
      .join('') +
    (s.param<boolean | 'each'>('names', true) ? pinNames(s, parts, holes, outline, ink) : '') +
    s
      .param<Print[]>('print', [])
      .map(([x, y, text, size, rotate]) => label(x, y, text, { size: size ?? 1.8, color: ink, weight: 600, rotate }))
      .join('')
  )
}

/** Families whose models are drawn from their parts. */
const FAMILIES = [
  'espressif-esp32',
  'espressif-esp32-s2',
  'espressif-esp32-s3',
  'espressif-esp32-c2',
  'espressif-esp32-c3',
  'espressif-esp32-c5',
  'espressif-esp32-c6',
  'espressif-esp32-c61',
  'espressif-esp32-h2',
  'espressif-esp32-p4',
  'espressif-esp32-s31',
  'ai-thinker-esp8266-modules',
  'ai-thinker-nodemcu',
  'ai-thinker-esp32-cam',
  'nodemcu-devkit',
  'lolin-d1-mini',
  'lolin-mini',
  'doit-esp32-devkit',
  'wireless-tag-wt32',
  'olimex-esp32-poe',
  'seeed-xiao',
  'lilygo-t-display',
  'lilygo-t-relay',
  'lilygo-t-can485',
  'arduino-nano-esp32',
  'adafruit-feather',
  'kincony-kc868',
  'raspberry-pi-pi-1',
  'raspberry-pi-pi-2',
  'raspberry-pi-pi-3',
  'raspberry-pi-pi-4',
  'raspberry-pi-pi-5',
  'raspberry-pi-zero',
  'raspberry-pi-pico',
  'raspberry-pi-compute-module',
  'raspberry-pi-io-board',
]

export const boards: Record<string, Template> = Object.fromEntries(FAMILIES.map((id) => [id, board]))
