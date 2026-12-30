import {
  box,
  button,
  cardSlot,
  cover,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  type LED,
  label,
  lcd,
  led,
  ledColumn,
  line,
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
  'PROG-E': (on) => [on.error, 'red'],
  'SD/RD': (on) => [on.link, 'green'],
}
const lamp = (name: string, on: Lamps): Row => {
  const own = OWN_LAMPS[name]
  return own ? [name, ...own(on)] : statusLed(name, on)
}
const lampRows = (names: string[], on: Lamps) => names.map((x) => lamp(x, on))

/** Largest letter size, up to `most`, at which the text needs no squeezing. */
const fitted = (text: string, width: number, most: number) => Math.min(most, width / (text.length * 0.6))

/** Round 8-pin socket of the programming port. */
function miniDin(cx: number, cy: number, r = 4.7) {
  const rows: [number, number][] = [
    [-0.36, 2],
    [0.02, 3],
    [0.38, 3],
  ]
  return (
    disc(cx, cy, r, { fill: '#AEB6BB', stroke: '#000000', sw: 0.25 }) +
    disc(cx, cy, r * 0.82, { fill: '#121618' }) +
    box(cx - r * 0.18, cy - r * 0.8, r * 0.36, r * 0.28, { fill: '#AEB6BB' }) +
    rows
      .map(([dy, count]) =>
        each(count, (i) => disc(cx + (i - (count - 1) / 2) * r * 0.42, cy + dy * r, r * 0.09, { fill: PIN })),
      )
      .join('')
  )
}

/** Upright socket for a flat cable or a soldered plug: two columns of pins between two latches. */
function pinSocket(x: number, y: number, w: number, h: number, pins: number, shell = '#15181A') {
  const rows = Math.max(1, pins / 2)
  const step = (h - 6) / rows
  const d = Math.min(0.9, step * 0.55)
  return (
    box(x + w * 0.2, y - 1.1, w * 0.6, h + 2.2, { fill: '#8D959A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    box(x, y, w, h, { fill: shell, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    box(x + w * 0.17, y + 1.6, w * 0.66, h - 3.2, { fill: '#050708', r: 0.3, stroke: '#4A5257', sw: 0.2 }) +
    box(x + w * 0.83, y + h / 2 - 2.4, w * 0.17, 4.8, { fill: '#050708' }) +
    each(rows, (r) =>
      each(2, (c) => box(x + w * (0.37 + 0.26 * c) - d / 2, y + 3 + (r + 0.5) * step - d / 2, d, d, { fill: PIN })),
    )
  )
}

/** Terminals below each other, with their names on the left. */
const screwColumn = (x: number, y: number, pitch: number, names: string[], ink: string) =>
  box(x, y, 9, names.length * pitch, { fill: '#24272A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
  names
    .map((name, i) => {
      const cy = y + (i + 0.5) * pitch
      return (
        screw(x + 4.5, cy, Math.min(2.6, pitch * 0.4), 90) +
        (i ? line(x + 0.5, y + i * pitch, x + 8.5, y + i * pitch, '#000000', 0.25, 0.6) : '') +
        label(x - 1, cy + 0.7, name, { size: 1.9, color: ink, anchor: 'end' })
      )
    })
    .join('')

/* ---- FX and iQ-F: compact PLCs ---- */

/** Inputs and outputs count in eights: after X7 comes X10. */
const octal = (letter: string, count: number) => Array.from({ length: count }, (_, i) => letter + i.toString(8))

/** Outputs with the common terminal in front of every group; the last group size repeats. */
function outputs(count: number, groups: number[], first = 0) {
  const names: string[] = []
  const y = octal('Y', count)
  for (let at = 0, g = 0; at < count; g++) {
    const size = groups[Math.min(g, groups.length - 1)] ?? 4
    names.push(`COM${first + g}`, ...y.slice(at, at + size))
    at += size
  }
  return names
}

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

/** The two lists for a type such as "FX3U-64M"; a type without a layout gets screws without names. */
function fxTerminals(s: Scene): [string[], string[]] {
  const [, series = '', points = ''] = /(FX\w+)-(\d+)/.exec(s.model.name) ?? []
  const lists = FX_TERMINALS[`${series.toLowerCase().replace('fx3ge', 'fx3g')}-${points}`]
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
  /** The names come from the maker's layout: their number gives the columns and the zigzag starts inside. */
  exact?: boolean
}

/** Height of a terminal block with its name strip. */
const BLOCK = 21

/**
 * Two staggered rows of screws and a name strip next to the face. Unused places
 * carry a dot, as on the real blocks.
 */
function fxBlock(x: number, y: number, w: number, list: string[], look: FxLook, bottom: boolean) {
  const columns =
    look.exact && list.length ? Math.ceil(list.length / 2) : Math.max(Math.ceil(list.length / 2), Math.round(w / 9.6))
  const swap = look.exact && !bottom ? 1 : 0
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
    : box(x, blockY, w, 14.2, { fill: look.block, r: 0.6, stroke: '#000000', sw: 0.25 }) +
      line(x + 0.6, blockY + 7.1, x + w - 0.6, blockY + 7.1, '#000000', 0.3, 0.6) +
      names
        .map((_, i) => {
          const top = tier((i + swap) % 2)
          return (
            (i > 1 || i % 2
              ? line(cx(i) - pitch / 2, top + 0.5, cx(i) - pitch / 2, top + 6.6, '#000000', 0.35, 0.55)
              : '') +
            disc(cx(i), top + 3.55, r, { fill: '#B9BCBE', stroke: '#000000', sw: 0.2 }) +
            line(cx(i) - r * 0.6, top + 3.55, cx(i) + r * 0.6, top + 3.55, '#3C454B', 0.45) +
            line(cx(i), top + 3.55 - r * 0.6, cx(i), top + 3.55 + r * 0.6, '#3C454B', 0.45)
          )
        })
        .join('')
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

/** Body, terminal blocks and raised face of a compact PLC. */
function fxBody({ w, h }: Scene, look: FxLook, top: string[], bottom: string[]) {
  const hole = (x: number, y: number) =>
    disc(x, y, 2.3, { fill: '#000000', opacity: 0.25 }) + disc(x, y, 1.7, { fill: '#14181A' })
  return (
    railClip(w * 0.2, h - 0.9) +
    railClip(w * 0.8 - 8, h - 0.9) +
    housing(0, 0, w, h, look.body) +
    hole(4, 4.6) +
    hole(w - 4, h - 4.6) +
    cover(1.6, BLOCK + 1, w - 3.2, h - 2 * BLOCK - 2, look.face, 1) +
    fxBlock(8, 0.6, w - 16, top, look, false) +
    fxBlock(8, h - BLOCK - 0.6, w - 16, bottom, look, true)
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

/** RUN/STOP slide switch with its text. */
const runStop = (x: number, y: number, lamps: Lamps, ink: string, w = 9) =>
  slider(x, y, w, 3, lamps.run ? 0 : 1) +
  label(x, y - 0.8, 'RUN', { size: 1.7, color: ink }) +
  label(x + w, y + 5, 'STOP', { size: 1.7, color: ink, anchor: 'end' })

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
  exact: true,
  body: '#34373A',
  face: '#4D5256',
  block: '#1D2022',
  strip: '#C9CDCF',
  stripInk: '#202427',
  ink: INK,
  lens: RED_LENS,
}
const FX5: FxLook = {
  exact: true,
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

/** Narrow FX with flat cable sockets instead of screws (FX2NC, FX3UC). */
function fxNarrow(s: Scene, look: FxLook, leds: string[], panel: string) {
  const { w, h, model, lamps } = s
  const half = Math.max(1, Math.ceil(inputsOf(s) / 16))
  const pitch = (w - 4) / (2 * half)
  const sw = Math.min(11, pitch - 3)
  const lens = Math.min(1.7, (pitch - 1.5) / 8)
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, look.body) +
    label(w / 2, 5.8, model.name, { size: 3.2, color: look.ink, anchor: 'middle', weight: 600, max: w - 5 }) +
    box(2, 8.2, w - 4, 12.4, { fill: panel, r: 0.6 }) +
    each(2, (c) =>
      ledColumn(5 + c * Math.min(16, (w - 5) / 2), 12, 5, lampRows(leds.slice(c * 2, c * 2 + 2), lamps), {
        size: 1.9,
        r: 0.95,
        color: INK,
        max: Math.min(16, (w - 5) / 2) - 3.4,
      }),
    ) +
    miniDin(8, 27.6, 4.6) +
    runStop(16, 26.4, lamps, look.ink) +
    (w > 50 ? cover(29, 23, w - 32, 9.4, look.face, 0.8) : '') +
    each(2 * half, (i) => {
      const input = i < half
      const x = 2 + i * pitch + (pitch - sw) / 2
      return (
        label(x + sw / 2, 36, octal(input ? 'X' : 'Y', 128)[(i % half) * 16] ?? '', {
          size: 1.9,
          color: look.ink,
          anchor: 'middle',
        }) +
        each(16, (k) =>
          led(x + sw / 2 + ((k % 8) - 3.5) * lens, 37.6 + Math.floor(k / 8) * 1.9, false, 'red', {
            r: lens * 0.33,
            off: look.lens,
            io: [input ? 'in' : 'out', (i % half) * 16 + k],
          }),
        ) +
        pinSocket(x, 42.6, sw, h - 53, 20)
      )
    }) +
    seam(2 + half * pitch, 34, 2 + half * pitch, h - 8.6) +
    terminals(3, h - 7.4, 3, { pitch: 3.6, height: 5, type: 'plug', color: '#15181A' }) +
    label(15.4, h - 4, '24V DC', { size: 1.8, color: look.ink })
  )
}

const fx1: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const extendable = param<string>('line', 'fx1s') === 'fx1n'
  const right = w - (extendable ? 8 : 4)
  const x = 26
  const out = outputsOf(s)
  const outY = h - BLOCK - 3 - ioHeight(right - x, out)
  return (
    fxBody(
      s,
      FX1,
      ['L', 'N', '⏚', 'S/S', ...octal('X', inputsOf(s))],
      ['0V', '24V', ...outputs(out, [1, 1, 2, 4, 4, 4, 8])],
    ) +
    recess(4.5, 25, 18.5, h - 50, '#9A9B94') +
    miniDin(13.7, 32.6) +
    each(
      2,
      (i) =>
        disc(9 + i * 9.4, 42.4, 1.9, { fill: '#D8DBDC', stroke: '#000000', sw: 0.2 }) +
        line(7.9 + i * 9.4, 43.2, 10.1 + i * 9.4, 41.6, '#3C454B', 0.5),
    ) +
    label(13.7, 47.4, 'VR1  VR2', { size: 1.6, color: PRINT, anchor: 'middle' }) +
    slider(8.2, 53.4, 11, 3.4, lamps.run ? 0 : 1) +
    label(13.7, 52.2, 'RUN  STOP', { size: 1.8, color: PRINT, anchor: 'middle' }) +
    ioLamps(x, 24.4, right - x, inputsOf(s), 'IN', FX1) +
    ioLamps(x, outY, right - x, out, 'OUT', FX1) +
    label(x, 41.6, 'MELSEC', { size: 2.2, color: '#5F6668', weight: 600 }) +
    label(x, 46.8, model.name, { size: fitted(model.name, right - x - 14, 4.2), color: PRINT, weight: 700 }) +
    (model.order_code ? label(x, 50.6, model.order_code, { size: 1.8, color: PRINT, max: right - x - 15 }) : '') +
    ledColumn(right - 11, 39.6, 4.6, lampRows(['POWER', 'RUN', 'ERROR'], lamps), {
      size: 1.9,
      r: 1,
      color: PRINT,
      max: 8.6,
    }) +
    (extendable ? cover(w - 6.6, 33, 5, h - 66, '#C4C4BB', 0.6) + vents(w - 5.4, 37, 2.6, h - 74, 5) : '')
  )
}

const fx2n: Template = (s) => {
  const { w, h, model, lamps } = s
  const right = w - 8
  const cw = Math.min(40, w * 0.27)
  const x = cw + 8
  const out = outputsOf(s)
  const outY = h - BLOCK - 3 - ioHeight(right - x, out)
  return (
    fxBody(s, FX2, ['⏚', 'L', 'N', 'COM', '24+', ...octal('X', inputsOf(s))], outputs(out, [4, 4, 4, 4, 8], 1)) +
    // The removable blocks are held by a screw at each end.
    [6, h - 6].map((y) => screw(y < 20 ? w - 4 : 4, y, 1.6)).join('') +
    cover(4, 24.4, cw, 21.6, '#E4E3DC', 1) +
    label(7, 30.2, 'MELSEC', { size: 2.4, color: '#5F6668', weight: 600 }) +
    label(7, 35, 'FX2N', { size: 4, color: PRINT, weight: 700 }) +
    vents(cw - 12, 38, 13, 5.4, 3, { color: '#6A7072' }) +
    recess(4, 47.6, cw, 18.4, '#84867F') +
    miniDin(12, 56.8) +
    runStop(21, 56, lamps, PRINT) +
    box(x - 1.4, 24.2, right - x + 1.4, ioHeight(right - x, inputsOf(s)) + 1.2, { fill: '#BCBDB6', r: 0.6 }) +
    box(x - 1.4, outY - 0.4, right - x + 1.4, ioHeight(right - x, out) + 1.2, { fill: '#BCBDB6', r: 0.6 }) +
    ioLamps(x, 24.6, right - x, inputsOf(s), 'IN', FX2) +
    ioLamps(x, outY, right - x, out, 'OUT', FX2) +
    label(x, 47.4, model.name, { size: 5, color: PRINT, weight: 700, max: right - x - 24 }) +
    (model.order_code ? label(x, 51.4, model.order_code, { size: 2, color: PRINT, max: right - x - 24 }) : '') +
    ledColumn(right - 14, 38.6, 4.6, lampRows(['POWER', 'RUN', 'BATT.V', 'PROG-E'], lamps), {
      size: 2,
      r: 1.05,
      color: PRINT,
      max: 11,
    }) +
    cover(w - 6.6, 32, 5, h - 64, '#B7B8B1', 0.6)
  )
}

const fx2: Template = (s) =>
  s.param<string>('line', 'fx2n') === 'fx2nc'
    ? fxNarrow(s, FX2, ['POWER', 'RUN', 'BATT.V', 'PROG-E'], '#4B5054')
    : fx2n(s)

/** FX3GE: an FX3G with a part on its left for Ethernet and the analogue terminals. */
function fx3ge(s: Scene) {
  const { w, h, lamps } = s
  const part = 40
  const plug = (y: number, names: string[], title: string, ty: number) =>
    terminals(5, y, names.length, { pitch: 6, height: 8, type: 'screw', color: FX3.block }) +
    names.map((t, i) => label(8 + i * 6, ty, t, { size: 1.8, color: INK, anchor: 'middle' })).join('') +
    label(5, title === 'INPUT' ? ty + 5.4 : ty - 4.8, `ANALOG ${title}`, { size: 1.8, color: INK })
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
    cover(1.6, 16, part - 3.2, h - 32, FX3.face, 1) +
    plug(3.4, ['V1+', 'I1+', 'V2+', 'I2+', 'VI-'], 'INPUT', 14.6) +
    rj45(6, 40, { link: lamps.link }) +
    label(6, 57, '10BASE-T/100BASE-TX', { size: 1.7, color: INK, max: 24 }) +
    ledColumn(26, 38, 4, lampRows(['100M', 'SD/RD', 'ERR', 'OPEN'], lamps), { size: 1.9, r: 1, color: INK, max: 9 }) +
    plug(h - 11.4, ['V+', 'I+', 'VI-'], 'OUTPUT', h - 13)
  )
}

const fx3: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('line', 'fx3u')
  if (kind === 'fx3ge') return fx3ge(s)
  if (kind === 'fx3uc') return fxNarrow(s, FX3, ['POWER', 'RUN', 'BATT', 'ERROR'], '#17191B')
  const out = outputsOf(s)
  const [top, bottom] = fxTerminals(s)
  const panel = (x: number, y: number, pw: number, ph: number) => box(x, y, pw, ph, { fill: '#1B1E20', r: 0.7 })

  if (kind === 'fx3u') {
    // The large removable top cover is the mark of this type.
    const cw = Math.min(58, w * 0.33)
    const x = cw + 9
    const right = w - 8
    const outY = h - BLOCK - 4 - ioHeight(right - x, out)
    return (
      fxBody(s, FX3, top, bottom) +
      cover(4, 24, cw, 27, '#6A7075', 1.2) +
      box(7, 27, cw - 6, 8, { fill: '#5A6065', r: 0.8 }) +
      label(9, 32.6, 'MELSEC FX3U', { size: 3, color: INK, weight: 600, max: cw - 10 }) +
      vents(9, 39, cw - 10, 8, 4) +
      recess(4, 52.6, cw, 13.6, '#1F2325') +
      miniDin(12, 59.4) +
      runStop(20.6, 58.4, lamps, INK) +
      panel(x - 1.6, 24, right - x + 1.6, ioHeight(right - x, inputsOf(s)) + 1.6) +
      panel(x - 1.6, outY - 0.6, right - x + 1.6, ioHeight(right - x, out) + 1.6) +
      ioLamps(x, 24.6, right - x, inputsOf(s), 'IN', FX3) +
      ioLamps(x, outY, right - x, out, 'OUT', FX3) +
      label(x, 47, model.name, { size: 5, color: INK, weight: 700, max: right - x - 24 }) +
      ledColumn(right - 14, 38.2, 4.5, lampRows(['POWER', 'RUN', 'BATT', 'ERROR'], lamps), {
        size: 2,
        r: 1.05,
        color: INK,
        max: 11,
      }) +
      cover(w - 6.6, 32, 5, h - 64, '#5A5E62', 0.6)
    )
  }

  // FX3S and FX3G: hinged port cover on the left, one or two covers for small add-on boards.
  const g = kind === 'fx3g'
  const right = w - (g ? 7.4 : 4)
  const x = 27
  const boards = g && w > 100 ? 2 : 1
  const outY = h - BLOCK - 3 - ioHeight(right - x, out)
  const by = 25.4 + ioHeight(right - x, inputsOf(s))
  const area = right - x - 13.5
  const bw = Math.min(34, (area - (boards - 1) * 2) / boards)
  return (
    fxBody(s, FX3, top, bottom) +
    recess(4, 24.4, 20, h - 48.8, '#1F2325') +
    usb(10, 27.4, 'mini') +
    label(14, 34.4, 'USB', { size: 1.8, color: INK, anchor: 'middle' }) +
    miniDin(14, 41.4) +
    label(14, 49, 'RS-422', { size: 1.8, color: INK, anchor: 'middle' }) +
    runStop(9.4, 55, lamps, INK) +
    ioLamps(x, 24.2, right - x, inputsOf(s), 'IN', FX3) +
    ioLamps(x, outY, right - x, out, 'OUT', FX3) +
    each(boards, (i) => {
      const bx = x + i * (bw + 2)
      return (
        cover(bx, by, bw, outY - by - 2.4, g ? '#6A7075' : '#5F656A', 1) +
        (i ? vents(bx + 3, by + 3, bw - 6, outY - by - 9, 4) : '')
      )
    }) +
    label(x + 2, by + 5, 'MELSEC', { size: 1.9, color: FAINT, weight: 600, max: bw - 4 }) +
    label(x + 2, by + 10, model.name, { size: fitted(model.name, bw - 3, 3.8), color: INK, weight: 700 }) +
    ledColumn(right - 10.4, by + 2.4, 4.1, lampRows(g ? ['POW', 'RUN', 'ERR', 'ALM'] : ['POW', 'RUN', 'ERR'], lamps), {
      size: 1.9,
      r: 1,
      color: INK,
      max: 8,
    }) +
    (g ? cover(w - 6.4, 33, 4.8, h - 66, '#5A5E62', 0.6) : '')
  )
}

/** Lamps of an iQ-F: state of the CPU on the left, card and serial port on the right. */
const fx5Lamps = (x: number, y: number, step: number, lamps: Lamps, serial: boolean, card: boolean) =>
  ledColumn(x, y, 3.5, lampRows(['PWR', 'ERR', 'P.RUN', 'BAT'], lamps), {
    size: 1.9,
    r: 0.95,
    color: INK,
    max: step - 3,
  }) +
  ledColumn(
    x + step,
    y,
    3.5,
    [...(card ? ['CARD'] : []), ...(serial ? ['RD', 'SD'] : []), 'SD/RD'].map((name) => lamp(name, lamps)),
    { size: 1.9, r: 0.95, color: INK, max: step - 3 },
  )

const fx5uc: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const spring = param<string>('terminals', 'connector') === 'spring'
  const half = Math.max(1, Math.ceil(inputsOf(s) / 16))
  const pitch = (w - 4) / (2 * half)
  const sw = Math.min(spring ? 18 : 11.5, pitch - 3)
  const lens = Math.min(1.7, (pitch - 1.5) / 8)
  const top = 46.2
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, FX5.body) +
    box(1, 1, w - 2, 7, { fill: '#3C4145', r: 0.8 }) +
    label(w / 2, 5.6, model.name, { size: 3, color: INK, anchor: 'middle', weight: 600, max: w - 5 }) +
    rj45(3, 10, { link: lamps.link }) +
    fx5Lamps(20.4, 11.8, Math.min(12.5, (w - 20) / 2), lamps, true, portCount(model, 'sd') > 0) +
    recess(3, 24, w - 6, 13, '#15181A') +
    cardSlot(4.4, 28, { w: 18, h: 2.6, name: 'SD' }) +
    slider(w > 60 ? 28 : w - 15, 28, 10, 2.8, lamps.run ? 0 : 0.5) +
    label((w > 60 ? 28 : w - 15) + 5, 26.8, 'RUN STOP', { size: 1.5, color: INK, anchor: 'middle', max: 12 }) +
    terminals(4.4, 31.8, 5, { pitch: 3.6, height: 4.4, type: 'plug', color: '#3C4145' }) +
    label(23.4, 35, 'RS-485', { size: 1.7, color: INK }) +
    each(2 * half, (i) => {
      const input = i < half
      const x = 2 + i * pitch + (pitch - sw) / 2
      return (
        label(x + sw / 2, 39.8, octal(input ? 'X' : 'Y', 128)[(i % half) * 16] ?? '', {
          size: 1.8,
          color: INK,
          anchor: 'middle',
        }) +
        each(16, (k) =>
          led(x + sw / 2 + ((k % 8) - 3.5) * lens, 41.4 + Math.floor(k / 8) * 1.8, false, 'green', {
            r: lens * 0.32,
            off: GREEN_LENS,
            io: [input ? 'in' : 'out', (i % half) * 16 + k],
          }),
        ) +
        (spring
          ? box(x, top - 0.6, sw, h - top - 6, { fill: '#4A5055', r: 0.6, stroke: '#000000', sw: 0.25 }) +
            each(20, (k) => {
              const px = x + sw * (k % 2 ? 0.73 : 0.27)
              const py = top + 1.4 + Math.floor(k / 2) * ((h - top - 8) / 10)
              return (
                box(px - 2.4, py - 0.9, 2, 1.9, { fill: '#C9CED1', r: 0.3, stroke: '#000000', sw: 0.12 }) +
                disc(px + 1.4, py, 1.05, { fill: '#07090A' })
              )
            })
          : pinSocket(x, top + 0.6, sw, h - top - 8, 20))
      )
    }) +
    terminals(3, h - 5.8, 3, { pitch: 3.6, height: 4.4, type: 'plug', color: '#3C4145' }) +
    label(15, h - 2.7, '24V DC', { size: 1.7, color: INK })
  )
}

/** Small plug-in terminals with a name for each wire and one for the whole plug. */
const smallPlug = (x: number, y: number, names: string[], title: string) =>
  terminals(x, y, names.length, { pitch: 4.1, height: 6.6, type: 'plug', color: '#3C4145' }) +
  names.map((t, i) => label(x + (i + 0.5) * 4.1, y - 0.9, t, { size: 1.5, color: INK, anchor: 'middle' })).join('') +
  label(x, y + 11.2, title, { size: 1.8, color: INK })

const iqF: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('line', 'fx5u')
  if (kind === 'fx5uc') return fx5uc(s)
  const out = outputsOf(s)
  const sd = portCount(model, 'sd') > 0
  const serial = portCount(model, 'rs485') > 0
  const bay = serial ? 46 : 28
  const boardX = bay + 7
  const block = w <= 100 ? 33 : Math.max(52, Math.min(w - boardX - 56, 5.5 + Math.ceil(inputsOf(s) / 8) * 25))
  const x = w - 6 - block
  const board = Math.min(50, x - boardX - 3)
  const outY = h - BLOCK - 2.6 - ioHeight(block, out)
  return (
    fxBody(s, FX5, ...fxTerminals(s)) +
    // Left: network port, below it the cover with card slot, switch and small terminals.
    each(portCount(model, 'ethernet'), (i) => rj45(5 + i * 16, 24, { link: lamps.link })) +
    label(20.6, 31, 'ETHERNET', { size: 1.7, color: INK, max: 11 }) +
    recess(4, 37.4, bay, h - 60.6, '#17191B') +
    (sd ? cardSlot(6, 42.6, { w: 21, h: 3, name: 'SD' }) : vents(6, 41, 21, 5, 3)) +
    (serial
      ? smallPlug(6, 51.4, ['SG', 'SDB', 'SDA', 'RDB', 'RDA'], 'RS-485') +
        smallPlug(28.4, 51.4, ['V1+', 'V2+', 'V-', 'V+', 'V-'], 'ANALOG') +
        slider(34, 42.8, 11, 3, lamps.run ? 0 : 0.5) +
        label(39.5, 41.4, 'RUN STOP', { size: 1.7, color: INK, anchor: 'middle', max: 13 })
      : usb(6.4, 54, 'mini') +
        label(10.3, 61.4, 'USB', { size: 1.8, color: INK, anchor: 'middle' }) +
        slider(17.6, 54.6, 11, 3, lamps.run ? 0 : 0.5) +
        label(23.1, 53.2, 'RUN STOP', { size: 1.7, color: INK, anchor: 'middle', max: 13 })) +
    // Middle: cover of the slot for an add-on board.
    cover(boardX, 24.4, board, h - 60, '#4A5055', 1.2) +
    box(boardX + 2, 27, board - 4, 6, { fill: '#5B6267', r: 0.8 }) +
    vents(boardX + 3, 38, board - 6, 12, 5) +
    label(boardX, h - 29.4, 'MELSEC iQ-F', { size: 2.2, color: FAINT, weight: 600, max: board }) +
    label(boardX, h - 24.6, model.name, { size: 3.9, color: INK, weight: 700, max: board }) +
    // Right: status lamps above, inputs and outputs below.
    fx5Lamps(x + block - 27, 26.2, 13.6, lamps, serial, sd) +
    line(x, 41, x + block, 41, '#000000', 0.3, 0.6) +
    ioLamps(x, outY - 2.4 - ioHeight(block, inputsOf(s)), block, inputsOf(s), 'IN', FX5) +
    ioLamps(x, outY, block, out, 'OUT', FX5) +
    box(w - 4, 34, 2.4, h - 68, { fill: '#17191B', r: 0.5 })
  )
}

/* ---- Q, L, iQ-R and A: modular PLCs ---- */

/** Free slots of a base that is one body with its CPU. */
const freeSlots = (x: number, y: number, slot: number, h: number, count: number) =>
  recess(x, y, slot * count, h, '#5B6165', 0.6) +
  each(
    count,
    (i) =>
      box(x + i * slot + 1.2, y + 2, slot - 2.4, h - 4, { fill: '#4A5054', r: 0.5, stroke: '#000000', sw: 0.2 }) +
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
      ) +
      box(x + i * slot + slot / 2 - 3, y + h - 7, 6, 2.4, { fill: '#1B1E20', r: 0.4 }) +
      label(x + i * slot + slot / 2, y + 8, String(i), { size: 3, color: '#C9CED1', anchor: 'middle' }),
  )

/** Power supply part of such a base. */
function powerPart(x: number, w: number, h: number, body: string, name: string, lamps: Lamps) {
  const n = 5
  const pitch = Math.min(9.4, (w - 8) / n)
  return (
    housing(x, 0, w, h, body, 1) +
    label(x + w / 2, 7.4, name, { size: 3, color: PRINT, anchor: 'middle', weight: 600, max: w - 6 }) +
    led(x + 7, 14.4, lamps.power, 'green', { r: 1.3 }) +
    label(x + 10, 15.4, 'POWER', { size: 2.4, color: PRINT }) +
    vents(x + 7, 22, w - 14, h * 0.34, 8, { color: '#4A5054' }) +
    seam(x + 2, h - 34, x + w - 2, h - 34) +
    terminals(x + (w - n * pitch) / 2, h - 24, n, {
      pitch,
      height: 11,
      color: '#24272A',
      names: ['L', 'N', '⏚', '24V', '24G'],
      nameColor: PRINT,
    }) +
    label(x + w / 2, h - 6.4, '100-240V AC', { size: 2.2, color: PRINT, anchor: 'middle' })
  )
}

const A_BODY = '#CFCDC2'

/** Lever of the A series with its positions printed around it. */
const leverSwitch = (cx: number, cy: number, r: number, lamps: Lamps) =>
  disc(cx, cy, r, { fill: '#24272A', stroke: '#000000', sw: 0.25 }) +
  group(cx, cy, box(-r * 0.24, -r * 0.95, r * 0.48, r * 1.35, { fill: '#E3E6E8', r: 0.5 }), lamps.run ? 45 : -45) +
  label(cx + r, cy - r - 0.6, 'RUN', { size: 2.1, color: PRINT, anchor: 'middle' }) +
  label(cx - r, cy - r - 0.6, 'STOP', { size: 2.1, color: PRINT, anchor: 'middle' }) +
  label(cx + r, cy + r + 2.4, 'RESET', { size: 2.1, color: PRINT, anchor: 'middle' }) +
  label(cx - r - 0.6, cy + r + 2.4, 'L.CLR', { size: 2.1, color: PRINT, anchor: 'middle' })

/** Front of an AnS or QnAS CPU. */
function ansCpu(x: number, w: number, h: number, s: Scene, card: boolean) {
  const { model, lamps } = s
  const bottom = card ? h - 41 : h - 34
  return group(
    x,
    0,
    housing(0, 0, w, h, A_BODY, 1) +
      box(1, 1, w - 2, 9, { fill: '#B9B7AB', r: 0.6 }) +
      label(w / 2, 7, model.name, { size: fitted(model.name, w - 6, 4), color: PRINT, anchor: 'middle', weight: 700 }) +
      ledColumn(6, 16.4, 5.4, lampRows(['RUN', 'ERROR'], lamps), { size: 2.6, r: 1.3, color: PRINT }) +
      leverSwitch(w * 0.7, 20, 4, lamps) +
      // The 25-pin programming port stands upright under a small door.
      cover(4, 31, w - 8, bottom - 35, '#DBD9CF', 1) +
      recess(8, 33.6, 15.4, bottom - 40.4, '#8E8D85') +
      dsub(9.6, 35, 25, { vertical: true, length: Math.min(52, bottom - 43.2) }) +
      label(27, 40, 'RS-422', { size: 2.6, color: PRINT, weight: 600 }) +
      each(5, (i) => box(w - 12, 46 + i * 4, 5, 1.6, { fill: '#8E8D85', r: 0.5 })) +
      (card
        ? cover(4, bottom, w - 8, 14, '#C4C2B6', 1) +
          cardSlot(8, bottom + 7, { w: w - 24, h: 3 }) +
          button(w - 13, bottom + 5.6, 6, 5, '#8E8D85') +
          label(8, bottom + 4.4, 'MEMORY CARD', { size: 2.1, color: PRINT }) +
          cover(4, bottom + 17, w - 8, 13, '#C4C2B6', 1) +
          label(w / 2, bottom + 24.6, 'BATTERY', { size: 2.4, color: PRINT, anchor: 'middle' })
        : cover(4, bottom, w - 8, 23, '#C4C2B6', 1) +
          label(w / 2, bottom + 8, 'BATTERY', { size: 2.4, color: PRINT, anchor: 'middle' }) +
          label(w / 2, bottom + 12, 'MEMORY CASSETTE', { size: 2.1, color: PRINT, anchor: 'middle', max: w - 14 }) +
          box(w / 2 - 8, bottom + 17.4, 16, 2.4, { fill: '#8E8D85', r: 1 })) +
      screw(w / 2, h - 5, 2.4),
  )
}

const seriesA: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const form = param<string>('form', 'small')
  if (form === 'integrated') {
    const slots = param('slots', 5)
    const slot = (w * 0.56) / slots
    const cpu = 54.5
    const tail = 14
    const power = w - cpu - slot * slots - tail - 6
    return (
      housing(0, 0, w, h, '#B9B7AB', 1.5) +
      powerPart(3, power, h, A_BODY, 'MELSEC', lamps) +
      ansCpu(3 + power, cpu, h, s, false) +
      freeSlots(3 + power + cpu, 5, slot, h - 10, slots) +
      cover(w - tail - 1, h * 0.24, tail - 2, h * 0.52, A_BODY, 0.8) +
      label(w - tail / 2 - 2, h * 0.5, 'OUT', { size: 3, color: PRINT, anchor: 'middle' }) +
      each(2, (i) => screw(w - tail / 2 - 2, i ? h - 9 : 9, 2.4))
    )
  }
  if (form === 'large') {
    return (
      housing(0, 0, w, h, A_BODY, 1.2) +
      each(2, (i) => cover(w / 2 - 9, i ? h - 11 : 2, 18, 9, '#B9B7AB', 1) + screw(w / 2, i ? h - 6.5 : 6.5, 2.8)) +
      box(3, 13.5, w - 6, 11, { fill: '#4B4A44', r: 0.8 }) +
      label(w / 2, 21.2, model.name, { size: 6, color: INK, anchor: 'middle', weight: 700, max: w - 12 }) +
      // Message window: it stays dark because its text is not read.
      recess(6, 28.5, w - 12, 12, '#2A1614') +
      each(16, (i) => box(8.4 + i * ((w - 16.8) / 16), 31.4, (w - 16.8) / 16 - 0.9, 6.2, { fill: '#432421', r: 0.2 })) +
      ledColumn(11, 48.4, 7, lampRows(['RUN', 'ERROR'], lamps), { size: 3.4, r: 1.7, color: PRINT }) +
      disc(w - 21, 54, 8, { fill: '#8D959A', stroke: '#000000', sw: 0.3 }) +
      disc(w - 21, 54, 5.6, { fill: '#C9CED1', stroke: '#000000', sw: 0.2 }) +
      group(w - 21, 54, box(-0.8, -3.4, 1.6, 6.8, { fill: '#1B1E20', r: 0.4 }), lamps.run ? 30 : -30) +
      label(w - 13.4, 45, 'RUN', { size: 2.6, color: PRINT, anchor: 'middle' }) +
      label(w - 28.6, 45, 'STOP', { size: 2.6, color: PRINT, anchor: 'middle' }) +
      label(w - 21, 65.4, 'PAUSE  STEP RUN', { size: 2.2, color: PRINT, anchor: 'middle', max: 30 }) +
      // Door of the memory cassette with its battery.
      cover(5, 70, w - 10, 74, '#DBD9CF', 1.2) +
      box(10, 75, w - 20, 12, { fill: '#C4C2B6', r: 0.8 }) +
      label(w / 2, 82.6, 'MEMORY CASSETTE', { size: 3.2, color: PRINT, anchor: 'middle', max: w - 26 }) +
      vents(14, 94, w - 28, 30, 7, { color: '#6A685E' }) +
      box(w / 2 - 10, 134, 20, 4, { fill: '#8E8D85', r: 2 }) +
      cover(5, 149, w - 10, 70, '#C4C2B6', 1.2) +
      recess(12, 154, 21, 60, '#8E8D85') +
      dsub(15.4, 157, 25, { vertical: true, length: 53 }) +
      label(38, 162, 'RS-422', { size: 3.4, color: PRINT, weight: 600 }) +
      button(42, 178, 18, 9, '#4B4A44', 'RESET') +
      button(42, 194, 18, 9, '#4B4A44', 'L.CLR') +
      seam(2, 224, w - 2, 224) +
      label(w / 2, 232, 'MELSEC-A', { size: 4, color: PRINT, anchor: 'middle', weight: 600 })
    )
  }
  return ansCpu(0, w, h, s, param('card', false))
}

const Q_BODY = '#D8D9D4'

/** Front of a Q CPU, one slot of 27.4 mm wide. */
/** Q02(H) to Q25H: card with eject button, five DIP switches, two levers, USB type B above the RS-232 port. */
function qHighPerformance(x: number, w: number, h: number, s: Scene) {
  const { model, lamps } = s
  const usbB = portCount(model, 'usb_b') > 0
  const lever = (lx: number, ly: number, names: [string, string], at: number) =>
    slider(lx, ly, 8.4, 3, at) +
    label(lx + 0.2, ly - 0.9, names[0], { size: 1.5, color: PRINT }) +
    label(lx + 8.4, ly + 5, names[1], { size: 1.5, color: PRINT, anchor: 'end' })
  return group(
    x,
    0,
    housing(0, 0, w, h, Q_BODY, 0.8) +
      box(w / 2 - 6, 0.7, 12, 2, { fill: '#8D959A', r: 0.5 }) +
      box(0.8, 3.6, w - 1.6, 7, { fill: '#4B5054', r: 0.5 }) +
      label(w / 2, 8.3, model.name, {
        size: fitted(model.name, w - 3, 3.4),
        color: INK,
        anchor: 'middle',
        weight: 700,
      }) +
      box(1.6, 12, w - 3.2, 16.4, { fill: '#ECEDE9', r: 0.5 }) +
      ledColumn(4, 15, 3.7, lampRows(['MODE', 'RUN', 'ERR.', 'USER'], lamps), {
        size: 1.9,
        r: 1,
        color: PRINT,
        max: 8.6,
      }) +
      ledColumn(15.4, 15, 3.7, lampRows(['BAT.', 'BOOT'], lamps), { size: 1.9, r: 1, color: PRINT, max: 8.6 }) +
      // Upper bay: memory card, DIP switches and the two levers.
      recess(1.6, 30, w - 3.2, 31, '#A6A9A5') +
      cardSlot(3.4, 32, { w: 23, h: 4.6, vertical: true }) +
      button(3.2, 56, 5, 3.4, '#6A7074') +
      label(9, 58.6, 'EJECT', { size: 1.4, color: PRINT }) +
      box(11.6, 32, 12.6, 11, { fill: '#23282B', r: 0.4 }) +
      each(
        5,
        (i) =>
          slider(12.6 + i * 2.3, 34, 1.4, 5.2, 1) +
          label(13.3 + i * 2.3, 41.8, String(i + 1), { size: 1.5, color: INK, anchor: 'middle' }),
      ) +
      lever(13.6, 45.6, ['STOP', 'RUN'], lamps.run ? 1 : 0) +
      lever(13.6, 53.4, ['RESET', 'L.CLR'], 0.5) +
      // Lower bay: ports.
      recess(1.6, 63, w - 3.2, 28, '#A6A9A5') +
      (usbB
        ? usb(w - 15.6, 64.4, 'b') + label(3.4, 71, 'USB', { size: 1.9, color: PRINT, weight: 600 })
        : box(3.6, 65, w - 7.2, 8, { fill: '#7D817E', r: 0.6 })) +
      miniDin(w / 2, 81.6, 5.2) +
      label(w / 2, 89.8, 'RS-232', { size: 1.8, color: PRINT, anchor: 'middle' }) +
      box(w / 2 - 6, h - 5.2, 12, 2.8, { fill: '#8D959A', r: 0.5, stroke: '#000000', sw: 0.2 }),
  )
}

function qCpu(x: number, w: number, h: number, s: Scene) {
  const { model, lamps, param } = s
  const form = param<string>('form', 'universal')
  if (form === 'high-performance') return qHighPerformance(x, w, h, s)
  const basic = form === 'basic'
  const sd = param<string>('card', '') === 'sd'
  const memory = param<string>('card', '') === 'memory'
  const eth = portCount(model, 'ethernet') > 0
  const mini = portCount(model, 'usb_mini') > 0
  const rows = (names: string[], lx: number) =>
    ledColumn(lx, 15, 3.7, lampRows(names, lamps), { size: 1.9, r: 1, color: PRINT, max: 8.6 })
  return group(
    x,
    0,
    housing(0, 0, w, h, Q_BODY, 0.8) +
      box(w / 2 - 6, 0.7, 12, 2, { fill: '#8D959A', r: 0.5 }) +
      box(0.8, 3.6, w - 1.6, 7, { fill: '#4B5054', r: 0.5 }) +
      label(w / 2, 8.3, model.name, {
        size: fitted(model.name, w - 3, 3.4),
        color: INK,
        anchor: 'middle',
        weight: 700,
      }) +
      box(1.6, 12, w - 3.2, sd ? 20 : 16.4, { fill: '#ECEDE9', r: 0.5 }) +
      (basic
        ? rows(['RUN', 'ERR.'], 4)
        : rows(['MODE', 'RUN', 'ERR.', 'USER'], 4) +
          rows(eth ? ['BAT.', 'BOOT', 'SD/RD'] : ['BAT.', 'BOOT'], 15.4) +
          (sd ? ledColumn(4, 29.8, 4, lampRows(['SD CARD'], lamps), { size: 1.9, r: 1, color: PRINT }) : '')) +
      // Upper bay: card and mode switch.
      recess(1.6, 34, w - 3.2, 25, '#A6A9A5') +
      (memory || sd
        ? cardSlot(3.6, 36, { w: 21, h: sd ? 3.2 : 4.6, vertical: true }) +
          button(10.4, 36.4, 4.6, 4.6, '#6A7074') +
          label(9.8, 57, sd ? 'SD' : 'CARD', { size: 1.7, color: PRINT })
        : each(4, (i) => box(3.8, 37.6 + i * 5, 7.4, 2, { fill: '#7D817E', r: 0.6 }))) +
      slider(20.6, 41, 3.8, 12, lamps.run ? 1 : 0.5) +
      ['RESET', 'STOP', 'RUN']
        .map((t, i) => label(19.9, 43.6 + i * 4.2, t, { size: 1.6, color: PRINT, anchor: 'end' }))
        .join('') +
      // Lower bay: ports.
      recess(1.6, 61, w - 3.2, 28.4, '#A6A9A5') +
      (mini
        ? usb(w - 11.4, 63, 'mini') + label(3.6, 66, 'USB', { size: 1.9, color: PRINT, weight: 600 })
        : box(3.6, 63, w - 7.2, 4, { fill: '#7D817E', r: 0.6 })) +
      (eth
        ? rj45((w - 14.6) / 2, 69.8, { link: lamps.link, w: 14.6, h: 12.4 }) +
          label(w / 2, 86.4, 'ETHERNET', { size: 1.9, color: PRINT, anchor: 'middle' })
        : miniDin(w / 2, 75.6, 5.2) + label(w / 2, 85.4, 'RS-232', { size: 1.9, color: PRINT, anchor: 'middle' })) +
      box(w / 2 - 6, h - 5.6, 12, 3, { fill: '#8D959A', r: 0.5, stroke: '#000000', sw: 0.2 }),
  )
}

const seriesQ: Template = (s) => {
  const { w, h, lamps, param } = s
  if (param<string>('form', 'universal') !== 'integrated') return qCpu(0, w, h, s)
  const slots = param('slots', 5)
  const slot = Math.min(27.4, (w * 0.9) / (slots + 3))
  const tail = 13
  const power = w - slot * (slots + 1) - tail - 4
  return (
    housing(0, 0, w, h, '#A6A9A5', 1) +
    powerPart(2, power, h, Q_BODY, 'MELSEC-Q', lamps) +
    qCpu(2 + power, slot, h, s) +
    freeSlots(2 + power + slot, 3, slot, h - 6, slots) +
    cover(w - tail - 0.5, h * 0.22, tail - 1.5, h * 0.56, Q_BODY, 0.8) +
    label(w - tail / 2 - 1.2, h * 0.5, 'OUT', { size: 2.8, color: PRINT, anchor: 'middle' }) +
    each(2, (i) => screw(w - tail / 2 - 1.2, i ? h - 8 : 8, 2))
  )
}

const seriesL: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const eth = portCount(model, 'ethernet') > 0
  const sd = portCount(model, 'sd') > 0
  const cclink = param('cclink', false)
  // The CPU takes 70 mm; the CC-Link part of the BT type stands to its right.
  const cpu = cclink ? Math.min(70, w * 0.72) : w
  const x2 = cpu - 28.5
  const lever = (x: number, y: number) => box(x, y, 6, 2, { fill: '#3E4347', r: 0.5, stroke: '#000000', sw: 0.2 })
  return (
    railClip(cpu / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, '#E1E2DE') +
    box(0.8, 2.8, w - 1.6, 7, { fill: '#4B5054', r: 0.6 }) +
    label(4, 7.6, model.name, { size: 3.9, color: INK, weight: 700 }) +
    label(cpu - 4, 7.4, 'MELSEC-L', { size: 2.4, color: '#C9CED1', anchor: 'end' }) +
    [2, w - 8].map((x) => lever(x, 0.5) + lever(x, h - 2.6)).join('') +
    (param('display', false)
      ? cover(3, 12, x2 - 5, 33.4, '#CDCFCA', 1) +
        lcd(6.6, 15.6, x2 - 12.2, 18, ['CPU MON/TEST', 'CPU SETTING', 'UNIT MON/TEST', 'OPTION'], lamps.power, {
          back: '#A9BF9A',
        }) +
        ['◂', '▴', '▾', '▸', 'OK', 'ESC']
          .map((t, i) => button(5.6 + i * ((x2 - 10.2) / 6), 38, (x2 - 10.2) / 6 - 1, 5, '#6A7074', t))
          .join('')
      : cover(3, 12, x2 - 5, 33.4, '#D5D6D1', 1) + box(8, 39, x2 - 15, 2, { fill: '#A6A9A5', r: 1 })) +
    recess(3, 47.4, x2 - 5, h - 51.4, '#B4B7B2') +
    (eth
      ? rj45(5.4, 50.6, { link: lamps.link }) + label(5.4, 65.4, 'ETHERNET', { size: 1.9, color: PRINT })
      : miniDin(12.4, 57, 5) + label(12.4, 65.4, 'RS-232', { size: 1.9, color: PRINT, anchor: 'middle' })) +
    usb(x2 - 14.4, 53.6, 'mini') +
    label(x2 - 10.5, 60.6, 'USB', { size: 1.9, color: PRINT, anchor: 'middle' }) +
    (sd
      ? cardSlot(6, 74, { w: 25, h: 3.4 }) +
        label(6, 72.4, 'SD CARD', { size: 1.9, color: PRINT }) +
        button(x2 - 7.6, 73.2, 4, 5, '#6A7074')
      : box(6, 73, x2 - 11, 6, { fill: '#9DA09B', r: 0.8 })) +
    // Right column: lamps, mode switch and the socket of the built-in inputs and outputs.
    seam(x2, 10.4, x2, h - 1.6) +
    box(x2 + 1.6, 12, 25, 17, { fill: '#F0F1EE', r: 0.6 }) +
    ledColumn(x2 + 4, 15, 3.8, lampRows(['MODE', 'RUN', 'ERR.', 'USER'], lamps), { size: 1.9, r: 1, color: PRINT }) +
    ledColumn(x2 + 15, 15, 3.8, lampRows(['BAT.', 'BOOT', 'I/O ERR.'], lamps), {
      size: 1.9,
      r: 1,
      color: PRINT,
      max: 8,
    }) +
    slider(x2 + 7.4, 34.4, 13.6, 3.6, lamps.run ? 1 : 0.5) +
    label(x2 + 14.2, 33, 'RESET STOP RUN', { size: 1.7, color: PRINT, anchor: 'middle' }) +
    pinSocket(x2 + 7.6, 42.6, 12.6, h - 48, 40) +
    (cclink
      ? seam(cpu, 1.6, cpu, h - 1.6) +
        label(cpu + 4, 7.4, 'CC-Link', { size: 2.8, color: INK, weight: 600 }) +
        box(cpu + 1.8, 12, w - cpu - 4, 17, { fill: '#F0F1EE', r: 0.6 }) +
        ledColumn(cpu + 4.4, 15, 3.8, [['RUN', false, 'green'], ...lampRows(['MST', 'S MST', 'L RUN'], lamps)], {
          size: 1.9,
          r: 1,
          color: PRINT,
        }) +
        // The state of the link itself is not read, so all its lamps stay dark.
        ledColumn(
          cpu + 15,
          15,
          3.8,
          ['L ERR.', 'SD', 'RD'].map((name): Row => [name, false, 'red']),
          { size: 1.9, r: 1, color: PRINT, max: 8 },
        ) +
        recess(cpu + 5, 32.4, 11, 7, '#2A1614') +
        each(2, (i) => label(cpu + 7.6 + i * 4, 38, '8', { size: 5.4, color: '#4A2622', mono: true })) +
        label(cpu + 17.4, 37, 'ST. NO.', { size: 1.7, color: PRINT }) +
        screwColumn(cpu + 13, 44, (h - 50) / 5, ['DA', 'DB', 'DG', 'SLD', 'FG'], PRINT)
      : '')
  )
}

const R_BODY = '#33373A'
const R_PANEL = '#17191B'
const R_COVER = '#4A4F53'

/** Housing of one iQ-R module with latch, name and lamp field. */
const rModule = (w: number, h: number, name: string, panel: number) =>
  housing(0, 0, w, h, R_BODY, 1) +
  box(w / 2 - 5, 0.6, 10, 2.6, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 }) +
  label(w / 2, 8, name, { size: fitted(name, w - 4, 3.4), color: INK, anchor: 'middle', weight: 700 }) +
  box(1.4, 10, w - 2.8, panel, { fill: R_PANEL, r: 0.6 }) +
  box(1.4, 10, w - 2.8, 0.6, { fill: '#FFFFFF', opacity: 0.14 }) +
  box(w / 2 - 5, h - 3.6, 10, 2.4, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 })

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

const iqR: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const kind = param<string>('kind', 'general')
  const network = param('network', false)
  const motion = kind === 'motion'
  const safety = kind === 'safety'
  const sd = param('sd', true)
  const cpu = network || safety ? w / 2 : w
  const print = { size: 1.6, r: 0.95, color: INK }
  const name = safety ? model.name.replace(/-SET$/, '') : model.name
  const usbPort = portCount(model, 'usb_mini') > 0

  const left =
    ledColumn(
      3.8,
      13.2,
      3.7,
      lampRows(motion ? ['READY', 'ERROR'] : ['READY', 'ERROR', 'P RUN', 'USER', 'BATTERY'], lamps),
      { ...print, max: 7.6 },
    ) +
    ledColumn(
      14,
      13.2,
      3.7,
      lampRows([...(motion ? [] : ['BOOT', 'FUNCTION']), ...(sd ? ['CARD READY', 'CARD ACCESS'] : [])], lamps),
      { ...print, max: 8.8 },
    ) +
    (motion ? dots(3.4, 21.4, 12, 7, 3) : '') +
    cover(1.4, 33.4, cpu - 2.8, 31, R_COVER, 0.8) +
    (sd
      ? cardSlot(3.4, 39.2, { w: 17.4, h: 3, name: 'SD' }) + button(22, 38.4, 3, 4.4, '#8D959A')
      : each(3, (i) => box(3.4, 37.4 + i * 2.6, cpu - 6.8, 1.1, { fill: '#000000', opacity: 0.35, r: 0.5 }))) +
    slider(7, 50, cpu - 14, 3.4, lamps.run ? 0 : 0.5) +
    label(cpu / 2, 48.6, 'RUN STOP RESET', { size: 1.6, color: INK, anchor: 'middle', max: cpu - 8 }) +
    box(cpu / 2 - 6, 60, 12, 1.6, { fill: '#000000', opacity: 0.4, r: 0.8 }) +
    recess(1.4, 66, cpu - 2.8, h - 71.4, '#24272A') +
    (motion
      ? each(2, (i) => disc(cpu / 2 - 3.4 + i * 6.8, 71.4, 2.5, { fill: '#050708', stroke: '#8D959A', sw: 0.6 })) +
        box(cpu / 2 - 7.4, 68, 14.8, 6.8, { stroke: '#8D959A', sw: 0.4, r: 0.8 }) +
        label(cpu / 2, 77.6, 'SSCNET III/H', { size: 1.6, color: INK, anchor: 'middle', max: cpu - 6 })
      : usbPort
        ? usb(cpu - 11.6, 69, 'mini') + label(3.6, 72, 'USB', { size: 1.9, color: INK })
        : '') +
    rj45((cpu - 15) / 2, 80, { link: lamps.link, w: 15, h: 12.6 }) +
    label(cpu / 2, 96.4, motion ? 'PERIPHERAL I/F' : 'ETHERNET', { size: 1.7, color: INK, anchor: 'middle' })

  const right = network
    ? ledColumn(cpu + 3.8, 13.2, 3.7, [['RUN', false, 'green'], ...lampRows(['MST', 'D LINK'], lamps)], {
        ...print,
        max: 7.6,
      }) +
      // Lamps of the network itself: its state is not read, so they stay dark.
      ledColumn(
        cpu + 14.4,
        13.2,
        3.7,
        ['ERR.', 'L ERR.', 'SD', 'RD'].map((x): Row => [x, false, 'red']),
        { ...print, max: 8 },
      ) +
      dots(cpu + 7.6, 34.6, 13, 7.4, 3) +
      label(cpu + 14, 45.4, 'CC-Link IE', { size: 2, color: INK, anchor: 'middle' }) +
      recess(cpu + 1.4, 48, cpu - 2.8, h - 53.4, '#24272A') +
      each(
        Math.max(0, portCount(model, 'ethernet') - 1),
        (i) =>
          rj45(cpu + (cpu - 15) / 2, 51 + i * 21, { link: false, w: 15, h: 12.6 }) +
          label(cpu + cpu / 2, 67.2 + i * 21, `P${i + 1}`, { size: 2, color: INK, anchor: 'middle' }),
      )
    : safety
      ? ledColumn(
          cpu + 3.8,
          13.2,
          3.7,
          [
            ['READY', false, 'green'],
            ['ERROR', false, 'red'],
          ],
          { ...print },
        ) +
        cover(cpu + 1.4, 33.4, cpu - 2.8, h - 39, R_COVER, 0.8) +
        box(cpu + cpu / 2 - 6, h - 12, 12, 1.6, { fill: '#000000', opacity: 0.4, r: 0.8 }) +
        label(cpu * 1.5, 42, 'SAFETY', { size: 2.6, color: '#F2C200', anchor: 'middle', weight: 600 }) +
        label(cpu * 1.5, 46, 'FUNCTION MODULE', { size: 1.7, color: INK, anchor: 'middle', max: cpu - 6 })
      : ''

  return (
    (safety ? rModule(cpu, h, name, 21) + group(cpu, 0, rModule(cpu, h, 'R6SFM', 21)) : rModule(w, h, name, 21)) +
    left +
    right +
    (safety ? each(2, (i) => box(i * cpu + 1.4, 31.4, cpu - 2.8, 1.2, { fill: '#F2C200' })) : '') +
    (network ? seam(cpu, 10, cpu, h - 5) : '')
  )
}

const mxR: Template = ({ w, h, model, lamps }) => {
  const third = w / 3
  const px = third + 9
  return (
    housing(0, 0, w, h, '#22262A', 1.4) +
    each(3, (i) =>
      box(i * third + third / 2 - 5, 0.6, 10, 2.6, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 }),
    ) +
    box(1.4, 4.4, w - 2.8, 9.6, { fill: '#3B4045', r: 0.8 }) +
    label(5, 10.8, model.name, { size: 4.4, color: INK, weight: 700, max: w * 0.5 }) +
    label(w - 5, 10.6, 'MELSEC MX', { size: 2.8, color: FAINT, anchor: 'end', weight: 600 }) +
    // The names of the lamps were not found in a document, so none are printed.
    box(3, 17, third - 4, 13, { fill: '#0E1113', r: 0.8 }) +
    each(6, (i) => {
      const lit = [lamps.power, lamps.run, lamps.error][i] ?? false
      return led(8 + (i % 3) * 7, 20.8 + Math.floor(i / 3) * 5.4, lit, i === 2 ? 'red' : 'green', { w: 3.6, h: 1.8 })
    }) +
    cover(3, 33, third - 4, h - 41, '#3B4045', 1) +
    cardSlot(5, 41, { w: third - 8, h: 3, name: 'SD' }) +
    usb((third + 2 - 9) / 2, 53, 'c') +
    label((third + 2) / 2, 60.4, 'USB', { size: 2, color: INK, anchor: 'middle' }) +
    slider(7, 71, third - 12, 3.4, lamps.run ? 0 : 0.5) +
    vents(7, 81, third - 12, 12, 4) +
    seam(third + 0.6, 15, third + 0.6, h - 5) +
    cover(third + 3, 17, 2 * third - 6, 28, '#2F3438', 1) +
    vents(third + 8, 22, 2 * third - 16, 18, 6) +
    recess(third + 3, 48, 2 * third - 6, h - 56, '#0E1113') +
    rj45(px, 50.6, { link: lamps.link, w: 15.4, h: 13 }) +
    label(px + 18, 58.2, 'ETHERNET', { size: 2.2, color: INK }) +
    seam(third + 6, 67, w - 6, 67) +
    label(px, 71.6, 'CC-Link IE TSN / EtherCAT', { size: 2.2, color: FAINT }) +
    // The state of the motion network is not read.
    each(
      Math.max(0, portCount(model, 'ethernet') - 1),
      (i) =>
        rj45(px + i * 21, 74.4, { link: false, w: 15.4, h: 13 }) +
        label(px + 7.7 + i * 21, 91.4, `P${i + 1}`, { size: 2.2, color: INK, anchor: 'middle', weight: 600 }),
    ) +
    each(3, (i) =>
      box(i * third + third / 2 - 5, h - 3.6, 10, 2.4, { fill: '#5B6165', r: 0.5, stroke: '#000000', sw: 0.2 }),
    )
  )
}

const mxF: Template = ({ w, h, model, lamps, param }) => {
  const ethercat = param<string>('network', 'tsn') === 'ethercat'
  const safety = param('safety', false)
  const named = model.ports
    .filter((p) => p.kind === 'ethernet')
    .flatMap((p) => Array.from({ length: p.count }, () => p.label))
  const ports = named.map((name, i) => name || `P${i + 1}`)
  return (
    railClip(w / 2 - 4, h - 0.9) +
    housing(0, 0, w, h, '#22262A', 1.6) +
    box(1.4, 1.4, w - 2.8, 10, { fill: '#3B4045', r: 1 }) +
    label(5, 8, model.name, { size: 4, color: INK, weight: 700, max: w * 0.52 }) +
    label(w - 5, 7.8, 'MELSEC MX', { size: 2.6, color: FAINT, anchor: 'end', weight: 600 }) +
    (safety ? box(1.4, 11.8, w - 2.8, 1.4, { fill: '#F2C200' }) : '') +
    recess(3, 15.4, 25, h - 20, '#0E1113') +
    ports
      .map(
        (name, i) =>
          rj45(7.6, 21 + i * 32, { link: lamps.link && (!ethercat || i > 0), w: 15.8, h: 13.4 }) +
          label(5.4, 38.6 + i * 32, name, { size: 2.4, color: INK, weight: 600 }) +
          label(10, 38.6 + i * 32, ethercat ? (i ? 'ETHERNET' : 'EtherCAT') : 'ETHERNET / TSN', {
            size: 1.9,
            color: FAINT,
            max: 16,
          }),
      )
      .join('') +
    box(31, 15.4, 24, 13, { fill: '#0E1113', r: 0.8 }) +
    each(6, (i) => {
      const lit = [lamps.power, lamps.run, lamps.error][i] ?? false
      return led(36 + (i % 3) * 7, 19.2 + Math.floor(i / 3) * 5.4, lit, i === 2 ? 'red' : 'green', { w: 3.6, h: 1.8 })
    }) +
    cover(31, 31.4, 24, 38, '#3B4045', 1) +
    cardSlot(33.4, 38.4, { w: 19.2, h: 3, name: 'SD' }) +
    usb(38.5, 47.6, 'c') +
    label(43, 54.6, 'USB', { size: 2, color: INK, anchor: 'middle' }) +
    slider(35, 61, 16, 3.2, lamps.run ? 0 : 0.5) +
    terminals(32.6, 75, 3, {
      pitch: 7,
      height: 8.4,
      type: 'plug',
      color: '#3B4045',
      names: ['24V', '0V', '⏚'],
      nameColor: INK,
    }) +
    // Sockets of the 16 inputs and 16 outputs.
    each(2, (i) => {
      const x = 59 + i * 15.4
      return (
        label(x + 6, 18.4, i ? 'OUT' : 'IN', { size: 2.3, color: INK, anchor: 'middle', weight: 600 }) +
        each(16, (k) =>
          led(x + 1.4 + (k % 8) * 1.32, 21 + Math.floor(k / 8) * 2.2, false, 'green', {
            r: 0.45,
            off: GREEN_LENS,
            io: [i ? 'out' : 'in', k],
          }),
        ) +
        pinSocket(x, 27.4, 12, h - 34, 20)
      )
    })
  )
}

/* ---- GOT: operator panels ---- */

interface Glass {
  x: number
  y: number
  w: number
  h: number
}

/** Visible picture in its true size. It sits a little high, because the lower edge is broader. */
function picture({ w, h, model }: Scene, lift = 0.1): Glass {
  const inches = model.screen?.inches ?? Math.hypot(w, h) / 32
  const ratio = (model.screen?.px_width ?? 4) / (model.screen?.px_height ?? 3)
  const full = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.92) / (full * ratio), (h * 0.84) / full)
  const g = { w: full * ratio * k, h: full * k }
  return { x: (w - g.w) / 2, y: ((h - g.h) / 2) * (1 - lift), ...g }
}
/** Small panels carry smaller print, lamps and flaps. */
const panelScale = ({ w }: Scene) => Math.max(0.68, Math.min(1.15, w / 270))

const show = (s: Scene, g: Glass, rim: number, edge: string, mono = false) =>
  box(g.x - rim, g.y - rim, g.w + 2 * rim, g.h + 2 * rim, { fill: edge, r: 1 }) +
  screen(g.x, g.y, g.w, g.h, s.lamps.power, { mono })

/** Rubber flap over the ports on the front. */
const portFlap = (x: number, y: number, w: number, h: number, fill: string, text = 'USB') =>
  box(x + 0.3, y + 0.5, w, h, { fill: '#000000', r: h * 0.22, opacity: 0.45 }) +
  box(x, y, w, h, { fill, r: h * 0.22, stroke: '#000000', sw: 0.3 }) +
  box(x + 0.5, y + 0.4, w - 1, 0.4, { fill: '#FFFFFF', opacity: 0.18, r: 0.2 }) +
  box(x + w - h * 0.42, y + h * 0.25, h * 0.18, h * 0.5, { fill: '#000000', r: 0.3, opacity: 0.5 }) +
  label(x + h * 0.32, y + h * 0.64, text, { size: h * 0.4, color: FAINT, max: w - h * 0.9 })

const powerLamp = (x: number, y: number, k: number, lamps: Lamps, color: keyof typeof LED) =>
  led(x, y, lamps.power, color, { r: 1.5 * k }) +
  label(x - 4 * k, y + 1.1 * k, 'POWER', { size: 3 * k, color: FAINT, anchor: 'end' })

/** Window of the sensor that notices a person in front of the panel. */
const humanSensor = (x: number, y: number, k: number) =>
  disc(x, y, 4.4 * k, { fill: '#0A0C0D', stroke: '#4B5257', sw: 0.5 * k }) +
  disc(x, y, 3 * k, { fill: '#2B1B20' }) +
  disc(x - 1 * k, y - 1 * k, 0.9 * k, { fill: '#FFFFFF', opacity: 0.22 })

const got1000: Template = (s) => {
  const { w, h, lamps, param } = s
  const series = param<string>('series', 'gt15')
  const mono = param('mono', false)
  const flap = param('front_usb', false)
  const g = picture(s)
  const k = panelScale(s)
  const step = 4.6 * k
  const below = g.y + g.h
  const cy = below + (h - below) * 0.56
  const fh = Math.min(9 * k, (h - below) * 0.44)
  const fw = (series === 'gt16' ? 34 : 24) * k
  const right = g.x + g.w
  return (
    // Dark grey frame that rises in one step towards the picture.
    housing(0, 0, w, h, '#43484C', 3) +
    box(step, step, w - 2 * step, h - 2 * step, { fill: '#2A2D30', r: 2.4, stroke: '#14171A', sw: 0.4 }) +
    line(step + 2, step + 0.5, w - step - 2, step + 0.5, '#FFFFFF', 0.4, 0.2) +
    show(s, g, 2.6 * k, '#121517', mono) +
    label(g.x, (g.y + step) / 2 + 1.2 * k, 'GOT1000', { size: 4.6 * k, color: '#C9CED1', weight: 700 }) +
    (flap ? portFlap(right - fw, cy - fh / 2, fw, fh, '#383D41') : '') +
    powerLamp(right - (flap ? fw + 5 * k : 2 * k), cy, k, lamps, 'green') +
    (series === 'gt16' && w > 300 ? humanSensor(g.x + 6 * k, cy, k) : '')
  )
}

const got2000: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const series = param<string>('series', 'gt27')
  const wide = param('wide', false)
  const mono = param('mono', false)
  const flap = param('front_usb', false)
  const g = picture(s, wide ? 0.2 : 0.12)
  const k = panelScale(s)
  const below = g.y + g.h
  const right = g.x + g.w
  // The wide types have a glossy band under the picture, the others an even frame.
  const band = wide && flap ? Math.min(h * 0.12, (h - below) * 0.72) : 0
  const cy = band ? h - 1.4 - band / 2 : below + (h - below) * 0.54
  const fh = Math.min(8.6 * k, band ? band * 0.62 : (h - below) * 0.4)
  const both = portCount(model, 'usb_a') > 1
  const fw = (both ? 44 : 24) * k
  const old = series === 'gt23'
  return (
    housing(0, 0, w, h, old ? '#26292C' : '#1A1C1E', wide ? 2.4 : 3) +
    (band
      ? box(1.4, h - 1.4 - band, w - 2.8, band, { fill: '#060708', r: 1.2 }) +
        line(1.4, h - 1.6 - band, w - 1.4, h - 1.6 - band, '#7D868B', 0.5 * k)
      : box(3.4 * k, 3.4 * k, w - 6.8 * k, h - 6.8 * k, { stroke: old ? '#4B5257' : '#3A4044', sw: 0.6 * k, r: 2 })) +
    show(s, g, (wide ? 1.6 : 2.4) * k, '#050607', mono) +
    label(g.x, g.y - (g.y - (band ? 0 : 3.4 * k)) * 0.36, 'GOT2000', {
      size: Math.min(4.6 * k, g.y * 0.4),
      color: '#D5DADD',
      weight: 700,
    }) +
    (flap ? portFlap(right - fw, cy - fh / 2, fw, fh, '#24282B') : '') +
    // The data sheet of the GT21 with 7 inch lists no power lamp.
    (series === 'gt21' ? '' : powerLamp(right - fw - 5 * k, cy, k, lamps, 'blue')) +
    (param('human_sensor', false) ? humanSensor(w / 2, cy, k) : '')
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
  const g = picture(s, 0.16)
  const k = panelScale(s)
  const below = g.y + g.h
  const right = g.x + g.w
  const cy = below + (h - below) * 0.55
  const fh = Math.min(8 * k, (h - below) * 0.42)
  const fw = 21 * k
  const a = Math.min(12 * k, (h - below) * 0.6)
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
        screen(g.x, g.y, g.w, g.h, lamps.power)
      : box(g.x - 5 * k, g.y - 5 * k, g.w + 10 * k, g.h + 10 * k, { stroke: '#4B5257', sw: 0.6 * k, r: 1.6 }) +
        box(g.x - 4.2 * k, g.y - 4.2 * k, g.w + 8.4 * k, g.h + 8.4 * k, { fill: '#050607', r: 1.2 }) +
        screen(g.x, g.y, g.w, g.h, lamps.power)) +
    label(g.x, g.y - (wide ? 0.34 * g.y : 7.4 * k), 'GOT3000', {
      size: Math.min(4.6 * k, g.y * 0.34),
      color: '#D5DADD',
      weight: 700,
    }) +
    tagMark(g.x, cy - a / 2, a) +
    portFlap(right - fw, cy - fh / 2, fw, fh, '#1E2123', 'USB-C') +
    powerLamp(right - fw - 5 * k, cy, k, lamps, 'green')
  )
}

const gotSimple: Template = (s) => {
  const { w, h, lamps, param } = s
  const flat = param<string>('series', 'gs21') === 'gs25'
  const g = picture(s, 0.06)
  const k = panelScale(s)
  const below = g.y + g.h
  const right = g.x + g.w
  const cy = below + (h - below) * 0.55
  return (
    housing(0, 0, w, h, flat ? '#1A1C1E' : '#222527', 4) +
    (flat
      ? line(1.4, h * 0.9, w - 1.4, h * 0.9, '#565E63', 0.5 * k)
      : // A bevel runs from the frame down to the picture.
        path(
          `M${(g.x - 8 * k).toFixed(2)} ${(g.y - 8 * k).toFixed(2)}h${(g.w + 16 * k).toFixed(2)}v${(g.h + 16 * k).toFixed(2)}h${(-g.w - 16 * k).toFixed(2)}Z`,
          { fill: '#101214', stroke: '#3F464B', sw: 0.5 * k },
        ) +
        path(
          `M${(g.x - 8 * k).toFixed(2)} ${(g.y + g.h + 8 * k).toFixed(2)}l${(6 * k).toFixed(2)} ${(-6 * k).toFixed(2)}h${(g.w + 4 * k).toFixed(2)}l${(6 * k).toFixed(2)} ${(6 * k).toFixed(2)}Z`,
          { fill: '#2E3337' },
        )) +
    show(s, g, 1.8 * k, '#050607') +
    label(g.x, flat ? g.y * 0.66 : (g.y - 8 * k) * 0.68, 'GOT SIMPLE', {
      size: Math.min(4.8 * k, g.y * 0.34),
      color: '#D5DADD',
      weight: 700,
    }) +
    powerLamp(right - 2 * k, flat ? h * 0.95 : cy + 5 * k, k, lamps, 'green')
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
