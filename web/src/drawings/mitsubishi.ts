import {
  box,
  button,
  cardSlot,
  contact,
  cover,
  dial,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  LED,
  label,
  lcd,
  led,
  ledColumn,
  line,
  part,
  path,
  portCount,
  railClip,
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  slider,
  statusLed,
  type Template,
  terminals,
  usb,
  vents,
} from './kit.ts'

/** Light print on dark bodies and dark print on light ones. */
const INK = '#EEF2F4'
const PRINT = '#2A2F33'
const FAINT = '#A9B1B6'
const PIN = '#D2B469'
/** Unlit lenses of red and green input and output lamps. */
const RED_LENS = '#75605C'
const GREEN_LENS = '#5C6B61'

type Row = [string, boolean, keyof typeof LED]

/** Lamp names of this maker that the kit does not know, with the colours the maker uses. */
const OWN_LAMPS: Record<string, (on: Lamps) => [boolean, keyof typeof LED]> = {
  MODE: (on) => [on.power, 'green'],
  READY: (on) => [on.power, 'green'],
  'P RUN': (on) => [on.run, 'green'],
  'P.RUN': (on) => [on.run, 'green'],
  'BATT.V': () => [false, 'red'],
  BATT: () => [false, 'red'],
  BAT: () => [false, 'red'],
  ALM: (on) => [on.warning, 'red'],
  BATTERY: () => [false, 'yellow'],
  'PROG.E / CPU.E': (on) => [on.error, 'red'],
  '100M': (on) => [on.link, 'green'],
  'SD/RD': (on) => [on.link, 'green'],
}
const lamp = (name: string, on: Lamps): Row => {
  const own = OWN_LAMPS[name]
  return own ? [name, ...own(on)] : statusLed(name, on)
}
const lampRows = (names: string[], on: Lamps) => names.map((x) => lamp(x, on))

/** Largest letter size, up to `most`, at which the text needs no squeezing. */
const fitted = (text: string, width: number, most: number) => Math.min(most, width / (text.length * 0.6))

/** Round socket for a programming cable: eight contacts on FX, six on Q and L. */
function miniDin(cx: number, cy: number, r = 4.7, pins: 6 | 8 = 8) {
  const rows: [number, number][] = [
    [-0.36, 2],
    [0.02, pins === 8 ? 3 : 2],
    [0.38, pins === 8 ? 3 : 2],
  ]
  return part(
    'connector',
    disc(cx, cy, r, { fill: '#AEB6BB', stroke: '#000000', sw: 0.25 }) +
      disc(cx, cy, r * 0.82, { fill: '#121618' }) +
      box(cx - r * 0.18, cy - r * 0.8, r * 0.36, r * 0.28, { fill: '#AEB6BB' }) +
      rows
        .map(([dy, count]) =>
          each(count, (i) => disc(cx + (i - (count - 1) / 2) * r * 0.42, cy + dy * r, r * 0.09, { fill: PIN })),
        )
        .join(''),
  )
}

/**
 * Upright socket for a flat cable or a soldered plug: two columns of pins between two latches.
 * The contacts count row by row, or, with `columns`, down the right column and then down the left one.
 */
function pinSocket(x: number, y: number, w: number, h: number, pins: number, columns = false) {
  const rows = Math.max(1, pins / 2)
  const step = (h - 6) / rows
  const d = Math.min(0.9, step * 0.55)
  return part(
    'connector',
    (columns
      ? ''
      : box(x + w * 0.2, y - 1.1, w * 0.6, h + 2.2, { fill: '#8D959A', r: 0.5, stroke: '#000000', sw: 0.2 })) +
      box(x, y, w, h, { fill: '#15181A', r: 0.6, stroke: '#000000', sw: 0.25 }) +
      box(x + w * 0.17, y + 1.6, w * 0.66, h - 3.2, { fill: '#050708', r: 0.3, stroke: '#4A5257', sw: 0.2 }) +
      (columns ? '' : box(x + w * 0.83, y + h / 2 - 2.4, w * 0.17, 4.8, { fill: '#050708' })) +
      each(rows, (r) =>
        each(2, (c) =>
          contact(
            columns ? (1 - c) * rows + r : r * 2 + c,
            box(x + w * (0.37 + 0.26 * c) - d / 2, y + 3 + (r + 0.5) * step - d / 2, d, d, { fill: PIN }),
          ),
        ),
      ),
  )
}

/** Small terminals for thin wires: holes on one side, the screws that hold the wires on the other. */
const wires = (
  x: number,
  y: number,
  count: number,
  pitch: number,
  height: number,
  holesUp: boolean,
  fill = '#4A5055',
) =>
  part(
    'terminals',
    box(x, y, count * pitch, height, { fill, r: 0.5, stroke: '#000000', sw: 0.25 }) +
      each(count, (i) => {
        const cx = x + (i + 0.5) * pitch
        const d = pitch * 0.62
        return (
          contact(
            i,
            box(cx - d / 2, y + height * (holesUp ? 0.12 : 0.5), d, height * 0.38, { fill: '#07090A', r: 0.3 }) +
              disc(cx, y + height * (holesUp ? 0.74 : 0.26), pitch * 0.32, {
                fill: '#B9BCBE',
                stroke: '#000000',
                sw: 0.15,
              }) +
              line(
                cx - pitch * 0.22,
                y + height * (holesUp ? 0.74 : 0.26),
                cx + pitch * 0.22,
                y + height * (holesUp ? 0.74 : 0.26),
                '#3C454B',
                0.35,
              ),
          ) + (i ? line(x + i * pitch, y + 0.4, x + i * pitch, y + height - 0.4, '#000000', 0.2, 0.5) : '')
        )
      }),
  )

/** Upright slide switch around its centre. Two names stand above and below it, three beside it. */
const toggle = (cx: number, cy: number, at: number, names: string[], ink: string, h = 6.4, size = 1.4) =>
  slider(cx - 1.4, cy - h / 2, 2.8, h, at) +
  names
    .map((text, i) =>
      names.length < 3
        ? label(cx, cy + (i ? h / 2 + 1.7 : -h / 2 - 0.7), text, { size, color: ink, anchor: 'middle' })
        : label(cx + 2.2, cy + (i - 1) * (h / 2 - 0.8) + 0.5, text, { size, color: ink }),
    )
    .join('')

/** Two small potentiometers that the maker names together. */
const pots = (places: [number, number][], r = 2) =>
  part(
    'switch',
    places
      .map(
        ([x, y]) =>
          disc(x, y, r, { fill: '#D8DBDC', stroke: '#000000', sw: 0.2 }) +
          line(x - r * 0.6, y, x + r * 0.6, y, '#3C454B', 0.45) +
          line(x, y - r * 0.6, x, y + r * 0.6, '#3C454B', 0.45),
      )
      .join(''),
  )

/** Round push button. */
const pushButton = (cx: number, cy: number, r: number, fill = '#3A4248') =>
  part(
    'button',
    disc(cx, cy, r, { fill: '#8D959A', stroke: '#000000', sw: 0.25 }) +
      disc(cx, cy, r * 0.62, { fill, stroke: '#000000', sw: 0.2 }),
  )

/** Screw terminals below each other, with their names beside them. */
const screwColumn = (
  x: number,
  y: number,
  pitch: number,
  names: string[],
  ink: string,
  side: 'left' | 'right' = 'left',
  w = 8,
) =>
  part(
    'terminals',
    box(x, y, w, names.length * pitch, { fill: '#24272A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
      names
        .map(
          (_, i) =>
            contact(i, screw(x + w / 2, y + (i + 0.5) * pitch, Math.min(2.8, pitch * 0.36), 90)) +
            (i ? line(x + 0.5, y + i * pitch, x + w - 0.5, y + i * pitch, '#000000', 0.25, 0.6) : ''),
        )
        .join(''),
  ) +
  names
    .map((name, i) =>
      label(side === 'left' ? x - 1 : x + w + 0.6, y + (i + 0.5) * pitch + 0.7, name, {
        size: 1.9,
        color: ink,
        anchor: side === 'left' ? 'end' : 'start',
        max: 6.4,
      }),
    )
    .join('')

/* ---- FX and iQ-F: compact PLCs ---- */

/** Terminal names from a short text: `Y4-13` stands for the octal numbers 4 to 13, `.` for an unused place. */
const run = (text: string) =>
  text.split(' ').flatMap((t) => {
    const [, letter = '', from = '', to = ''] = /^([XY])(\d+)-(\d+)$/.exec(t) ?? []
    if (!letter) return [t === '.' ? '•' : t]
    const first = Number.parseInt(from, 8)
    return Array.from({ length: Number.parseInt(to, 8) - first + 1 }, (_, i) => letter + (first + i).toString(8))
  })

const SMALL = 'L ⏚ N S/S'
const LARGE = `${SMALL} . 0V 24V`
const SINGLES = '24V 0V COM0 Y0 COM1 Y1 COM2 Y2'
const FIFTHS = '24V 0V COM0 Y0-3 . COM1 Y4-7 . COM2 Y10-13 . COM3 Y14-17 .'

/**
 * Input and output side of the AC types, from the terminal layouts of the hardware manuals.
 * The order is a zigzag from the left: first the inner row on top and the outer row below.
 */
const FX_TERMINALS: Record<string, [string, string]> = {
  'fx3s-10': [`${SMALL} X0-5 . .`, `${SINGLES} COM3 Y3 . .`],
  'fx3s-14': [`${SMALL} X0-7`, `${SINGLES} Y3-5 .`],
  'fx3s-20': [`${SMALL} X0-13`, `${SINGLES} COM3 Y3 COM4 Y4-7 .`],
  'fx3s-30': [`${SMALL} S/S S/S X0-17`, `${SINGLES} Y3-5 COM3 Y6-11 COM4 Y12-15 .`],
  'fx3g-14': [`${SMALL} X0-7 . . . . . .`, `${SINGLES} COM3 Y3 COM4 Y4 COM5 Y5 . . . .`],
  'fx3g-24': [`${SMALL} X0-15`, `${SINGLES} COM3 Y3-5 COM4 Y6-11 .`],
  'fx3g-40': [`${SMALL} X0-27`, `${SINGLES} Y3 . COM3 Y4-7 . COM4 Y10-13 . COM5 Y14-17 .`],
  'fx3g-60': [`${SMALL} X0-43`, `${SINGLES} Y3 . COM3 Y4-7 . COM4 Y10-13 . COM5 Y14-17 . COM6 Y20-23 . COM7 Y24-27 .`],
  'fx3u-16': [`${LARGE} X0-7 . . . . .`, '. . Y0 Y0 Y1 Y1 Y2 Y2 Y3 Y3 Y4 Y4 Y5 Y5 Y6 Y6 Y7 Y7 . .'],
  'fx3u-32': [`${LARGE} X0-17 .`, 'COM1 Y0-3 . COM2 Y4-7 . COM3 Y10-13 . COM4 Y14-17 .'],
  'fx3u-48': [`${LARGE} X0-27 .`, 'COM1 Y0-3 . COM2 Y4-7 . COM3 Y10-13 . COM4 Y14-27 COM5'],
  'fx3u-64': [`${LARGE} 0V 24V X0-37 .`, 'COM1 Y0-3 . COM2 Y4-7 . COM3 Y10-13 . COM4 Y14-17 . COM5 Y20-37 COM6'],
  'fx3u-80': [
    `${LARGE} 0V 24V X0-17 . . X20-27 . . X30-37 . . X40-47 .`,
    'COM1 Y0-3 . COM2 Y4-7 . COM3 Y10-13 . COM4 Y14-17 . COM5 Y20-27 . . . COM6 Y30-37 . COM7 Y40-47 .',
  ],
  'fx3u-128': [
    `${LARGE} 0V 24V X0-77 .`,
    'COM1 Y0-3 COM2 Y4-7 COM3 Y10-13 COM4 Y14-17 COM5 Y20-27 COM6 Y30-37 COM7 Y40-47 COM8 Y50-57 COM9 Y60-67 COM10 Y70-77',
  ],
  'fx5s-30': [`${SMALL} X0-17`, '24V 0V COM0 Y0-3 COM1 Y4-7 COM2 Y10-12 COM3 Y13-15'],
  'fx5s-40': [`${SMALL} X0-27`, FIFTHS],
  'fx5s-60': [`${SMALL} X0-43`, `${FIFTHS} COM4 Y20-23 . COM5 Y24-27 .`],
  'fx5uj-24': [`${SMALL} X0-15`, '24V 0V COM0 Y0-2 COM1 Y3-5 COM2 Y6-11 .'],
  'fx5uj-40': [`${SMALL} X0-27`, FIFTHS],
  'fx5uj-60': [`${SMALL} X0-43`, `${FIFTHS} COM4 Y20-23 . COM5 Y24-27 .`],
  'fx5u-32': [`${LARGE} X0-17 .`, 'COM0 Y0-3 . COM1 Y4-7 . COM2 Y10-13 . COM3 Y14-17 .'],
  'fx5u-64': [`${LARGE} 0V 24V X0-37 .`, 'COM0 Y0-3 . COM1 Y4-7 . COM2 Y10-13 . COM3 Y14-17 . COM4 Y20-37 COM5'],
  'fx5u-80': [
    `${LARGE} 0V 24V X0-17 . . X20-27 . . X30-37 . . X40-47 .`,
    'COM0 Y0-3 . COM1 Y4-7 . COM2 Y10-13 . COM3 Y14-17 . COM4 Y20-27 . . . COM5 Y30-37 . COM6 Y40-47 .',
  ],
}

/** Lines whose manuals show the blocks of another line, name for name. */
const SAME_BLOCKS: Record<string, string> = { FX1S: 'fx3s', FX1N: 'fx3g', FX2N: 'fx3u', FX3GE: 'fx3g' }

/** The two lists for a type such as "FX3U-64M"; a type without a layout gets screws without names. */
function fxTerminals(s: Scene): [string[], string[]] {
  const [, series = '', points = ''] = /(FX\w+)-(\d+)/.exec(s.model.name) ?? []
  const lists = FX_TERMINALS[`${SAME_BLOCKS[series] ?? series.toLowerCase()}-${points}`]
  return lists ? [run(lists[0]), run(lists[1])] : [[], []]
}

interface FxLook {
  body: string
  face: string
  /** Colour of the terminal block or of its closed flap. */
  block: string
  strip: string
  stripInk: string
  ink: string
  lens: string
  /** The flaps over the terminals are drawn closed. */
  flap?: boolean
}

/** Height of a terminal block with its name strip. */
const BLOCK = 21

/**
 * Two staggered rows of screws and a name strip next to the face. The number of names gives the columns,
 * unused places carry a dot, as on the real blocks. Contacts count along the upper row, then the lower one.
 */
function fxBlock(x: number, y: number, w: number, list: string[], look: FxLook, bottom: boolean) {
  const columns = list.length ? Math.ceil(list.length / 2) : Math.round(w / 9.6)
  const swap = bottom ? 0 : 1
  const names = Array.from({ length: columns * 2 }, (_, i) => list[i] ?? '•')
  const pitch = w / (columns + 0.5)
  const cx = (i: number) => x + pitch * (Math.floor(i / 2) + (i % 2 ? 1 : 0.5))
  const stripY = bottom ? y + 0.6 : y + BLOCK - 5.4
  const blockY = bottom ? y + 6 : y + 0.6
  // Tier 0 is the row at the edge of the device.
  const tier = (k: number) => blockY + (bottom ? 1 - k : k) * 7.1
  const r = Math.min(pitch * 0.34, 2.8)
  const holders = look.flap
    ? cover(x - 3, blockY, w + 6, 14.2, look.block, 0.8) +
      box(x - 1.5, blockY + (bottom ? 10.6 : 1.2), w + 3, 2.4, { fill: '#000000', opacity: 0.28, r: 0.4 }) +
      each(columns, (i) =>
        box(x + pitch * (i + 0.75) - 1.1, blockY + (bottom ? 10.6 : 1.2), 2.2, 2.4, { fill: '#0C0F11', r: 0.3 }),
      ) +
      box(x + w / 2 - 7, blockY + (bottom ? 1.2 : 11.6), 14, 1.4, { fill: '#FFFFFF', opacity: 0.12, r: 0.7 })
    : part(
        'terminals',
        box(x, blockY, w, 14.2, { fill: look.block, r: 0.6, stroke: '#000000', sw: 0.25 }) +
          line(x + 0.6, blockY + 7.1, x + w - 0.6, blockY + 7.1, '#000000', 0.3, 0.6) +
          names
            .map((_, i) => {
              const top = tier((i + swap) % 2)
              // The names start with the lower row of both blocks.
              const upper = i % 2 === 1
              return (
                (i > 1 || i % 2
                  ? line(cx(i) - pitch / 2, top + 0.5, cx(i) - pitch / 2, top + 6.6, '#000000', 0.35, 0.55)
                  : '') +
                contact(
                  Math.floor(i / 2) + (upper ? 0 : columns),
                  disc(cx(i), top + 3.55, r, { fill: '#B9BCBE', stroke: '#000000', sw: 0.2 }) +
                    line(cx(i) - r * 0.6, top + 3.55, cx(i) + r * 0.6, top + 3.55, '#3C454B', 0.45) +
                    line(cx(i), top + 3.55 - r * 0.6, cx(i), top + 3.55 + r * 0.6, '#3C454B', 0.45),
                )
              )
            })
            .join(''),
      )
  return (
    holders +
    box(x, stripY, w, 4.8, { fill: look.strip, r: 0.3 }) +
    names
      .map((name, i) =>
        label(cx(i), stripY + (((i + swap) % 2 === 0) !== bottom ? 2 : 4.2), name, {
          size: Math.min(1.9, pitch * 0.26),
          color: look.stripInk,
          anchor: 'middle',
          max: pitch * 0.92,
        }),
      )
      .join('')
  )
}

/** Body, terminal blocks and raised face of a compact PLC. The blocks leave `left` and `right` millimetres free. */
function fxBody({ w, h }: Scene, look: FxLook, top: string[], bottom: string[], left = 8, right = 8) {
  const hole = (x: number, y: number) =>
    disc(x, y, 2.3, { fill: '#000000', opacity: 0.25 }) + disc(x, y, 1.7, { fill: '#14181A' })
  return (
    railClip(w * 0.2, h - 0.9) +
    railClip(w * 0.8 - 8, h - 0.9) +
    housing(0, 0, w, h, look.body) +
    hole(4, 4.6) +
    hole(w - 4, h - 4.6) +
    cover(1.6, BLOCK + 1, w - 3.2, h - 2 * BLOCK - 2, look.face, 1) +
    fxBlock(left, 0.6, w - left - right, top, look, false) +
    fxBlock(left, h - BLOCK - 0.6, w - left - right, bottom, look, true)
  )
}

/** Input or output lamps in groups of eight, numbered in octal. */
function ioLamps(x: number, y: number, w: number, count: number, name: 'IN' | 'OUT', look: FxLook) {
  const groups = Math.ceil(count / 8)
  const perRow = Math.max(1, Math.min(groups, Math.floor((w - 5.5) / 20)))
  const gw = Math.min((w - 5.5) / perRow, 29)
  const pitch = (gw - 4) / 8
  const r = Math.min(0.85, pitch * 0.33)
  return (
    label(x, y + 4, name, { size: 2.2, color: look.ink, weight: 600 }) +
    each(Math.min(8 * perRow, count), (i) =>
      label(x + 5.5 + Math.floor(i / 8) * gw + 3.4 + (i % 8) * pitch, y + 1.5, String(i % 8), {
        size: Math.min(1.6, pitch * 0.62),
        color: look.ink,
        anchor: 'middle',
      }),
    ) +
    each(count, (i) => {
      const g = Math.floor(i / 8)
      const gx = x + 5.5 + (g % perRow) * gw
      const cy = y + 3.3 + Math.floor(g / perRow) * 3.9
      return (
        (i % 8
          ? ''
          : label(gx + 1.8, cy + 0.55, g ? `${g.toString(8)}0` : '', { size: 1.5, color: look.ink, anchor: 'end' })) +
        led(gx + 3.4 + (i % 8) * pitch, cy, false, 'red', { r, off: look.lens, io: [name === 'IN' ? 'in' : 'out', i] })
      )
    })
  )
}
const ioHeight = (w: number, count: number) => {
  const groups = Math.ceil(count / 8)
  return 5 + (Math.ceil(groups / Math.max(1, Math.min(groups, Math.floor((w - 5.5) / 20)))) - 1) * 3.9
}

/** Lamps of the small types: rows of four, each with its number below. */
const smallLamps = (x: number, y: number, count: number, name: 'IN' | 'OUT', look: FxLook) =>
  label(x - 1.6, y + 0.7, name, { size: 1.9, color: look.ink, weight: 600, anchor: 'end' }) +
  each(count, (i) => {
    const cx = x + (i % 4) * 2.6
    const cy = y + Math.floor(i / 4) * 2.9
    return (
      led(cx, cy, false, 'red', { r: 0.62, off: look.lens, io: [name === 'IN' ? 'in' : 'out', i] }) +
      label(cx, cy + 1.75, i.toString(8), { size: 1.15, color: look.ink, anchor: 'middle' })
    )
  })
const smallHeight = (count: number) => (Math.ceil(count / 4) - 1) * 2.9

const FX1: FxLook = {
  body: '#D3D2C9',
  face: '#E0DFD7',
  block: '#4A4F52',
  strip: '#EFEEE8',
  stripInk: PRINT,
  ink: PRINT,
  lens: RED_LENS,
}
const FX2: FxLook = { ...FX1, body: '#C9C9C2', face: '#D6D6CF', block: '#24272A' }
const FX3: FxLook = {
  body: '#34373A',
  face: '#4D5256',
  block: '#1D2022',
  strip: '#C9CDCF',
  stripInk: '#202427',
  ink: INK,
  lens: RED_LENS,
}
const FX5: FxLook = {
  body: '#25282B',
  face: '#33373B',
  block: '#3C4145',
  strip: '#191C1E',
  stripInk: '#DDE3E6',
  ink: INK,
  lens: GREEN_LENS,
  flap: true,
}

const inputsOf = (s: Scene) => s.model.digital_inputs ?? 16
const outputsOf = (s: Scene) => s.model.digital_outputs ?? 16

/**
 * Narrow FX with flat cable sockets instead of screws (FX2NC, FX3UC). The supply plug is on the underside.
 * Every 32 points take 25.7 mm, inputs on the left and outputs on the right.
 */
function fxNarrow(s: Scene, look: FxLook, leds: string[]) {
  const { w, h, model, lamps } = s
  const pairs = Math.max(1, Math.ceil(inputsOf(s) / 16))
  const step = pairs > 1 ? (w - 34) / (pairs - 1) : 0
  const field = (p: number, side: 0 | 1) => {
    const first = p * 16
    const letter = side ? 'Y' : 'X'
    const count = Math.min(16, (side ? outputsOf(s) : inputsOf(s)) - first)
    const x = p * step + (side ? 29.2 : 8.6)
    const sx = p * step + (side ? 20.2 : 11)
    return (
      each(count, (k) => {
        const y = 12.9 + k * 1.36
        return (
          led(x, y, false, 'red', { r: 0.5, off: look.lens, io: [side ? 'out' : 'in', first + k] }) +
          label(x - 1.1, y + 0.45, letter + (first + k).toString(8), { size: 1.3, color: look.ink, anchor: 'end' })
        )
      }) +
      pinSocket(sx, 38.6, 8.3, 46.4, 20) +
      label(side ? sx + 9 : sx - 0.7, 44, letter + first.toString(8), {
        size: 1.7,
        color: look.ink,
        anchor: side ? 'start' : 'end',
      })
    )
  }
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, look.body) +
    cover(1, 1, w - 2, 34.4, look.face, 0.8) +
    label(w - 2.4, 4.2, model.name, { size: 2.2, color: look.ink, anchor: 'end', weight: 700, max: 15.4 }) +
    ledColumn(8.6, 2.9, 2, lampRows(leds, lamps), {
      side: 'left',
      size: 1.35,
      r: 0.6,
      color: look.ink,
      max: 6,
    }) +
    box(11.1, 5, 4.6, 6, { fill: '#8D959A', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    toggle(13.4, 8, lamps.run ? 0 : 1, ['RUN', 'STOP'], look.ink, 5.4) +
    miniDin(16.4, 24.6, 5.8) +
    each(pairs, (p) => field(p, 0) + field(p, 1) + (p ? seam(p * step + 4.2, 2, p * step + 4.2, 34.6) : ''))
  )
}

/** FX1S and FX1N: cover for an add-on board above, below it the open flap over socket, potentiometers and switch. */
const fx1: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const extendable = param<string>('line', 'fx1s') === 'fx1n'
  const right = w - (extendable ? 13 : 3)
  const [ins, outs] = [inputsOf(s), outputsOf(s)]
  const [top, bottom] = fxTerminals(s)
  const small = w <= 100
  const x = small ? right - 9.4 : 45
  const low = h - BLOCK - 3
  return (
    fxBody(s, FX1, top, bottom) +
    cover(3.4, 23.4, 36.6, 29, '#D0CFC6', 1) +
    label(6, 29, 'MELSEC', { size: 2.2, color: '#5F6668', weight: 600 }) +
    label(6, 34.4, model.name, { size: 3.6, color: PRINT, weight: 700 }) +
    (model.order_code ? label(6, 38.4, model.order_code, { size: 1.8, color: PRINT, max: 32 }) : '') +
    vents(24, 43, 13, 6, 3, { color: '#6A7072' }) +
    recess(3.4, 53.4, 36.6, 14.2, '#9A9B94') +
    miniDin(16.4, 60.5, 5.6) +
    pots([
      [27.6, 57.4],
      [27.6, 63.6],
    ]) +
    label(25.2, 58, 'VR1', { size: 1.4, color: PRINT, anchor: 'end' }) +
    label(25.2, 64.2, 'VR2', { size: 1.4, color: PRINT, anchor: 'end' }) +
    toggle(34.4, 60.6, lamps.run ? 0 : 1, ['RUN', 'STOP'], PRINT) +
    (small
      ? smallLamps(x, 25, ins, 'IN', FX1) + smallLamps(x, low - smallHeight(outs), outs, 'OUT', FX1)
      : ioLamps(x, 24.4, right - x, ins, 'IN', FX1) +
        ioLamps(x, low - ioHeight(right - x, outs), right - x, outs, 'OUT', FX1)) +
    ledColumn(right - 1.6, small ? 40.6 : 44, 3, lampRows(['POWER', 'RUN', 'ERROR'], lamps), {
      side: 'left',
      size: 1.7,
      r: 0.85,
      color: PRINT,
    }) +
    (extendable ? cover(w - 12, 31, 10.4, 28, '#C4C4BB', 0.6) + vents(w - 9.4, 35, 5, 20, 5) : '')
  )
}

const fx2n: Template = (s) => {
  const { w, h, model, lamps } = s
  const x = 37
  const right = w - 13
  const out = outputsOf(s)
  const outY = h - BLOCK - 3 - ioHeight(right - x, out)
  const two = 'PROG.E / CPU.E'
  const names = ['POWER', 'RUN', 'BATT.V', two]
  const [top, bottom] = fxTerminals(s)
  return (
    fxBody(s, FX2, top, bottom, 35, 12) +
    // The removable blocks are held by a screw at each end.
    screw(w - 9, 5, 1.6) +
    screw(33, h - 5, 1.6) +
    // Left end: cover of the slot for an add-on board, below it the open flap over switch and socket.
    cover(2, 25.4, 17.4, 37, '#E4E3DC', 1) +
    vents(5, 29, 11.4, 9, 4, { color: '#6A7072' }) +
    label(21.4, 30, 'MELSEC', { size: 2, color: '#5F6668', weight: 600, max: 13 }) +
    recess(2, 66, 29, 22.4, '#84867F') +
    toggle(8.6, 77.2, lamps.run ? 0 : 1, ['RUN', 'STOP'], PRINT) +
    miniDin(21, 77.4, 6) +
    box(x - 1.4, 24.2, right - x + 1.4, ioHeight(right - x, inputsOf(s)) + 1.2, { fill: '#BCBDB6', r: 0.6 }) +
    box(x - 1.4, outY - 0.4, right - x + 1.4, ioHeight(right - x, out) + 1.2, { fill: '#BCBDB6', r: 0.6 }) +
    ioLamps(x, 24.6, right - x, inputsOf(s), 'IN', FX2) +
    ioLamps(x, outY, right - x, out, 'OUT', FX2) +
    label(x, 47.4, model.name, { size: 5, color: PRINT, weight: 700, max: right - x - 24 }) +
    (model.order_code ? label(x, 51.4, model.order_code, { size: 2, color: PRINT, max: right - x - 24 }) : '') +
    // The lowest lamp has two names: it flashes for the program and is lit for the processor.
    names
      .map((name, i) => {
        const y = 38 + i * 4.8
        const [, lit, color] = lamp(name, lamps)
        const print = { size: 2, color: PRINT, max: 11 }
        return (
          led(right - 11, y, lit, color, { r: 1.05, name }) +
          (name === two
            ? label(right - 9, y - 0.4, 'PROG.E', print) + label(right - 9, y + 2, 'CPU.E', print)
            : label(right - 9, y + 0.7, name, print))
        )
      })
      .join('') +
    cover(w - 11, 32, 9.4, h - 64, '#B7B8B1', 0.6)
  )
}

const fx2: Template = (s) =>
  s.param<string>('line', 'fx2n') === 'fx2nc' ? fxNarrow(s, FX2, ['POWER', 'RUN', 'BATT', 'ERROR']) : fx2n(s)

/** RJ45 socket that stands on its side: contacts on the right and latch on the left, or the other way round. */
const rj45Upright = (x: number, y: number, wide: number, high: number, link: boolean, contactsLeft = false) =>
  contactsLeft
    ? group(x, y + high, rj45(0, 0, { w: high, h: wide, link }), -90)
    : group(x + wide, y, rj45(0, 0, { w: high, h: wide, link }), 90)

/** The same socket with its contacts on the left, on fronts that print a name beside each of its two lamps. */
const namedRj45 = (
  x: number,
  y: number,
  wide: number,
  high: number,
  lamps: Lamps,
  print: (y: number, text: string) => string,
) =>
  rj45Upright(x, y, wide, high, lamps.link, true) +
  ['100M', 'SD/RD']
    .map((name, i) => {
      const [, lit, color] = lamp(name, lamps)
      const cy = y + high * (i ? 0.89 : 0.11)
      return led(x + wide * 0.85, cy, lit, color, { w: wide * 0.14, h: high * 0.16, name }) + print(cy + 0.5, name)
    })
    .join('')

/** Sockets whose lamps are called L ER and LINK: with a connection only the lower one shines, L ER means an error. */
const linkRj45 = (x: number, y: number, wide: number, high: number, link: boolean, contactsLeft = false) =>
  rj45Upright(x, y, wide, high, false, contactsLeft) +
  (link
    ? box(x + wide * (contactsLeft ? 0.78 : 0.08), y + high * 0.81, wide * 0.14, high * 0.16, { fill: LED.green })
    : '')

/** FX3GE: an FX3G with a part on its left for Ethernet and the analogue terminals. */
function fx3ge(s: Scene) {
  const { w, h, lamps } = s
  const part = 45
  const plug = (x: number, y: number, names: string[], ty: number) =>
    terminals(x, y, names.length, { pitch: 4, height: 8, type: 'screw', color: FX3.block }) +
    names.map((t, i) => label(x + 2 + i * 4, ty, t, { size: 1.5, color: INK, anchor: 'middle' })).join('')
  const title = (x: number, y: number, text: string) =>
    label(x, y, 'ANALOG', { size: 1.8, color: INK }) + label(x, y + 2.4, text, { size: 1.8, color: INK })
  return (
    group(
      part,
      0,
      fx3({
        ...s,
        w: w - part,
        param: (key, fallback) => (key === 'line' ? ('fx3g' as typeof fallback) : s.param(key, fallback)),
      }),
    ) +
    housing(0, 0, part, h, FX3.body) +
    cover(1.6, 17.4, part - 3.2, h - 34.8, FX3.face, 1) +
    title(5, 7, 'INPUT') +
    plug(17.4, 3.2, ['V1+', 'I1+', 'V2+', 'I2+', 'VI-'], 14.4) +
    ledColumn(8, 35, 3.1, lampRows(['100M', 'SD/RD', 'ERR', 'OPEN'], lamps), { size: 1.8, r: 0.9, color: INK }) +
    rj45Upright(7, 49.6, 13.6, 15.6, lamps.link, true) +
    label(7, 68.4, '10BASE-T/100BASE-TX', { size: 1.7, color: INK, max: 24 }) +
    title(5, h - 9, 'OUTPUT') +
    plug(27, h - 11.2, ['V+', 'I+', 'VI-'], h - 12.8)
  )
}

/** FX3S: cover for an add-on board on the left, the lamps next to switch, potentiometers and sockets at the right end. */
function fx3s(s: Scene) {
  const { w, h, model, lamps } = s
  const x = w - 28.6
  const board = Math.min(33.4, x - 8.4)
  const outs = outputsOf(s)
  const low = h - BLOCK - 2.6
  return (
    fxBody(s, FX3, ...fxTerminals(s)) +
    cover(1.8, 22.6, board, h - 45.2, '#5F656A', 1) +
    label(4, 60, 'MELSEC', { size: 1.9, color: FAINT, weight: 600, max: board - 4 }) +
    label(4, 65, model.name, { size: fitted(model.name, board - 4, 3.4), color: INK, weight: 700 }) +
    vents(5, 28, board - 6, 9, 4) +
    smallLamps(x, 25, inputsOf(s), 'IN', FX3) +
    ledColumn(w - 20.8, 40.4, 2.8, lampRows(['POW', 'RUN', 'ERR'], lamps), {
      side: 'left',
      size: 1.7,
      r: 0.8,
      color: INK,
    }) +
    smallLamps(x, low - smallHeight(outs), outs, 'OUT', FX3) +
    recess(w - 17.8, 22.6, 15.8, h - 45.2, '#1F2325') +
    toggle(w - 14.6, 28.6, lamps.run ? 0 : 1, ['RUN', 'STOP'], INK) +
    box(w - 10.6, 23.6, 7, 12.4, { stroke: '#8D959A', sw: 0.4, r: 0.4 }) +
    pots([
      [w - 7.1, 26.7],
      [w - 7.1, 32.9],
    ]) +
    label(w - 7.1, 38.4, 'VR1 VR2', { size: 1.4, color: INK, anchor: 'middle' }) +
    label(w - 9.9, 45.6, 'USB', { size: 1.6, color: INK, anchor: 'middle' }) +
    usb(w - 13.8, 46.6, 'mini') +
    label(w - 9.9, 54.2, 'RS-422', { size: 1.6, color: INK, anchor: 'middle' }) +
    miniDin(w - 9.9, 61, 5.6)
  )
}

const fx3: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('line', 'fx3u')
  if (kind === 'fx3ge') return fx3ge(s)
  if (kind === 'fx3uc') return fxNarrow(s, FX3, ['POW', 'RUN', 'BAT', 'ERR'])
  if (kind === 'fx3s') return fx3s(s)
  const out = outputsOf(s)
  const [top, bottom] = fxTerminals(s)
  const panel = (x: number, y: number, pw: number, ph: number) => box(x, y, pw, ph, { fill: '#1B1E20', r: 0.7 })

  if (kind === 'fx3u') {
    const x = 30
    const right = w - 13
    const outY = h - BLOCK - 4 - ioHeight(right - x, out)
    return (
      fxBody(s, FX3, top, bottom, 28, 12) +
      // Left end: battery cover, cover of the slot for an add-on board, switch and socket in the lower corner.
      cover(8, 1, 17, 33, '#5A6065', 1) +
      box(10.6, 27.6, 11.8, 2.4, { fill: '#000000', opacity: 0.35, r: 1 }) +
      cover(1.2, 36.6, 20.4, 31.6, '#6A7075', 1) +
      disc(21.6, 52.4, 3.4, { fill: FX3.face }) +
      recess(3.6, 70.2, 23, 18.6, '#1F2325') +
      toggle(8.8, 79.6, lamps.run ? 0 : 1, ['RUN', 'STOP'], INK) +
      miniDin(19.6, 79.4, 6) +
      panel(x - 1.6, 24, right - x + 1.6, ioHeight(right - x, inputsOf(s)) + 1.6) +
      panel(x - 1.6, outY - 0.6, right - x + 1.6, ioHeight(right - x, out) + 1.6) +
      ioLamps(x, 24.6, right - x, inputsOf(s), 'IN', FX3) +
      ioLamps(x, outY, right - x, out, 'OUT', FX3) +
      label(x, 43, 'MELSEC', { size: 2.2, color: FAINT, weight: 600 }) +
      label(x, 49.4, model.name, { size: 5, color: INK, weight: 700, max: right - x - 24 }) +
      ledColumn(right - 3, 38.6, 4.5, lampRows(['POWER', 'RUN', 'BATT', 'ERROR'], lamps), {
        side: 'left',
        size: 2,
        r: 1.05,
        color: INK,
        max: 11,
      }) +
      cover(w - 11, 32, 9.4, h - 64, '#5A5E62', 0.6)
    )
  }

  // FX3G: open flap over switch, potentiometers and sockets on the left, then one or two covers for add-on boards.
  const right = w - 14
  const pw = inputsOf(s) > 24 ? 52 : 31
  const x = right - pw
  const boards = w > 100 ? 2 : 1
  const bw = Math.min(35.6, (x - 20) / boards - 1)
  const outY = h - BLOCK - 2.4 - ioHeight(pw + 9, out)
  return (
    fxBody(s, FX3, top, bottom) +
    recess(1.8, 22.6, 15.6, h - 45.2, '#1F2325') +
    toggle(5.6, 28.6, lamps.run ? 0 : 1, ['RUN', 'STOP'], INK) +
    pots([
      [12.8, 26.2],
      [12.8, 32.6],
    ]) +
    label(12.8, 36.6, 'VR1 VR2', { size: 1.4, color: INK, anchor: 'middle' }) +
    label(9.6, 44.6, 'RS-422', { size: 1.6, color: INK, anchor: 'middle' }) +
    miniDin(9.6, 51.4, 5.6) +
    label(9.6, 60.8, 'USB', { size: 1.6, color: INK, anchor: 'middle' }) +
    usb(5.7, 61.8, 'mini') +
    each(boards, (i) => cover(18.6 + i * (bw + 1), 22.6, bw, h - 45.2, '#6A7075', 1)) +
    vents(22, 28, bw - 7, 11, 4) +
    label(21, 60, 'MELSEC', { size: 1.9, color: FAINT, weight: 600, max: bw - 4 }) +
    label(21, 65, model.name, { size: fitted(model.name, bw - 4, 3.8), color: INK, weight: 700 }) +
    ioLamps(x, 22.4, pw + 9, inputsOf(s), 'IN', FX3) +
    ledColumn(right - 7, 40, 3, lampRows(['POW', 'RUN', 'ERR', 'ALM'], lamps), {
      side: 'left',
      size: 1.8,
      r: 0.95,
      color: INK,
    }) +
    ioLamps(x, outY, pw + 9, out, 'OUT', FX3) +
    cover(w - 12.6, 36.4, 11, 20, '#5A5E62', 0.6)
  )
}

/** Block with spring clamps and two holes in each row. The contacts count row by row. */
const springBlock = (x: number, y: number, w: number, h: number, rows: number) => {
  const step = (h - 1.2) / rows
  return part(
    'terminals',
    box(x, y, w, h, { fill: '#4A5055', r: 0.6, stroke: '#000000', sw: 0.25 }) +
      each(rows * 2, (i) => {
        const cx = x + w * (i % 2 ? 0.73 : 0.27)
        const cy = y + 0.6 + (Math.floor(i / 2) + 0.5) * step
        return contact(
          i,
          box(cx - 2.5, cy - 1, 2, 2, { fill: '#C9CED1', r: 0.3, stroke: '#000000', sw: 0.12 }) +
            disc(cx + 1.2, cy, 1.15, { fill: '#07090A' }),
        )
      }),
  )
}

/**
 * FX5UC: open flap, network and RS-485 on the left; every further 20.1 mm a column with an input block above
 * and an output block below. The supply plug is on the underside.
 */
const fx5uc: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const spring = param<string>('terminals', 'connector') === 'spring'
  const columns = 1 + Math.round((w - (spring ? 48.1 : 42.1)) / 20.1)
  const each8 = inputsOf(s) / columns / 8
  const block = (c: number, input: boolean) => {
    const y = input ? 4.4 : 47.4
    const x = (spring ? 29.2 : 26.2) + c * 20.1
    const first = c * each8 * 8
    const letter = input ? 'X' : 'Y'
    const lx = x + 15
    // The relay type has a block for every eight points and the lamps of both at the right edge.
    const [from, count] = each8 > 1 ? [first, each8 * 8] : [0, c === columns - 1 ? columns * 8 : 0]
    if (!spring)
      return (
        pinSocket(x, y, 9.4, 40.6, 20) +
        label(x + 12.5, input ? 42.8 : 49.6, input ? 'IN' : 'OUT', {
          size: 1.7,
          color: INK,
          anchor: 'middle',
          weight: 600,
        }) +
        // The device has one column of 16 lamps and DISP chooses what it shows. The live view needs a lamp for
        // every output too, so they stand in short rows of two above the switch.
        each(count, (k) => {
          const px = x + (input ? 12.6 : k % 2 ? 14.6 : 12)
          const cy = input ? 7.2 + k * 2 : 53 + Math.floor(k / 2) * 1.8
          const number = (from + k).toString(8)
          return (
            led(px, cy, false, 'green', {
              r: input ? 0.6 : 0.45,
              off: GREEN_LENS,
              io: [input ? 'in' : 'out', from + k],
            }) +
            label(px - (input ? 0.9 : 0.75), cy + 0.42, k ? number : letter + number, {
              size: input ? 1.25 : 1.05,
              color: INK,
              anchor: 'end',
              max: input ? 2.4 : 1.7,
            })
          )
        })
      )
    return (
      springBlock(x, y, 13.6, 40.6, 9) +
      each(8, (k) => {
        const pair = each8 > 1 ? `${k} 1${k}` : (first + k).toString(8)
        return label(x - 0.6, y + 3.4 + k * 4.38, pair, { size: 1.3, color: INK, anchor: 'end' })
      }) +
      label(x - 0.6, y + 38.4, input ? `S/S${each8 > 1 ? '' : c}` : `COM${c}`, {
        size: 1.3,
        color: INK,
        anchor: 'end',
        max: 3.6,
      }) +
      (count ? label(lx - 0.6, y + 1.4, input ? 'IN' : 'OUT', { size: 1.4, color: INK, weight: 600 }) : '') +
      each(count, (k) => {
        const cy = y + 3.6 + k * 2
        return (
          led(lx, cy, false, 'green', { r: 0.6, off: GREEN_LENS, io: [input ? 'in' : 'out', from + k] }) +
          label(lx + 1, cy + 0.45, (k % 16 ? '' : letter) + (from + k).toString(8), { size: 1.25, color: INK })
        )
      })
    )
  }
  const small = { side: 'left' as const, size: 1.2, r: 0.6, color: INK }
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, FX5.body) +
    label(w - 1.4, 2.9, model.name, { size: 1.9, color: INK, anchor: 'end', weight: 700, max: w - 27 }) +
    // Upper left: lamps, and under the open flap switch, button and card slot.
    recess(0.8, 0.8, 23.4, 33, '#17191B') +
    ledColumn(6.6, 7, 2, lampRows(['PWR', 'ERR', 'P.RUN', 'BAT'], lamps), small) +
    ledColumn(6.6, 17, 4, lampRows(['CARD', 'SD/RD'], lamps), small) +
    ledColumn(6.6, 25, 2, lampRows(['RD', 'SD'], lamps), small) +
    label(1.4, 29.4, 'RS-485', { size: 1.2, color: INK, max: 5 }) +
    toggle(10.4, 9.4, lamps.run ? 0 : 0.5, ['RUN', 'STOP', 'RESET'], INK, 7, 1.25) +
    label(5.5, 19.5, 'LAN', { size: 1.2, color: INK, anchor: 'end' }) +
    pushButton(12.2, 26.2, 2.5) +
    label(12.4, 32.2, 'SD CARD OFF', { size: 1.25, color: INK, anchor: 'middle', max: 9.4 }) +
    cardSlot(18, 5.6, { w: 25, h: 3.4, vertical: true }) +
    rj45Upright(9.2, 36, 14, 15.6, lamps.link) +
    label(1.6, 40, 'LAN', { size: 1.5, color: INK }) +
    label(1.4, 58.6, 'RS-485', { size: 1.5, color: INK }) +
    group(19.6, 61, wires(0, 0, 5, 3.86, 12, true), 90) +
    ['RDA', 'RDB', 'SDA', 'SDB', 'SG']
      .map((t, i) => label(6.9, 63.4 + i * 3.86, t, { size: 1.5, color: INK, anchor: 'end' }))
      .join('') +
    screw(13.4, 58.4, 1.3) +
    screw(13.4, 83, 1.3) +
    each(columns, (c) => block(c, true) + block(c, false)) +
    (spring
      ? ''
      : slider(w - 4.1, 75.6, 2.6, 7.6, 0) +
        label(w - 2.8, 70.2, 'DISP', { size: 1.4, color: INK, anchor: 'middle' }) +
        label(w - 2.8, 74.8, 'IN', { size: 1.3, color: INK, anchor: 'middle' }) +
        label(w - 2.8, 85.2, 'OUT', { size: 1.3, color: INK, anchor: 'middle' }))
  )
}

const iqF: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('line', 'fx5u')
  if (kind === 'fx5uc') return fx5uc(s)
  const out = outputsOf(s)
  const side = { side: 'left' as const, size: 1.8, r: 0.9, color: INK }
  const face = h - 45.2
  const stop = lamps.run ? 0 : 0.5
  const large = kind === 'fx5u'
  const extendable = kind !== 'fx5s'
  const right = w - (extendable ? 13 : 3)
  const pw = large ? w - 117 : inputsOf(s) > 24 ? 56 : 32
  const x = right - pw
  const outY = h - BLOCK - 2.2 - ioHeight(pw, out)
  const bay = large ? 64 : 27.6
  const leds = ['PWR', 'ERR', 'P.RUN', ...(large ? ['BAT'] : kind === 'fx5uj' ? ['CARD', 'SD/RD'] : ['SD/RD'])]
  const lx = large ? x + 11 : right - 2
  return (
    (large ? fxBody(s, FX5, ...fxTerminals(s), 37, 14) : fxBody(s, FX5, ...fxTerminals(s))) +
    (large
      ? // Left end with its cover open: card slot, button and two switches beside the analogue and the RS-485 block.
        recess(1.4, 1.4, 31.6, h - 2.8, '#17191B') +
        wires(12.9, 62.8, 5, 3.78, 11.4, false) +
        ['SG', 'SDB', 'SDA', 'RDB', 'RDA']
          .map((t, i) => label(14.8 + i * 3.78, 61.6, t, { size: 1.4, color: INK, anchor: 'middle' }))
          .join('') +
        label(12.9, 58.6, 'RS-485', { size: 1.8, color: INK }) +
        wires(12.9, 15.2, 5, 3.78, 11.4, true) +
        ['V1+', 'V2+', 'V-', 'V+', 'V-']
          .map((t, i) => label(14.8 + i * 3.78, 28.6, t, { size: 1.4, color: INK, anchor: 'middle' }))
          .join('') +
        label(18.6, 31.4, 'AD', { size: 1.7, color: INK, anchor: 'middle' }) +
        label(28, 31.4, 'DA', { size: 1.7, color: INK, anchor: 'middle' }) +
        cardSlot(6.6, 5.4, { w: 26, h: 3.6, vertical: true }) +
        label(6.6, 35, 'SD CARD', { size: 1.4, color: INK, anchor: 'middle' }) +
        label(6.6, 37, 'OFF', { size: 1.4, color: INK, anchor: 'middle' }) +
        pushButton(6.6, 41.4, 3) +
        toggle(5, 53.6, stop, ['RUN', 'STOP', 'RESET'], INK, 7) +
        toggle(5, 66.4, 0.5, ['330 Ω', 'OPEN', '110 Ω'], INK, 7) +
        // Network part
        box(33.8, 22.6, 29.6, face, { fill: '#1E2123', r: 0.8 }) +
        ledColumn(57, 27, 4, lampRows(['CARD', 'RD', 'SD', 'SD/RD'], lamps), side) +
        label(36, 33.6, 'RS-485', { size: 1.8, color: INK }) +
        label(36, 39.6, 'LAN', { size: 1.8, color: INK }) +
        rj45(39, 52.4, { w: 15.4, h: 14, flip: true, link: lamps.link })
      : recess(1.8, 22.6, 25.4, face, '#17191B')) +
    (kind === 'fx5uj'
      ? cardSlot(4, 23, { w: 23, h: 3.6, vertical: true }) +
        label(5.6, 48.4, 'SD CARD', { size: 1.25, color: INK, anchor: 'middle', max: 6.4 }) +
        label(5.6, 50, 'OFF', { size: 1.25, color: INK, anchor: 'middle' }) +
        pushButton(5.4, 53.6, 2.4) +
        toggle(4.4, 62.4, stop, ['RUN', 'STOP', 'RESET'], INK, 7) +
        label(20.6, 43.4, 'USB', { size: 1.6, color: INK, anchor: 'middle' }) +
        usb(16.7, 44.4, 'mini') +
        rj45Upright(13, 53.6, 13.4, 13, lamps.link)
      : kind === 'fx5s'
        ? rj45Upright(8.4, 23.6, 13, 15, lamps.link) +
          seam(2.6, 41.4, 26.4, 41.4) +
          toggle(18.8, 49, stop, ['RUN', 'STOP', 'RESET'], INK, 7) +
          label(16.8, 61, 'USB', { size: 1.6, color: INK, anchor: 'end' }) +
          usb(18.8, 56.4, 'mini', true)
        : '') +
    // Cover of the slot for an add-on board
    cover(bay + 0.6, 22.6, x - bay - 2.4, face, '#4A5055', 1.2) +
    vents(bay + 4, 28, x - bay - 9.2, 12, 5) +
    label(bay + 3, 62, 'MELSEC iQ-F', { size: 2, color: FAINT, weight: 600, max: x - bay - 6 }) +
    // Right: inputs above, status lamps and name in the middle, outputs below.
    ioLamps(x, 22.4, pw, inputsOf(s), 'IN', FX5) +
    ledColumn(lx, large ? 38.6 : 38.8, large ? 4 : 2.9, lampRows(leds, lamps), side) +
    (large
      ? ''
      : label(lx - 8.4, 38.8 + (leds.length - 1) * 2.9 + 0.6, 'LAN', { size: 1.8, color: INK, anchor: 'end' })) +
    label(large ? lx + 4 : right - 1, large ? 51.2 : 56.8, model.name, {
      size: large ? 3.4 : 3,
      color: INK,
      weight: 700,
      anchor: large ? 'start' : 'end',
    }) +
    ioLamps(x, outY, pw, out, 'OUT', FX5) +
    (extendable ? cover(w - 11.6, 31.4, 10, 27.2, '#3C4145', 0.6) : '')
  )
}

/* ---- Q, L, iQ-R and A: modular PLCs ---- */

/** Slide switch that lies on its side, with three names above it. The middle one is STOP. */
const slideAcross = (cx: number, cy: number, at: number, names: string[], ink: string, w = 9, size = 1.3) =>
  slider(cx - w / 2, cy - 1.5, w, 3, at) +
  names
    .map((text, i) =>
      label(cx + ((i - (names.length - 1) / 2) * (w + 0.8)) / Math.max(1, names.length - 1), cy - 2.4, text, {
        size,
        color: ink,
        anchor: 'middle',
      }),
    )
    .join('')

/** Lamps whose printed text is shorter than their name: `C RDY` is the lamp CARD READY. */
const shortLamps = (
  x: number,
  y: number,
  step: number,
  names: [name: string, print: string][],
  lamps: Lamps,
  s: { color: string; size: number; r?: number; side?: 'left' | 'right'; max?: number },
) =>
  names
    .map(([name, print], i) => {
      const { r = 0.75, side = 'left', color, size, max } = s
      const [, lit, tone] = lamp(name, lamps)
      const cy = y + i * step
      return (
        led(x, cy, lit, tone, { r, name }) +
        label(side === 'left' ? x - r - 0.8 : x + r + 0.8, cy + size * 0.35, print, {
          size,
          color,
          max,
          anchor: side === 'left' ? 'end' : 'start',
        })
      )
    })
    .join('')

/** Row of tiny switches in one housing, upright, the first on top. */
const dipUpright = (cx: number, cy: number, w: number, h: number, count: number) => {
  const step = (h - 1) / count
  return part(
    'switch',
    box(cx - w / 2, cy - h / 2, w, h, { fill: '#23282B', r: 0.4, stroke: '#000000', sw: 0.2 }) +
      each(count, (i) => {
        const y = cy - h / 2 + 0.5 + (i + 0.5) * step
        return (
          box(cx - w * 0.3, y - step * 0.32, w * 0.6, step * 0.64, { fill: '#0E1214', r: 0.2 }) +
          box(cx - w * 0.3, y - step * 0.32, w * 0.26, step * 0.64, { fill: '#E3E6E8', r: 0.2 })
        )
      }),
  )
}

/** Small socket for the plug of a battery with its two contacts. */
const batteryPlug = (cx: number, cy: number) =>
  part(
    'battery',
    box(cx - 2.4, cy - 3.2, 4.8, 6.4, { fill: '#ECEDE9', r: 0.5, stroke: '#000000', sw: 0.25 }) +
      each(2, (i) => box(cx - 0.7, cy - 1.9 + i * 2.4, 1.4, 1.4, { fill: '#07090A' })),
  )

/** Free slots of a base that is one body with its CPU. */
const freeSlots = (x: number, y: number, slot: number, h: number, count: number) =>
  recess(x, y, slot * count, h, '#5B6165', 0.6) +
  each(count, (i) =>
    box(x + i * slot + 1.2, y + 2, slot - 2.4, h - 4, { fill: '#4A5054', r: 0.5, stroke: '#000000', sw: 0.2 }),
  ) +
  part(
    'connector',
    each(
      count,
      (i) =>
        box(x + i * slot + slot / 2 - 4, y + h * 0.18, 8, h * 0.56, {
          fill: '#1B1E20',
          r: 0.6,
          stroke: '#8D959A',
          sw: 0.3,
        }) +
        each(2, (c) =>
          each(16, (k) =>
            box(x + i * slot + slot / 2 - 2 + c * 2.6, y + h * 0.18 + 2 + k * ((h * 0.56 - 4) / 16), 1.4, 0.8, {
              fill: PIN,
            }),
          ),
        ),
    ),
  ) +
  each(
    count,
    (i) =>
      box(x + i * slot + slot / 2 - 3, y + h - 7, 6, 2.4, { fill: '#1B1E20', r: 0.4 }) +
      label(x + i * slot + slot / 2, y + 8, String(i), { size: 3, color: '#C9CED1', anchor: 'middle' }),
  )

const A_BODY = '#CFCDC2'
const A_BAY = '#A3A197'

/** Key switch of the A series. The names stand around it, clockwise and 60 degrees apart, the middle one on top. */
const keySwitch = (cx: number, cy: number, r: number, at: number, names: string[], size = 1.9) =>
  part(
    'switch',
    disc(cx, cy, r, { fill: '#8D959A', stroke: '#000000', sw: 0.25 }) +
      disc(cx, cy, r * 0.72, { fill: '#D8DBDC', stroke: '#000000', sw: 0.2 }) +
      group(cx, cy, box(-r * 0.14, -r * 0.6, r * 0.28, r * 1.2, { fill: '#1B1E20', r: 0.3 }), at),
  ) +
  names
    .map((text, i) => {
      const a = ((i - (names.length - 1) / 2) * Math.PI) / 3
      const dx = Math.sin(a) * (r + 1.1)
      return label(cx + dx, cy - Math.cos(a) * (r + 1.4) + size * 0.35, text, {
        size,
        color: PRINT,
        anchor: Math.abs(dx) < 0.6 ? 'middle' : dx < 0 ? 'end' : 'start',
      })
    })
    .join('')

/** Front of an AnS or QnAS CPU with its cover open: everything has the place it has on the device. */
function ansCpu(x: number, w: number, h: number, s: Scene, form: 'a1sjh' | 'a2ush' | 'q2as') {
  const { model, lamps } = s
  const at = lamps.run ? 60 : 0
  const small = { size: 2.1, r: 1.1, color: PRINT }
  const cassette = (cx: number, y: number, high: number) =>
    pinSocket(cx - 3.6, y, 7.2, high, 34) +
    label(cx, y + high + 4, 'MEMORY', { size: 1.8, color: PRINT, anchor: 'middle' })
  const rs422 = (rx: number, ry: number, length: number) =>
    dsub(rx, ry, 25, { vertical: 'left', length }) +
    label(rx + (length * 12.5) / 106, ry - 1.4, 'RS-422', { size: 1.9, color: PRINT, anchor: 'middle', weight: 600 })
  const front =
    form === 'a1sjh'
      ? label(4, 5.6, model.name, { size: 3, color: PRINT, weight: 700 }) +
        ledColumn(8, 10, 4.9, lampRows(['POWER', 'RUN', 'ERROR'], lamps), small) +
        keySwitch(33, 13, 4.4, at - 30, ['L.CLR', 'STOP', 'RUN', 'RESET']) +
        recess(3, 25, w - 6, 101, A_BAY) +
        dipUpright(31, 29.6, 6, 6, 2) +
        cassette(16.4, 86, 32) +
        rs422(32, 64.4, 54.4)
      : form === 'a2ush'
        ? label(4, 5.6, model.name, { size: 3.2, color: PRINT, weight: 700 }) +
          ledColumn(12.4, 11, 5, lampRows(['RUN', 'ERROR'], lamps), { ...small, side: 'left' }) +
          keySwitch(29.6, 14.6, 4.6, at, ['RESET', 'L.CLR', 'STOP', 'RUN', 'RESET']) +
          recess(3, 28, w - 6, 98, A_BAY) +
          batteryPlug(13, 37) +
          label(17, 37.7, 'BATTERY', { size: 1.9, color: PRINT }) +
          dipUpright(28, 55, 6.5, 17, 9) +
          each(9, (i) => label(32, 48.3 + i * 1.78, String(9 - i), { size: 1.4, color: PRINT })) +
          cassette(12.3, 85, 33) +
          rs422(33.4, 64.4, 54) +
          screw(39.5, 122.4, 1.8)
        : label(4, 5.6, model.name, { size: 3.4, color: PRINT, weight: 700 }) +
          ledColumn(46, 9.6, 2.7, lampRows(['RUN', 'ERROR', 'USER', 'BAT. ALARM', 'BOOT'], lamps), {
            side: 'left',
            size: 1.7,
            r: 0.95,
            color: PRINT,
            max: 10.6,
          }) +
          keySwitch(19.4, 17.4, 4, at, ['RESET', 'L.CLR', 'STOP', 'RUN', 'RESET'], 1.8) +
          recess(3, 28, w - 6, 98, A_BAY) +
          part('button', button(8, 62.4, 6, 5.6, '#6A7074')) +
          label(11, 60.8, 'EJECT', { size: 1.6, color: PRINT, anchor: 'middle' }) +
          cardSlot(8.8, 73, { w: 51, h: 4.2, vertical: true }) +
          batteryPlug(23.7, 73) +
          label(23.7, 68.4, 'BATTERY', { size: 1.6, color: PRINT, anchor: 'middle' }) +
          dipUpright(22.7, 89, 5.6, 10, 5) +
          dipUpright(22.7, 101, 5.6, 5, 2) +
          slider(20.9, 109.6, 3.6, 8, 0) +
          label(22.7, 108.6, 'ON', { size: 1.5, color: PRINT, anchor: 'middle' }) +
          label(22.7, 120, 'OFF', { size: 1.5, color: PRINT, anchor: 'middle' }) +
          rs422(33.4, 70.4, 50.6)
  return group(x, 0, housing(0, 0, w, h, A_BODY, 1) + front)
}

const seriesA: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const form = param<string>('form', 'small')
  if (form === 'integrated') {
    const slots = param('slots', 5)
    const [power, cpu, first, tail] = [17.6, 80, 135, 20]
    return (
      housing(0, 0, w, h, '#B9B7AB', 1.5) +
      // Left end: mains terminals below each other, then the power supply, the CPU part and the slots.
      housing(0.6, 0, power - 0.6, h, A_BODY, 1) +
      screwColumn(2.2, 39.5, 10, ['INPUT', 'INPUT', 'LG', 'FG'], PRINT, 'right') +
      housing(power, 0, cpu - power, h, A_BODY, 1) +
      label(power + 5, 10, 'MELSEC', { size: 4, color: PRINT, weight: 600 }) +
      vents(power + 6, 22, cpu - power - 12, 78, 14, { color: '#4A5054' }) +
      label(power + 6, 112, '100-120/200-240V AC', { size: 2.6, color: PRINT, max: 50 }) +
      ansCpu(cpu, first - cpu, h, s, 'a1sjh') +
      freeSlots(first, 5, (w - tail - first) / slots, h - 10, slots) +
      cover(w - tail + 1, h * 0.24, tail - 3, h * 0.66, A_BODY, 0.8) +
      label(w - tail / 2, h * 0.58, 'OUT', { size: 3, color: PRINT, anchor: 'middle' }) +
      each(2, (i) => screw(w - tail / 2, i ? h - 6 : 9, 2.4))
    )
  }
  if (form === 'large') {
    return (
      housing(0, 0, w, h, A_BODY, 1.2) +
      label(5, 8, model.name, { size: 5, color: PRINT, weight: 700 }) +
      screw(w - 8, 6, 2.4) +
      // Message window: it stays dark because its text is not read.
      recess(3, 11.5, w - 6, 11, '#2A1614') +
      each(16, (i) => box(5.4 + i * ((w - 10.8) / 16), 13.8, (w - 10.8) / 16 - 0.9, 6.2, { fill: '#432421', r: 0.2 })) +
      ledColumn(51, 31, 5, lampRows(['RUN'], lamps), { size: 3, r: 1.6, color: PRINT }) +
      keySwitch(17, 49, 5, 0, ['', 'RUN', 'RESET'], 2.1) +
      label(11.4, 45, 'LATCH', { size: 2.1, color: PRINT, anchor: 'end' }) +
      label(11.4, 47.4, 'CLEAR', { size: 2.1, color: PRINT, anchor: 'end' }) +
      pushButton(39, 49, 3.8, '#4B4A44') +
      label(39, 40.6, 'INDICATOR', { size: 1.9, color: PRINT, anchor: 'middle' }) +
      label(39, 43, 'RESET', { size: 1.9, color: PRINT, anchor: 'middle' }) +
      keySwitch(62, 49, 5, lamps.run ? 0 : -60, ['STEP RUN', 'STOP', 'RUN', 'PAUSE', 'STEP RUN'], 1.7) +
      screw(73, 65, 2.2) +
      // Door of the memory cassette with its battery.
      cover(3, 71.5, w - 6, 108, '#DBD9CF', 1.2) +
      box(10, 77, w - 20, 12, { fill: '#C4C2B6', r: 0.8 }) +
      label(w / 2, 84.6, 'MEMORY CASSETTE', { size: 3.2, color: PRINT, anchor: 'middle', max: w - 26 }) +
      vents(14, 96, w - 28, 60, 12, { color: '#6A685E' }) +
      box(w / 2 - 10, 170, 20, 4, { fill: '#8E8D85', r: 2 }) +
      // The 25-pin programming port stands upright at the lower right.
      label(25, 236, 'MELSEC-A', { size: 4, color: PRINT, anchor: 'middle', weight: 600 }) +
      dsub(54, 184.6, 25, { vertical: 'left', length: 61 }) +
      label(51, 216, 'RS-422', { size: 2.6, color: PRINT, anchor: 'end', weight: 600 })
    )
  }
  return ansCpu(0, w, h, s, param('card', false) ? 'q2as' : 'a2ush')
}

const Q_BODY = '#D8D9D4'
const Q_BAY = '#A6A9A5'

/** Housing of a Q module with its hook on top and its name. */
const qModule = (w: number, h: number, name: string) =>
  housing(0, 0, w, h, Q_BODY, 0.8) +
  box(w / 2 - 6, 0.5, 12, 1.6, { fill: '#8D959A', r: 0.5 }) +
  box(0.8, 2.6, w - 1.6, 4, { fill: '#4B5054', r: 0.5 }) +
  label(w / 2, 5.6, name, { size: fitted(name, w - 3, 2.9), color: INK, anchor: 'middle', weight: 700 }) +
  box(w / 2 - 6, h - 2.2, 12, 1.6, { fill: '#8D959A', r: 0.5, stroke: '#000000', sw: 0.2 })

/** Q02(H) to Q25H: five DIP switches and two levers beside the card, USB type B above the RS-232 port. */
function qHighPerformance(x: number, w: number, h: number, s: Scene) {
  const { model, lamps } = s
  return group(
    x,
    0,
    qModule(w, h, model.name) +
      box(12.6, 6.8, w - 14.2, 18.8, { fill: '#ECEDE9', r: 0.5 }) +
      ledColumn(w - 6.2, 8.8, 2.96, lampRows(['MODE', 'RUN', 'ERR.', 'USER', 'BAT.', 'BOOT'], lamps), {
        side: 'left',
        size: 1.8,
        r: 0.95,
        color: PRINT,
        max: 7.4,
      }) +
      recess(1.6, 14.6, 10, 47, Q_BAY) +
      label(7.1, 7.9, 'EJECT', { size: 1.3, color: PRINT, anchor: 'middle' }) +
      part('button', button(4.4, 8.4, 5.4, 5.4, '#6A7074')) +
      cardSlot(5.7, 16, { w: 44, h: 4.6, vertical: true }) +
      label(18, 27.9, '→ ON', { size: 1.4, color: PRINT, anchor: 'middle' }) +
      dipUpright(18, 35.2, 8.4, 13.6, 5) +
      each(5, (i) => label(23, 30.6 + i * 2.52, String(i + 1), { size: 1.4, color: PRINT })) +
      slideAcross(19.2, 48, lamps.run ? 1 : 0, ['STOP', 'RUN'], PRINT) +
      slideAcross(19.2, 56, 0.5, ['RESET', 'L.CLR'], PRINT) +
      seam(2, 62.2, w - 2, 62.2) +
      (portCount(model, 'usb_b') > 0
        ? recess(w - 16.8, 63.8, 13.8, 13, Q_BAY) +
          usb(w - 15.9, 65, 'b') +
          label(w - 17.8, 71.2, 'USB', { size: 1.9, color: PRINT, weight: 600, anchor: 'end' })
        : '') +
      seam(2, 78.6, w - 2, 78.6) +
      miniDin(15.4, 87.4, 6, 6) +
      label(2.2, 81.8, 'RS-232', { size: 1.7, color: PRINT }),
  )
}

/** Q00, Q01 and the universal types: every part has the place it has on the device, the covers are open. */
function qCpu(x: number, w: number, h: number, s: Scene) {
  const { model, lamps, param } = s
  const form = param<string>('form', 'universal')
  if (form === 'high-performance') return qHighPerformance(x, w, h, s)
  const basic = form === 'basic'
  const base = form === 'integrated'
  const sd = param<string>('card', '') === 'sd'
  const memory = param<string>('card', '') === 'memory'
  const eth = portCount(model, 'ethernet') > 0
  const names = basic
    ? ['RUN', 'ERR.']
    : [
        ...(base ? ['POWER'] : []),
        ...['MODE', 'RUN', 'ERR.', 'USER', 'BAT.'],
        ...(memory || sd ? ['BOOT'] : []),
        ...(sd ? ['SD CARD'] : []),
      ]
  // The first lamp sits higher on the types with a card.
  const top = basic ? 10.4 : base || sd ? 9.3 : eth ? 9 : memory ? 8.6 : 12
  const usbY = eth ? (sd ? 63.8 : 67) : 67
  return group(
    x,
    0,
    qModule(w, h, model.name) +
      box(memory ? 12.6 : sd ? 10 : 1.6, top - 2, w - (memory ? 14.2 : sd ? 11.6 : 3.2), (names.length - 1) * 3 + 4, {
        fill: '#ECEDE9',
        r: 0.5,
      }) +
      ledColumn(w - 6.2, top, 3, lampRows(names, lamps), {
        side: 'left',
        size: 1.8,
        r: 0.95,
        color: PRINT,
        max: 7.4,
      }) +
      // Card with its button on the left, below it switch and sockets.
      (memory
        ? recess(1.6, 14.6, 10, 47, Q_BAY) +
          part('button', button(4.4, 8, 5.4, 5.4, '#6A7074')) +
          cardSlot(5.7, 16, { w: 44, h: 4.6, vertical: true })
        : '') +
      (sd
        ? cardSlot(4.6, 23.4, { w: 26, h: 3.6, vertical: true }) +
          label(17.4, 35, 'SD CARD', { size: 1.5, color: PRINT, anchor: 'middle' }) +
          label(17.4, 37, 'OFF', { size: 1.5, color: PRINT, anchor: 'middle' }) +
          pushButton(17.4, 40.8, 2.5, '#6A7074')
        : '') +
      (basic
        ? // The battery is a round cell in a holder with a plug of its own.
          recess(1.6, 18, w - 3.2, 34, Q_BAY) +
          part(
            'battery',
            disc(11, 31, 8.4, { fill: '#8D959A', stroke: '#000000', sw: 0.25 }) +
              disc(11, 31, 7.2, { fill: '#C9CED1', stroke: '#7E878D', sw: 0.3 }) +
              label(11, 32, '3V', { size: 2.6, color: PRINT, anchor: 'middle' }) +
              path('M15 38Q18 40 17.6 42.6', { stroke: '#B23A2E', sw: 0.6 }) +
              box(15.4, 42.6, 4.6, 5.4, { fill: '#ECEDE9', r: 0.4, stroke: '#000000', sw: 0.2 }),
          ) +
          label(14.6, 46.4, 'BAT.', { size: 1.6, color: PRINT, anchor: 'end' })
        : '') +
      slideAcross(basic ? 16 : 19.2, basic ? 58 : 53.4, lamps.run ? 1 : 0.5, ['RESET', 'STOP', 'RUN'], PRINT) +
      seam(2, 62.2, w - 2, 62.2) +
      (basic
        ? ''
        : recess(w - 13.6, usbY - 2, 10.6, 11.6, Q_BAY) +
          usb(w - 10.6, usbY - 0.4, 'mini', true) +
          label(w - 14.6, usbY + 4.6, 'USB', { size: 1.9, color: PRINT, weight: 600, anchor: 'end' })) +
      (eth
        ? label(2, sd ? 77.6 : 94.9, '10BASE-T/100BASE-TX', { size: 1.5, color: PRINT, max: w - 4 }) +
          namedRj45(6.6, sd ? 78.6 : 76.9, 14.4, 16.4, lamps, (y, text) =>
            label(21.8, y, text, { size: 1.5, color: PRINT, max: 4.6 }),
          )
        : seam(2, 78.6, w - 2, 78.6) +
          miniDin(15.4, 87.4, 6, 6) +
          label(2.2, 81.8, 'RS-232', { size: 1.7, color: PRINT })),
  )
}

const seriesQ: Template = (s) => {
  const { w, h, param } = s
  if (param<string>('form', 'universal') !== 'integrated') return qCpu(0, w, h, s)
  const slots = param('slots', 5)
  const [power, cpu, first] = [20, 76, 104]
  const slot = (w - 2 - first) / slots
  return (
    housing(0, 0, w, h, '#A6A9A5', 1) +
    // Left end: connector for an extension base, then the power supply, the CPU part and the slots.
    pinSocket(4, 17, 7.6, 48, 50) +
    label(8, 11.6, 'OUT', { size: 2.8, color: PRINT, anchor: 'middle' }) +
    each(2, (i) => screw(8, i ? h - 7 : 5, 2)) +
    housing(power, 0, cpu - power, h, Q_BODY, 1) +
    label(power + 4, 8, 'MELSEC-Q', { size: 3.2, color: PRINT, weight: 600 }) +
    vents(power + 6, 15, cpu - power - 12, 40, 9, { color: '#4A5054' }) +
    label(power + 4, 70, 'INPUT', { size: 2.2, color: PRINT }) +
    label(power + 4, 73.4, '100-240V AC', { size: 2.2, color: PRINT }) +
    screwColumn(64.4, 61.1, 9, ['FG', 'LG', 'N', 'L'], PRINT, 'left', 8) +
    qCpu(cpu, first - cpu, h, s) +
    freeSlots(first, 3, slot, h - 6, slots)
  )
}

/** 40-pin connector of the L CPU, soldered plug with a screw at each end, and its 24 lamps. */
const lSocket = (x: number, y: number, h: number) =>
  screw(x + 3.4, y - 3.4, 1.5) + screw(x + 3.4, y + h + 3.4, 1.5) + pinSocket(x, y, 6.8, h, 40, true)

const seriesL: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const eth = portCount(model, 'ethernet') > 0
  const sd = portCount(model, 'sd') > 0
  const cclink = param('cclink', false)
  // The CPU takes 70 mm; the CC-Link part of the BT type stands to its right.
  const cpu = cclink ? Math.min(70, w * 0.72) : w
  const x2 = 45.4
  const lever = (x: number, y: number) => box(x, y, 6, 2, { fill: '#3E4347', r: 0.5, stroke: '#000000', sw: 0.2 })
  const small = { size: 1.6, r: 0.8, color: PRINT }
  // Lamps of the 16 inputs and 8 outputs. They are not read, so they stay dark.
  const dark = (y: number, count: number) =>
    each(
      count,
      (i) =>
        disc(48.4, y + i * 3, 0.75, { fill: '#5B646B', stroke: '#000000', sw: 0.15 }) +
        label(50, y + 0.5 + i * 3, i.toString(16).toUpperCase(), { size: 1.5, color: PRINT }),
    )
  return (
    railClip(cpu / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, '#E1E2DE') +
    [2, w - 8].map((x) => lever(x, 0.5) + lever(x, h - 2.6)).join('') +
    // Upper left: place of the display unit.
    label(3, 6.4, 'MELSEC-L', { size: 2.6, color: '#5F6668', weight: 600 }) +
    box(1, 7.4, x2 - 2, 0.7, { fill: '#B23A2E' }) +
    (param('display', false)
      ? cover(1.6, 9, x2 - 3.2, 40, '#CDCFCA', 1) +
        lcd(5, 12.4, x2 - 10, 22, ['CPU MON/TEST', 'CPU SETTING', 'UNIT MON/TEST', 'OPTION'], lamps.power, {
          back: '#A9BF9A',
        }) +
        ['◂', '▴', '▾', '▸', 'OK', 'ESC']
          .map((t, i) => button(4 + i * ((x2 - 8) / 6), 39, (x2 - 8) / 6 - 1, 6, '#6A7074', t))
          .join('')
      : cover(1.6, 9, x2 - 3.2, 40, '#D5D6D1', 1) + box(12, 43, x2 - 24, 2, { fill: '#A6A9A5', r: 1 })) +
    // Lower left with its cover open: card, USB, mode switch and the socket for the network or the serial line.
    recess(1.6, 51, x2 - 3.2, h - 54, '#B4B7B2') +
    slideAcross(36.8, 58.2, lamps.run ? 1 : 0.5, ['RESET', 'STOP', 'RUN'], PRINT) +
    label(20.5, 56, 'USB', { size: 1.7, color: PRINT, anchor: 'middle' }) +
    usb(18.5, 57.4, 'mini', true) +
    (sd
      ? cardSlot(6.4, 58, { w: 26, h: 3.6, vertical: true }) +
        shortLamps(14.6, 55, 3, [['SD', 'SD']], lamps, small) +
        slider(12.6, 68.6, 4, 15.4, 1) +
        label(14.6, 67.6, 'OFF', { size: 1.4, color: PRINT, anchor: 'middle' }) +
        label(14.6, 86, 'SD', { size: 1.4, color: PRINT, anchor: 'middle' })
      : '') +
    (eth
      ? namedRj45(27.6, 67.6, 14, 15.6, lamps, (y, text) =>
          label(26.8, y, text, { size: 1.6, color: PRINT, anchor: 'end' }),
        ) + label(42.8, 85.8, '10BASE-T/100BASE-TX', { size: 1.5, color: PRINT, anchor: 'end' })
      : miniDin(25, 76, 6, 6) + label(25, 85, 'RS-232', { size: 1.7, color: PRINT, anchor: 'middle' })) +
    // Right column: name, lamps and the socket of the built-in inputs and outputs.
    seam(x2, 0.6, x2, h - 0.6) +
    box(x2 + 0.6, 3.2, cpu - x2 - 1.4, 10.8, { fill: '#F0F1EE', r: 0.5 }) +
    label(x2 + 1, 2.8, model.name, { size: 2.4, color: PRINT, weight: 700, max: cpu - x2 - 9.4 }) +
    ledColumn(55, 5.8, 3, lampRows(['MODE', 'RUN', 'BAT.'], lamps), { ...small, side: 'left' }) +
    ledColumn(58.4, 5.8, 3, lampRows(['ERR.', 'I/O ERR.', 'USER'], lamps), { ...small, max: cpu - 61 }) +
    dark(17, 16) +
    box(47, 63.4, 5, 24, { fill: '#B23A2E', opacity: 0.18, r: 0.4 }) +
    dark(65, 8) +
    lSocket(55.4, 23.8, 54.8) +
    (cclink
      ? seam(cpu, 0.6, cpu, h - 0.6) +
        label(cpu + 1.4, 2.8, 'CC-Link', { size: 2.2, color: PRINT, weight: 600 }) +
        box(cpu + 1, 3.2, w - cpu - 2, 25, { fill: '#F0F1EE', r: 0.5 }) +
        // The state of the link is not read, so its lamps stay dark.
        ['RUN', 'MST', 'SD', 'ERR.', 'L RUN', 'S MST', 'RD', 'L ERR.']
          .map((name, i) => {
            const [lx, ly] = [cpu + [2.2, 8.6, 15.2, 20.6][i % 4]!, i < 4 ? 5.8 : 9]
            return (
              led(lx, ly, false, name.endsWith('ERR.') ? 'red' : 'green', { r: 0.75, name }) +
              label(lx + 1.2, ly + 0.5, name, { size: 1.4, color: PRINT, max: 4.5 })
            )
          })
          .join('') +
        seam(cpu + 2, 11.4, w - 2, 11.4) +
        label(cpu + 2, 14, 'B RATE', { size: 1.4, color: PRINT }) +
        ['156K', '625K', '2.5M', '5M', '10M']
          .map(
            (rate, i) =>
              disc(cpu + 2.8, 16 + i * 2.5, 0.7, { fill: '#5B646B', stroke: '#000000', sw: 0.15 }) +
              label(cpu + 4.4, 16.5 + i * 2.5, rate, { size: 1.4, color: PRINT }),
          )
          .join('') +
        // The manual's figure shows only the print of the station number, not how many lamps light it.
        label(w - 2, 14, 'STATION NO.', { size: 1.4, color: PRINT, anchor: 'end' }) +
        ['1', '2', '4', '8'].map((n, i) => label(w - 9, 16.5 + i * 2.5, n, { size: 1.4, color: PRINT })).join('') +
        label(w - 2, 26.5, '×10  ×1', { size: 1.4, color: PRINT, anchor: 'end' }) +
        // Seven screws in two columns; the second column begins half a step lower.
        part(
          'terminals',
          box(cpu + 9, 50, 19, 37.4, { fill: '#24272A', r: 0.6, stroke: '#000000', sw: 0.25 }) +
            each(7, (i) =>
              contact(i, screw(cpu + (i < 4 ? 23.4 : 14), i < 4 ? 55.8 + i * 8.6 : 60.1 + (i - 4) * 8.6, 3, 90)),
            ),
        ) +
        ['NC', 'DA', 'DB', 'DG']
          .map((t, i) => label(cpu + 26.8, 52.4 + i * 8.6, t, { size: 1.6, color: INK, anchor: 'end' }))
          .join('') +
        ['NC', 'SLD', 'FG']
          .map((t, i) => label(cpu + 8.2, 60.8 + i * 8.6, t, { size: 1.8, color: PRINT, anchor: 'end' }))
          .join('')
      : '')
  )
}

const R_BODY = '#4B5054'
const R_COVER = '#1F2325'
const R_BAY = '#686F74'

/** Housing of one iQ-R module: dark cover with name and lamps above, lighter part with the sockets below. */
const rModule = (w: number, h: number, name: string, coverHeight: number) =>
  housing(0, 0, w, h, R_BODY, 1) +
  box(0.5, 0.5, w - 1, coverHeight, { fill: R_COVER, r: 0.8 }) +
  label(1.4, 3, name, { size: fitted(name, 15, 2.3), color: INK, weight: 700 }) +
  box(w / 2 - 6, h - 3.2, 12, 2.6, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 })

/** Dark window of a character display; the text on it is not read. */
const dots = (x: number, y: number, w: number, h: number, digits: number) =>
  recess(x, y, w, h, '#050708', 0.5) +
  each(digits, (d) =>
    each(35, (k) =>
      box(
        x + 1 + (d * (w - 1)) / digits + ((k % 5) * ((w - 1) / digits - 1)) / 5,
        y + 1 + Math.floor(k / 5) * ((h - 2) / 7),
        0.5,
        0.5,
        { fill: '#3A4247' },
      ),
    ),
  )

/** Light tag with dark letters, as the iQ-R and MX types carry them next to their sockets. */
const tag = (x: number, y: number, w: number, text: string) =>
  box(x, y - 1.5, w, 3, { fill: '#E3E6E8', r: 0.6 }) +
  label(x + w / 2, y + 0.55, text, { size: 1.5, color: '#1B1E20', anchor: 'middle', weight: 600, max: w - 0.8 })

const sdOff = (cx: number, cy: number, x = cx, y = cy - 4.8, r = 2.6) =>
  pushButton(cx, cy, r) +
  label(x, y, 'SD CARD', { size: 1.35, color: INK, anchor: 'middle' }) +
  label(x, y + 1.7, 'OFF', { size: 1.35, color: INK, anchor: 'middle' })

/** Optical socket for two fibres above each other, with its dark tag. */
const optical = (x: number, y: number, name: string) =>
  part(
    'connector',
    box(x, y, 8.6, 18.4, { fill: '#AEB6BB', r: 0.6, stroke: '#000000', sw: 0.25 }) +
      box(x + 1.4, y + 1.8, 5.8, 14.8, { fill: '#23282B', r: 1.2, stroke: '#7E878D', sw: 0.3 }) +
      each(2, (i) => disc(x + 4.3, y + 5.2 + i * 8, 1.7, { fill: '#050708', stroke: '#8D959A', sw: 0.5 })),
  ) +
  box(x + 9.2, y + 1.6, 3.6, 15, { fill: '#0E1113', r: 0.6 }) +
  [...name]
    .map((t, i) => label(x + 11, y + 6 + i * 4.2, t, { size: 3, color: INK, anchor: 'middle', weight: 700 }))
    .join('')

/** Lamps and open upper half of the types from R04 on. The lamps are printed short, as under the cover. */
const rLamps = (lamps: Lamps) =>
  shortLamps(
    21.6,
    6.8,
    3,
    [
      ['READY', 'READY'],
      ['ERROR', 'ERROR'],
      ['P RUN', 'P RUN'],
      ['USER', 'USER'],
      ['BATTERY', 'BAT'],
      ['CARD READY', 'C RDY'],
      ['CARD ACCESS', 'C ACS'],
      ['FUNCTION', 'FUNC'],
    ],
    lamps,
    { color: INK, size: 1.8 },
  )

/** R00, R01 and R02: the Ethernet socket is on the underside, only its lamps are on the front. */
function rSmall(s: Scene) {
  const { w, h, model, lamps, param } = s
  const sd = param('sd', true)
  const print = { color: INK, size: 1.6 }
  return (
    rModule(w, h, model.name, 42.5) +
    shortLamps(
      9.8,
      5.4,
      3,
      [
        ['READY', 'READY'],
        ['P RUN', 'P RUN'],
        ['USER', 'USER'],
        ['FUNCTION', 'FUNC'],
      ],
      lamps,
      print,
    ) +
    shortLamps(
      19.2,
      5.4,
      3,
      [
        ['ERROR', 'ERROR'],
        ...(sd
          ? ([
              ['CARD READY', 'C RDY'],
              ['CARD ACCESS', 'C ACS'],
            ] as [string, string][])
          : []),
      ],
      lamps,
      print,
    ) +
    // Cover open: battery compartment with the socket for its plug, USB and mode switch.
    recess(1.6, 17.4, w - 3.2, h - 32, R_BAY) +
    part(
      'battery',
      box(4, 19.4, 6, 23, { fill: '#33383C', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        box(5, 26.4, 2.6, 13.4, { fill: '#0E1113', r: 0.4 }),
    ) +
    box(17.6, 17.8, 4.6, 5.6, { fill: '#C9CED1', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    each(2, (i) => box(19.2, 18.8 + i * 2, 1.4, 1.4, { fill: '#07090A' })) +
    label(17, 27.6, '◂ BAT', { size: 1.6, color: INK, anchor: 'middle' }) +
    label(14.6, 34.6, 'USB', { size: 1.7, color: INK, anchor: 'end' }) +
    usb(17.8, 29.8, 'mini', true) +
    slider(12.6, 45.2, 10, 3, lamps.run ? 1 : 0.5) +
    label(17.6, 43.8, 'STOP', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(13.2, 50.4, 'RESET', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(22, 50.4, 'RUN', { size: 1.5, color: INK, anchor: 'middle' }) +
    (sd
      ? sdOff(17.6, 55, 8.8, 54.4, 2.8) + cardSlot(16.6, 59.4, { w: 26, h: 3.6, vertical: true })
      : box(14.6, 58, 8.4, 24, { fill: '#5B6165', r: 1.2, stroke: '#000000', sw: 0.2 })) +
    shortLamps(
      7.6,
      95.2,
      3.2,
      [
        ['SPEED', 'SPEED'],
        ['SD/RD', 'SD/RD'],
      ],
      lamps,
      { ...print, side: 'right' },
    ) +
    // The socket itself is on the underside; the front shows only its sign.
    box(19.6, 93.6, 4, 3.8, { r: 0.4, stroke: INK, sw: 0.35 }) +
    path('M20.4 98.8H22.8L21.6 100.6Z', { fill: INK })
  )
}

/** Motion CPU: optical sockets for the servo network at the right, the Ethernet socket below them. */
function rMotion(s: Scene) {
  const { w, h, model, lamps } = s
  const fibre = portCount(model, 'fiber')
  return (
    rModule(w, h, model.name, 36) +
    recess(1.4, 3.8, w - 2.8, 32, R_BAY) +
    recess(1.4, 35.6, 9.4, 44.6, R_BAY) +
    dial(8.6, 11, 4.2) +
    label(8.6, 6.1, 'SW1', { size: 1.4, color: INK, anchor: 'middle' }) +
    shortLamps(
      23.4,
      7,
      3,
      [
        ['READY', 'READY'],
        ['ERROR', 'ERR'],
        ['CARD READY', 'C RDY'],
        ['CARD ACCESS', 'C ACS'],
      ],
      lamps,
      { color: INK, size: 1.7 },
    ) +
    dots(3, 19, w - 6, 11, 3) +
    slider(2.4, 32.6, 8, 2.8, lamps.run ? 1 : 0) +
    label(11.2, 34.8, 'STOP ▸ RUN', { size: 1.5, color: INK }) +
    sdOff(6.2, 45, 6.2, 39.6) +
    cardSlot(6.8, 51, { w: 26, h: 3.6, vertical: true }) +
    each(2, (i) =>
      i < Math.max(1, fibre)
        ? optical(13, 37.6 + i * 21, `CN${i + 1}`)
        : box(13, 37.6 + i * 21, 8.6, 18.4, { fill: '#5B6165', r: 0.6, stroke: '#000000', sw: 0.2 }),
    ) +
    tag(1.2, 87.6, 7, 'SPEED') +
    tag(1.2, 97, 7, 'SD/RD') +
    rj45Upright(9.6, 84.4, 14, 16, lamps.link) +
    group(26.6, 101, label(0, 0, 'PERIPHERAL I/F', { size: 1.7, color: INK }), -90)
  )
}

const iqR: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('kind', 'general')
  if (kind === 'motion') return rMotion(s)
  if (/^R0[0-2]CPU/.test(model.name)) return rSmall(s)
  const network = param('network', false)
  const safety = kind === 'safety'
  const cpu = network || safety ? w / 2 : w
  const name = safety ? model.name.replace(/-SET$/, '') : model.name

  // Cover open: card, button and mode switch below each other at the left, USB under them at the right.
  const left =
    recess(1.4, 4.4, cpu - 2.8, 76, R_BAY) +
    rLamps(lamps) +
    cardSlot(5.2, 6.8, { w: 26, h: 3.6, vertical: true }) +
    sdOff(8.8, 38.4, 19.2, 36.4) +
    slider(4.2, 46.2, 9.6, 3, lamps.run ? 1 : 0.5) +
    label(13.6, 44.9, 'RESET STOP RUN', { size: 1.4, color: INK, anchor: 'middle', max: cpu - 6 }) +
    label(13.6, 66, 'USB', { size: 1.8, color: INK, anchor: 'end' }) +
    usb(17.6, 61.6, 'mini', true) +
    tag(1.2, 87, 7, 'SPEED') +
    (network ? label(2, 92.6, 'CPU P1', { size: 1.7, color: INK, max: 6.6 }) : '') +
    tag(1.2, 98, 7, 'SD/RD') +
    rj45Upright(9.6, 84.6, 14, 16, lamps.link)

  // Lamps of the network part: its state is not read, so they stay dark.
  const own = (names: string[], x: number, y: number): string =>
    ledColumn(
      x,
      y,
      3.6,
      names.map((t): Row => [t, false, /ERR/.test(t) ? 'red' : 'green']),
      { side: 'left', size: 1.6, r: 0.75, color: INK, max: 9 },
    )
  const right = network
    ? box(cpu + 1, 4.4, cpu - 2.6, 45.6, { fill: '#17191B', r: 0.6 }) +
      own(['RUN'], cpu + 9.6, 5.8) +
      own(['ERR'], cpu + 24, 5.8) +
      own(['MST/PRM', 'D LINK', 'SD/RD', 'P ERR'], cpu + 24, 10) +
      own(['D LINK', 'SD/RD', 'P ERR'], cpu + 24, 24.8) +
      label(cpu + 2.4, 14.4, 'P1', { size: 1.9, color: INK, weight: 700 }) +
      label(cpu + 2.4, 25.6, 'P2', { size: 1.9, color: INK, weight: 700 }) +
      dots(cpu + 3.4, 36, 21, 10.6, 3) +
      each(Math.max(0, portCount(model, 'ethernet') - 1), (i) => {
        const y = 54.6 + i * 21
        return (
          tag(cpu + 0.8, y + 1.6, 5, 'L ER') +
          tag(cpu + 0.8, y + 15.4, 5, 'LINK') +
          rj45Upright(cpu + 7.6, y, 14.2, 16.8, false) +
          label(cpu + 24.8, y + 9.4, `P${i + 1}`, { size: 2.8, color: INK, anchor: 'middle', weight: 700 })
        )
      })
    : safety
      ? shortLamps(
          21.6 + cpu,
          6.8,
          3,
          [
            ['READY', 'READY'],
            ['ERROR', 'ERROR'],
          ],
          { ...lamps, power: false, error: false },
          {
            color: INK,
            size: 1.8,
          },
        ) +
        label(cpu * 1.5, 42, 'SAFETY', { size: 2.6, color: '#F2C200', anchor: 'middle', weight: 600 }) +
        label(cpu * 1.5, 46, 'FUNCTION MODULE', { size: 1.7, color: INK, anchor: 'middle', max: cpu - 6 })
      : ''

  return (
    (safety ? rModule(cpu, h, name, 50) + group(cpu, 0, rModule(cpu, h, 'R6SFM', 50)) : rModule(w, h, name, 50)) +
    left +
    right +
    (safety ? box(cpu + 1.4, 31.4, cpu - 2.8, 1.2, { fill: '#F2C200' }) : '') +
    (network ? seam(cpu, 4, cpu, h - 5) : '')
  )
}

const MX_BODY = '#22262A'
const MX_BAY = '#3B4045'

const mxR: Template = ({ w, h, model, lamps }) => {
  const third = w / 3
  // The three sockets stand below each other at the left edge: P1 and P2 for the motion network, Ethernet lowest.
  const sockets = [
    { y: 33.4, name: 'P1', top: 'L ER', link: false },
    { y: 55, name: 'P2', top: 'L ER', link: false },
    { y: 76.8, name: 'P3', top: '', link: lamps.link },
  ]
  const rj = (i: number) => {
    const p = sockets[i] as (typeof sockets)[number]
    return linkRj45(10.4, p.y, 14.4, 17.6, p.link, true)
  }
  /** STS of a socket stands for two lamps with a bracket, D LINK for one. */
  const dark = (x: number, y: number, name: string) =>
    label(x - 7.6, y + 0.7, name, { size: 1.9, color: INK, weight: 700 }) +
    label(x - 1.2, y + 2.4, 'STS', { size: 1.6, color: INK, anchor: 'end' }) +
    each(2, (i) => led(x + 1, y + i * 3.4, false, 'green', { r: 0.8, name: 'STS' })) +
    ledColumn(x + 13, y, 3, [['D LINK', false, 'green']], { side: 'left', size: 1.6, r: 0.8, color: INK })
  return (
    housing(0, 0, w, h, MX_BODY, 1.4) +
    box(1, 0.8, w - 2, 27, { fill: '#0E1113', r: 1 }) +
    label(2.4, 3.6, model.name, { size: 2.6, color: INK, weight: 700, max: 26 }) +
    shortLamps(
      20,
      6.6,
      3.4,
      [
        ['READY', 'READY'],
        ['ERROR', 'ERROR'],
        ['P RUN', 'PROGRAM RUN'],
        ['USER', 'USER'],
        ['CARD', 'CARD'],
        ['FUNCTION', 'FUNCTION'],
      ],
      lamps,
      { color: INK, size: 1.8 },
    ) +
    dark(35, 6.6, 'P1') +
    dark(35, 13.4, 'P2') +
    label(w * 0.82, 11.6, 'MELSEC', { size: 3.4, color: INK, anchor: 'middle', weight: 600 }) +
    label(w * 0.82, 15.6, 'MX Controller', { size: 2.6, color: FAINT, anchor: 'middle' }) +
    seam(third, 28, third, h - 4) +
    seam(third * 2, 28, third * 2, h - 4) +
    label(2.4, 31.2, 'CC-Link IE TSN', { size: 2, color: INK, max: third - 5 }) +
    // The Ethernet socket is the first of the list, so it is drawn first.
    rj(2) +
    rj(0) +
    rj(1) +
    sockets
      .map(
        (p) =>
          (p.top ? tag(1.6, p.y + 2, 6.4, p.top) : '') +
          tag(1.6, p.y + 15.6, 6.4, 'LINK') +
          label(4.8, p.y + 9.6, p.name, { size: 2.4, color: INK, anchor: 'middle', weight: 700 }),
      )
      .join('') +
    // Middle third with both covers open: room for the battery at the left, its plug and USB below.
    recess(third + 0.6, 29.6, third - 1.2, h - 34.6, MX_BAY) +
    box(third + 0.8, 39, 6.2, 25.4, { fill: '#050708', r: 0.4 }) +
    label(40.6, 42.4, 'RESET', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(49.2, 42.4, 'RUN', { size: 1.5, color: INK, anchor: 'middle' }) +
    slider(42.4, 43.6, 6, 2.8, lamps.run ? 1 : 0.5) +
    label(45.4, 48.8, 'STOP', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(45.4, 52, 'SD CARD OFF', { size: 1.5, color: INK, anchor: 'middle' }) +
    pushButton(45.4, 56.2, 2.4) +
    label(38.4, 61.8, 'SD', { size: 1.6, color: INK, anchor: 'middle' }) +
    line(40.2, 61.2, 47.5, 61.2, INK, 0.2) +
    line(47.5, 61.2, 47.5, 62.6, INK, 0.2) +
    cardSlot(45.7, 63.2, { w: 25, h: 3.6, vertical: true }) +
    batteryPlug(35.7, 74.3) +
    label(36, 87.2, '▲BAT', { size: 1.6, color: INK, anchor: 'middle' }) +
    usb(34.2, 94.8, 'c', true) +
    label(44, 100.2, 'USB', { size: 1.6, color: INK, anchor: 'middle' }) +
    // Right third: plain cover.
    cover(third * 2 + 1.2, 29.6, third - 2.4, h - 36, '#2F3438', 1) +
    each(3, (i) =>
      box(i * third + third / 2 - 5, h - 3.6, 10, 2.4, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 }),
    )
  )
}

const mxF: Template = ({ w, h, model, lamps, param }) => {
  const ethercat = param<string>('network', 'tsn') === 'ethercat'
  const safety = param('safety', false)
  const print = { color: INK, size: 1.4, r: 0.65 }
  // Lamps of a network socket; STS stands for two lamps. The state of the network is not read, so they stay dark.
  const dark = (y: number, title: string, names: string[]) =>
    label(2.2, y - 1.4, title, { size: 1.4, color: INK, weight: 700 }) +
    names
      .map((name, i) => {
        const cy = y + i * 2.05
        const ty = cy + (name === names[i + 1] ? 1.5 : 0.5)
        return (
          led(8.8, cy, false, /ER/.test(name) ? 'red' : 'green', { r: 0.65, name }) +
          (name === names[i - 1] ? '' : label(7.4, ty, name, { size: 1.4, color: INK, anchor: 'end', max: 5.4 }))
        )
      })
      .join('')
  /** Block with spring clamps for 16 signals; the right column comes first. */
  const block = (y: number, last: string) => {
    const x = w - 19
    const step = 3.55
    const row = (i: number) => y + 5.4 + (i % 9) * step
    return (
      part(
        'terminals',
        box(x, y, 13.4, 39.2, { fill: '#33383C', r: 0.6, stroke: '#000000', sw: 0.25 }) +
          // An orange lever at each end pushes the block out, an orange key opens each clamp.
          each(2, (i) => box(x + 0.8, y + 0.7 + i * 35.6, 11.8, 2.2, { fill: '#C8702A', r: 0.5 })) +
          each(18, (i) => {
            const right = i < 9
            return contact(
              i,
              box(x + (right ? 10.9 : 0.8), row(i) - 1.1, 1.7, 2.2, { fill: '#C8702A', r: 0.3 }) +
                disc(x + (right ? 8.9 : 4.5), row(i), 1.35, { fill: '#07090A', stroke: '#5B6165', sw: 0.2 }),
            )
          }),
      ) +
      each(9, (i) =>
        label(x - 0.7, row(i) + 0.5, i < 8 ? `${i} ${(i + 8).toString(16).toUpperCase()}` : last, {
          size: 1.4,
          color: INK,
          anchor: 'end',
        }),
      )
    )
  }
  const points = (y: number, side: 'in' | 'out') =>
    label(w - 12.4, side === 'in' ? 5.6 : h - 1.6, side.toUpperCase(), {
      size: 1.8,
      color: INK,
      anchor: 'middle',
      weight: 600,
    }) + each(16, (k) => led(w - 3.2, y + k * 2, false, 'green', { r: 0.6, off: GREEN_LENS, io: [side, k] }))
  const socket = (y: number, name: string, link: boolean, tags: [string, string]) =>
    linkRj45(27.4, y, 13.6, 17.4, link) +
    label(44.4, y + 9.6, name, { size: 2.4, color: INK, anchor: 'middle', weight: 700 }) +
    tags.map((text, i) => (text ? tag(41.6, y + (i ? 15.4 : 2), 5.6, text) : '')).join('')
  const plug = { x: w - 41.4, fill: safety ? '#C9A72A' : '#3F7F52' }
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, MX_BODY, 1.6) +
    label(42.4, 4.4, model.name, { size: 2.4, color: INK, weight: 700, max: 24 }) +
    (safety ? box(42.4, 5.6, 24, 0.9, { fill: '#F2C200' }) : box(42.4, 12.6, 21, 0.5, { fill: '#B23A2E' })) +
    label(42.4, 9.8, 'MELSEC MX', { size: 2, color: FAINT, weight: 600 }) +
    // Left part with its cover open: lamps at the edge, switch, button, card and USB beside them.
    recess(1, 1, 39.8, 33, MX_BAY) +
    recess(1, 33.4, 24.4, h - 35, MX_BAY) +
    box(1.6, 14, 8.6, 37, { fill: '#2B2F33', r: 0.5, stroke: '#000000', sw: 0.15 }) +
    shortLamps(
      8.8,
      16,
      2.25,
      [
        ['PWR', 'PWR'],
        ['RDY', 'RDY'],
        ['ERROR', 'ERROR'],
        ['P.RUN', 'P.RUN'],
        ['USER', 'USER'],
        ['CARD', 'CARD'],
        ['FUNC', 'FUNC'],
      ],
      lamps,
      print,
    ) +
    dark(33.4, 'P2', ['ERR', 'STS', 'STS', 'D LINK']) +
    dark(43.2, 'P1', ethercat ? ['ECER', 'ECRN'] : ['ERR', 'STS', 'STS', 'D LINK']) +
    // The EtherCAT type has two more lamps without a name.
    (ethercat
      ? each(2, (i) => disc(8.8, 47.3 + i * 2.05, 0.65, { fill: '#5B646B', stroke: '#000000', sw: 0.15 }))
      : '') +
    toggle(13.4, 11.4, lamps.run ? 0 : 0.5, ['RUN', 'STOP', 'RESET'], INK, 7) +
    label(31, 11.4, 'USB', { size: 1.7, color: INK, anchor: 'middle' }) +
    usb(29.3, 12.8, 'c', true) +
    pushButton(13.8, 26.6, 2.6) +
    label(13.8, 31.2, 'SD CARD', { size: 1.4, color: INK, anchor: 'middle' }) +
    label(13.8, 32.8, 'OFF', { size: 1.4, color: INK, anchor: 'middle' }) +
    cardSlot(10.4, 39.4, { w: 26, h: 3.6, vertical: true }) +
    label(3, 74, 'BATTERY', { size: 1.5, color: INK, max: 7 }) +
    part(
      'battery',
      box(14.6, 67, 6.6, 21, { fill: '#1B1E20', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        box(15.8, 72, 2.8, 13, { fill: '#050708', r: 0.4 }) +
        box(4, 77, 5.4, 6.4, { fill: '#ECEDE9', r: 0.5, stroke: '#000000', sw: 0.25 }) +
        each(2, (i) => box(6, 78.4 + i * 2.2, 1.4, 1.4, { fill: '#07090A' })),
    ) +
    // P2 is the upper socket. P1 is drawn first because it is the first of the list.
    socket(60.8, 'P1', !ethercat && lamps.link, ethercat ? ['', 'L/A'] : ['L ER', 'LINK']) +
    socket(37.6, 'P2', lamps.link, ['L ER', 'LINK']) +
    label(34.2, 80.6, ethercat ? 'EtherCAT' : 'CC-Link IE TSN', {
      size: 1.6,
      color: INK,
      anchor: 'middle',
      max: 15,
    }) +
    // Supply plug: +24 V on top, 0 V in the middle, earth below.
    part(
      'terminals',
      box(plug.x + 2, 66.4, 8, 10.4, { fill: plug.fill, r: 0.6, stroke: '#000000', sw: 0.25 }) +
        screw(plug.x + 6, 71.6, 1.9) +
        box(plug.x, 76.6, 12, 11.6, { fill: plug.fill, r: 0.6, stroke: '#000000', sw: 0.25 }) +
        each(3, (i) =>
          contact(
            i,
            box(plug.x + 5.6, 77.7 + i * 3.6, 2, 2.4, { fill: '#C8702A', r: 0.3 }) +
              disc(plug.x + 9.7, 78.9 + i * 3.6, 1.35, { fill: '#07090A' }),
          ),
        ),
    ) +
    ['+24V', '24G', '⏚']
      .map((t, i) => label(plug.x - 0.6, 79.5 + i * 3.6, t, { size: 1.6, color: INK, anchor: 'end' }))
      .join('') +
    (safety
      ? ledColumn(
          w - 33,
          8,
          2.6,
          ['SAFETY COM RUN', 'SAFETY COM ERR', 'TEST'].map((t): Row => [t, false, /ERR/.test(t) ? 'red' : 'green']),
          { side: 'left', size: 1.3, r: 0.7, color: INK, max: 11 },
        )
      : '') +
    // Right part: inputs above, outputs below, a lamp for every signal at the edge.
    block(7, 'S/S') +
    block(47, 'COM0') +
    points(8, 'in') +
    points(48.6, 'out')
  )
}

/* ---- GOT: operator panels ---- */

interface Glass {
  x: number
  y: number
  w: number
  h: number
}

/** Visible picture in its true size. With a lift it sits higher, because the lower edge is broader. */
function picture(s: Scene, lift = 0): Glass {
  const { w, h, model } = s
  const inches = model.screen?.inches ?? Math.hypot(w, h) / 32
  const ratio = (model.screen?.px_width ?? 4) / (model.screen?.px_height ?? 3)
  const full = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.92) / (full * ratio), (h * 0.84) / full)
  const g = { w: full * ratio * k, h: full * k }
  return { x: (w - g.w) / 2 + (frontOf(s).move ?? 0), y: ((h - g.h) / 2) * (1 - lift), ...g }
}
/** Small panels carry smaller print. */
const panelScale = ({ w }: Scene) => Math.max(0.68, Math.min(1.15, w / 270))

const show = (s: Scene, g: Glass, rim: number, edge: string, mono = false) =>
  box(g.x - rim, g.y - rim, g.w + 2 * rim, g.h + 2 * rim, { fill: edge, r: 1 }) +
  screen(g.x, g.y, g.w, g.h, s.lamps.power, { mono })

/** Places on the front in mm, measured in the figures of the manuals. */
interface Front {
  /** How far the picture lies to the right of the middle. */
  move?: number
  /** Flap over the USB sockets: left, top, width, height. */
  flap?: [number, number, number, number]
  /** Middle of the POWER lamp and the width of its bar. */
  lamp?: [number, number, number]
  /** Window of the sensor that notices a person: left, top, side. */
  eye?: [number, number, number]
  /** Plate with the name of the series: left, top, width, height. */
  plate?: [number, number, number, number]
  /** Middle of the field for contactless tags. */
  tag?: [number, number]
}

const fronts: [RegExp, Front][] = [
  [/^GT1695/, { flap: [8.4, 192.5, 20.6, 71], lamp: [22.5, 127.5, 0], eye: [16, 33, 12.4] }],
  [/^GT1685/, { move: 7.5, flap: [6.7, 148, 20.7, 71.5], lamp: [19.5, 122.6, 0], eye: [9.8, 27.4, 13.4] }],
  [/^GT1575/, { flap: [8.6, 144.8, 17.4, 44.2], lamp: [18.7, 109, 5] }],
  [/^GT1455/, { flap: [149, 71.6, 13, 39.4], lamp: [17, 120, 5], plate: [9.4, 7.6, 45, 5.6] }],
  [/^GT1275/, { lamp: [18, 107, 4] }],
  [/^GT1155/, { flap: [22.8, 115.7, 33, 14.3], lamp: [16.2, 119, 5], plate: [92, 7, 64, 6] }],
  [/^GT1050/, { lamp: [16.7, 120, 5], plate: [8, 9.6, 54, 6] }],
  [/^GT10[23]0/, { plate: [5.3, 5.3, 45, 5.4] }],
  [/^GT2715/, { flap: [6.2, 197.8, 16.4, 67.8], lamp: [15, 149.6, 10], eye: [8.8, 34.8, 16] }],
  [/^GT2712/, { move: 7.5, flap: [5.8, 151.6, 16.6, 67.7], lamp: [15.2, 123, 10], eye: [8.6, 32, 16] }],
  [/^GT2512-S/, { move: 7.5, flap: [5.8, 151.6, 16.6, 67.7], lamp: [15.2, 123, 10] }],
  [/^GT2[75]10-[SV]/, { flap: [6, 125, 16.6, 67.5], lamp: [15, 109.4, 10] }],
  [/^GT2[75]08/, { move: 3.7, flap: [5.8, 110.2, 16.6, 67.8], lamp: [15.2, 96.6, 10] }],
  [/^GT2705/, { move: 8.9, flap: [6.4, 48.9, 16.6, 72.6], lamp: [15.4, 37, 11] }],
  [/^GT2505/, { move: -2.9, flap: [146.5, 54, 12.5, 58.4], lamp: [17, 121.5, 6] }],
  [/^GT2310/, { lamp: [15, 109, 10] }],
  [/^GT2308/, { lamp: [15, 97, 10] }],
  // The GS2512 is built on the GT2512 with the wide picture.
  [/^G[TS]2512-WX/, { flap: [38.6, 201, 59, 12.6], lamp: [25, 207.6, 11] }],
  [/^GT2510-WX/, { flap: [38, 175, 59, 12.5], lamp: [27, 182.4, 11] }],
  [/^GT2507/, { flap: [37, 123.3, 59, 12.5], lamp: [24.5, 130.4, 11] }],
  // No POWER lamp in the data sheet of the GT21.
  [/^GT2107/, { flap: [37, 123.3, 59, 12.5] }],
  [/^GT3715-F/, { flap: [50, 249, 55.6, 13.2], lamp: [30.5, 256, 10], tag: [191, 256] }],
  [/^GT3712-W/, { flap: [50.8, 219, 55.5, 12.6], lamp: [31.5, 225, 10], tag: [191.5, 225] }],
  [/^GT3715/, { flap: [7.8, 206, 13, 56.6], lamp: [13.2, 146.5, 7], eye: [8.2, 32.4, 16], tag: [29.7, 131.6] }],
  [/^GT3712/, { move: 7.1, flap: [8.5, 160, 13, 55.5], lamp: [13.6, 120, 7], eye: [8.7, 28.4, 16], tag: [30.3, 104] }],
  [/^GT3710/, { flap: [8.5, 133.6, 12.9, 56.4], lamp: [13.6, 106, 7], tag: [30, 90] }],
  [/^GT3708/, { move: 3.8, flap: [8.5, 111.6, 13.2, 56.4], lamp: [13.6, 94, 7], tag: [29.8, 78.7] }],
]
const frontOf = ({ model }: Scene): Front => fronts.find(([name]) => name.test(model.name))?.[1] ?? {}

/** Flap over the sockets on the front; the lip to pull it is at the lower or the right end. */
function portFlap([x, y, w, h]: [number, number, number, number], fill: string, text = 'USB') {
  const upright = h > w
  const size = Math.min(upright ? w * 0.27 : h * 0.34, 4)
  return (
    box(x + 0.3, y + 0.5, w, h, { fill: '#000000', r: 1.4, opacity: 0.45 }) +
    box(x, y, w, h, { fill, r: 1.4, stroke: '#000000', sw: 0.3 }) +
    box(x + 0.6, y + 0.5, w - 1.2, 0.4, { fill: '#FFFFFF', opacity: 0.18, r: 0.2 }) +
    (upright
      ? box(x + w * 0.22, y + h - 6, w * 0.56, 1.6, { fill: '#000000', r: 0.8, opacity: 0.5 })
      : box(x + w - 6, y + h * 0.22, 1.6, h * 0.56, { fill: '#000000', r: 0.8, opacity: 0.5 })) +
    label(x + w / 2, y + h / 2 + size * 0.36, text, { size, color: FAINT, anchor: 'middle', max: w - 2 })
  )
}

/** What the figures show on the front beside the picture. */
function frontParts(s: Scene, fill: string, color: keyof typeof LED, text?: string) {
  const { flap, lamp, eye, plate } = frontOf(s)
  const on = s.lamps.power
  return (
    (eye && s.param('human_sensor', true)
      ? box(eye[0], eye[1], eye[2], eye[2], { fill: '#0E0A0C', stroke: '#4B5257', sw: 0.4, r: 1 })
      : '') +
    (plate
      ? box(plate[0], plate[1], plate[2], plate[3], { stroke: '#4B5257', sw: 0.3, r: 0.8 }) +
        label(plate[0] + 2, plate[1] + plate[3] * 0.72, 'GOT1000', { size: 3.6, color: '#C9CED1', weight: 700 })
      : '') +
    (flap && s.param('front_usb', true) ? portFlap(flap, fill, text) : '') +
    (lamp
      ? led(lamp[0], lamp[1], on, color, { name: 'POWER', ...(lamp[2] ? { w: lamp[2], h: 1.8 } : { r: 2.2 }) })
      : '')
  )
}

const got1000: Template = (s) => {
  const { w, h, param } = s
  const g = picture(s)
  const k = panelScale(s)
  const step = 4.6 * k
  return (
    // Dark grey frame that rises in one step towards the picture.
    housing(0, 0, w, h, '#43484C', 3) +
    box(step, step, w - 2 * step, h - 2 * step, { fill: '#2A2D30', r: 2.4, stroke: '#14171A', sw: 0.4 }) +
    line(step + 2, step + 0.5, w - step - 2, step + 0.5, '#FFFFFF', 0.4, 0.2) +
    show(s, g, 2.6 * k, '#121517', param('mono', false)) +
    (frontOf(s).plate
      ? ''
      : label(g.x, (g.y + step) / 2 + 1.2 * k, 'GOT1000', { size: 4.6 * k, color: '#C9CED1', weight: 700 })) +
    frontParts(s, '#383D41', 'green')
  )
}

const got2000: Template = (s) => {
  const { w, h, param } = s
  const wide = param('wide', false)
  const g = picture(s, wide && frontOf(s).flap ? 0.24 : 0)
  const k = panelScale(s)
  // The wide types have a glossy band under the picture, the others an even frame.
  const band = wide && frontOf(s).flap ? 19 : 0
  const old = param<string>('series', 'gt27') === 'gt23'
  return (
    housing(0, 0, w, h, old ? '#26292C' : '#1A1C1E', wide ? 2.4 : 3) +
    (band
      ? box(1.4, h - 1.4 - band, w - 2.8, band, { fill: '#060708', r: 1.2 }) +
        line(1.4, h - 1.6 - band, w - 1.4, h - 1.6 - band, '#7D868B', 0.5 * k)
      : box(3.4 * k, 3.4 * k, w - 6.8 * k, h - 6.8 * k, { stroke: old ? '#4B5257' : '#3A4044', sw: 0.6 * k, r: 2 })) +
    show(s, g, (wide ? 1.6 : 2.4) * k, '#050607', param('mono', false)) +
    label(g.x, g.y - (g.y - (band ? 0 : 3.4 * k)) * 0.36, 'GOT2000', {
      size: Math.min(4.6 * k, g.y * 0.4),
      color: '#D5DADD',
      weight: 700,
    }) +
    frontParts(s, '#24282B', 'blue')
  )
}

/** Field of the reader for contactless tags: a square with three waves. */
const tagMark = (x: number, y: number, a: number) =>
  box(x, y, a, a, { stroke: '#8D959A', sw: a * 0.05, r: a * 0.16 }) +
  each(3, (i) => {
    const r = a * (0.16 + i * 0.13)
    const cx = x + a * 0.3
    const cy = y + a / 2
    const p = (v: number) => v.toFixed(2)
    return path(`M${p(cx + r * 0.7)} ${p(cy - r * 0.7)}A${p(r)} ${p(r)} 0 0 1 ${p(cx + r * 0.7)} ${p(cy + r * 0.7)}`, {
      stroke: '#8D959A',
      sw: a * 0.06,
    })
  })

const got3000: Template = (s) => {
  const { w, h, lamps, param } = s
  const wide = param('wide', false)
  const g = picture(s, wide ? 0.34 : 0)
  const k = panelScale(s)
  const { tag } = frontOf(s)
  return (
    housing(0, 0, w, h, '#121415', 3) +
    (wide
      ? // Touch glass and frame are one sheet.
        box(2.2 * k, 2.2 * k, w - 4.4 * k, h - 4.4 * k, { fill: '#07080A', r: 2.2, stroke: '#3A4044', sw: 0.5 * k }) +
        path(
          `M${(w * 0.62).toFixed(2)} ${(2.6 * k).toFixed(2)}H${(w * 0.86).toFixed(2)}L${(w * 0.5).toFixed(2)} ${(h - 2.6 * k).toFixed(2)}H${(w * 0.26).toFixed(2)}Z`,
          {
            fill: '#FFFFFF',
            opacity: 0.035,
          },
        ) +
        line(2.6, h - 33.6, w - 2.6, h - 33.6, '#4B5257', 0.5)
      : box(2.2 * k, 2.2 * k, w - 4.4 * k, h - 4.4 * k, { stroke: '#3A4044', sw: 0.5 * k, r: 2 }) +
        box(g.x - 1.6 * k, g.y - 1.6 * k, g.w + 3.2 * k, g.h + 3.2 * k, { fill: '#050607', r: 1.2 })) +
    // A strip for the name runs along the upper edge.
    line(2.6, 18.5, w - 2.6, 18.5, '#4B5257', 0.5) +
    screen(g.x, g.y, g.w, g.h, lamps.power) +
    label(g.x, 12.4, 'GOT3000', { size: 4.6 * k, color: '#D5DADD', weight: 700 }) +
    (tag ? tagMark(tag[0] - 4, tag[1] - 4, 8) : '') +
    frontParts(s, '#1E2123', 'green', 'USB-C')
  )
}

const gotSimple: Template = (s) => {
  const { w, h, param } = s
  const flat = param<string>('series', 'gs21') === 'gs25'
  const g = picture(s, flat ? 0.24 : 0)
  const k = panelScale(s)
  const d = 8 * k
  return (
    housing(0, 0, w, h, flat ? '#1A1C1E' : '#222527', 4) +
    (flat
      ? box(1.4, h - 20.4, w - 2.8, 19, { fill: '#060708', r: 1.2 }) +
        line(1.4, h - 20.6, w - 1.4, h - 20.6, '#7D868B', 0.5 * k)
      : // A bevel runs from the frame down to the picture.
        box(g.x - d, g.y - d, g.w + 2 * d, g.h + 2 * d, { fill: '#101214', stroke: '#3F464B', sw: 0.5 * k }) +
        path(
          `M${(g.x - d).toFixed(2)} ${(g.y + g.h + d).toFixed(2)}l${(6 * k).toFixed(2)} ${(-6 * k).toFixed(2)}h${(g.w + 4 * k).toFixed(2)}l${(6 * k).toFixed(2)} ${(6 * k).toFixed(2)}Z`,
          { fill: '#2E3337' },
        )) +
    show(s, g, 1.8 * k, '#050607') +
    label(g.x, flat ? g.y * 0.66 : (g.y - d) * 0.68, 'GOT SIMPLE', {
      size: Math.min(4.8 * k, g.y * 0.34),
      color: '#D5DADD',
      weight: 700,
    }) +
    frontParts(s, '#24282B', 'blue')
  )
}

/** Panel software for a PC: a program window, no device. */
const softGot: Template = ({ w, h, lamps }) => {
  const bar = h * 0.06
  const b = bar * 0.42
  const by = 1.6 + (bar - b) / 2
  return (
    box(0, 0, w, h, { fill: '#8A9096', r: 3, stroke: '#4B5257', sw: 0.6 }) +
    box(1.6, 1.6, w - 3.2, bar, { fill: '#E9ECEE', r: 2 }) +
    box(5, by, b, b, { fill: '#5B6B78', r: 1 }) +
    label(8 + b, 1.6 + bar * 0.66, 'GT SoftGOT2000', { size: bar * 0.46, color: PRINT, weight: 600 }) +
    each(3, (i) => {
      const x = w - 11 - (2 - i) * bar * 0.9
      return i === 0
        ? line(x, by + b / 2, x + b, by + b / 2, '#3A4247', 0.9)
        : i === 1
          ? box(x, by, b, b, { stroke: '#3A4247', sw: 0.9 })
          : line(x, by, x + b, by + b, '#3A4247', 0.9) + line(x, by + b, x + b, by, '#3A4247', 0.9)
    }) +
    box(1.6, 1.6 + bar, w - 3.2, bar * 0.62, { fill: '#D3D8DB' }) +
    each(5, (i) => box(6 + i * 22, 1.6 + bar * 1.22, 14, bar * 0.18, { fill: '#6A7379', opacity: 0.7, r: 0.5 })) +
    screen(1.6, 1.6 + bar * 1.62, w - 3.2, h - 3.2 - bar * 1.62, lamps.power)
  )
}

export const mitsubishi: Record<string, Template> = {
  'mitsubishi-a': seriesA,
  'mitsubishi-fx1': fx1,
  'mitsubishi-fx2': fx2,
  'mitsubishi-fx3': fx3,
  'mitsubishi-iq-f': iqF,
  'mitsubishi-q': seriesQ,
  'mitsubishi-l': seriesL,
  'mitsubishi-iq-r': iqR,
  'mitsubishi-mx-r': mxR,
  'mitsubishi-mx-f': mxF,
  'mitsubishi-got1000': got1000,
  'mitsubishi-got2000': got2000,
  'mitsubishi-got3000': got3000,
  'mitsubishi-got-simple': gotSimple,
  'mitsubishi-got-softgot': softGot,
}
