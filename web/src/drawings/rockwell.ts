import type { Model } from '../api/types.ts'
import {
  box,
  button,
  cardSlot,
  contact,
  cover,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  label,
  lcd,
  led,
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

const INK = '#E9ECEE'
const DIM = '#AAB1B6'
const PIT = '#17191B'
const RED = '#C2202B'
const PLUG_GREEN = '#3F8F5B'
const STICKER = '#EEF0F0'

type Lamp = ReturnType<typeof statusLed>

/** Lamps that mean something else here than the kit reads from their name. */
function lamp(name: string, on: Lamps): Lamp {
  // OK and MOD stay green in program mode; only PROC of the PLC-5 goes out.
  if (/^(OK|MOD)$/.test(name)) return [name, on.power || on.error, on.error ? 'red' : 'green']
  if (name === 'PROC') return [name, on.run || on.error, on.error ? 'red' : 'green']
  if (/^(ENET|DH|STAT)/.test(name)) return [name, on.link, 'green']
  if (name.startsWith('BAT')) return [name, false, 'yellow']
  if (name === 'MOD POWER') return [name, on.power, 'green']
  // Nobody tells the program about these.
  if (/^(SA POWER|XMIT|DCOMM|FAN|SFTY|FUSE)|X1$/.test(name)) return [name, false, name === 'FUSE' ? 'red' : 'green']
  // PC RUN and CPU FAULT of the SLC 5/01.
  const [, lit, color] = statusLed(name.replace(/^(PC|CPU) /, ''), on)
  return [name, lit, color]
}

interface LampStyle {
  size?: number
  color?: string
  /** For fronts whose lamps all have the same colour. */
  tone?: Lamp[2]
}

/** One lamp with its name on the right or on the left. */
function namedLamp(x: number, y: number, text: string, on: Lamps, max: number, s: LampStyle & { left?: boolean } = {}) {
  const [name, lit, color] = lamp(text, on)
  const size = s.size ?? 2
  return (
    led(x, y, lit, s.tone ?? color, { w: 2.2, h: 1.4, name }) +
    label(s.left ? x - 2 : x + 2, y + size * 0.36, name, {
      size,
      color: s.color ?? INK,
      anchor: s.left ? 'end' : 'start',
      max,
    })
  )
}

/** Named lamps, filled row by row; an empty name leaves its place free. */
const lampGrid = (
  x: number,
  y: number,
  cols: number,
  dx: number,
  dy: number,
  names: string[],
  on: Lamps,
  s: LampStyle = {},
) =>
  names
    .map((text, i) => text && namedLamp(x + (i % cols) * dx, y + Math.floor(i / cols) * dy, text, on, dx - 4, s))
    .join('')

/** Key in its lock, upright or turned. */
const keyLock = (cx: number, cy: number, r: number, turn = 0) =>
  part(
    'switch',
    disc(cx, cy, r + 1.1, { fill: '#0D0F11' }) +
      disc(cx, cy, r, { fill: '#B7BDC1', stroke: '#000000', sw: 0.25 }) +
      disc(cx, cy, r * 0.66, { fill: '#8D959A', stroke: '#000000', sw: 0.15 }) +
      group(cx, cy, box(-r * 0.11, -r * 0.5, r * 0.22, r, { fill: '#15181A', r: 0.2 }), turn),
  )

/**
 * Key switch of the processors. The program does not read the position of the
 * key, so it always stands in the middle.
 */
const keySwitch = (cx: number, cy: number, r = 4.2, size = 2) =>
  keyLock(cx, cy, r) +
  label(cx, cy - r - 2, 'REM', { size, color: INK, anchor: 'middle' }) +
  label(cx - r - 1.8, cy - r * 0.35, 'RUN', { size, color: INK, anchor: 'end' }) +
  label(cx + r + 1.8, cy - r * 0.35, 'PROG', { size, color: INK })

/** Small button that is pressed with a tool. */
const pinhole = (cx: number, cy: number, r = 1.1) =>
  part('button', disc(cx, cy, r, { fill: '#050607', stroke: '#8D959A', sw: 0.3 }))

/** Three-position mode slide of the CompactLogix. */
const modeSlide = (x: number, y: number, h = 11, size = 2) =>
  slider(x, y, 3.8, h, 0.5) +
  ['RUN', 'REM', 'PROG'].map((t, i) => label(x + 5.2, y + h * (0.2 + i * 0.3) + 0.7, t, { size, color: INK })).join('')

/** A socket that lies on its side on the device; `h` is its height before it is turned. */
const upright = (x: number, y: number, h: number, art: string) => group(x + h, y, art, 90)

/**
 * Round 8-pin socket, seen from the front. Its contacts are counted only where a manual shows which one
 * is where (`known`).
 */
const miniDin = (cx: number, cy: number, r = 5.4, known = false, turn = 0) =>
  part(
    'serial',
    group(
      cx,
      cy,
      disc(0, 0, r + 1, { fill: '#101214' }) +
        disc(0, 0, r, { fill: '#2B2F32', stroke: '#9AA2A7', sw: r * 0.14 }) +
        box(-r * 0.2, -r * 0.76, r * 0.4, r * 0.3, { fill: '#0B0D0E' }) +
        (
          [
            [-0.3, -0.42],
            [0.3, -0.42],
            [-0.5, 0.02],
            [0, 0.02],
            [0.5, 0.02],
            [-0.42, 0.46],
            [0, 0.46],
            [0.42, 0.46],
          ] as const
        )
          .map(([x, y], i) => {
            const pin = disc(x * r, y * r, r * 0.1, { fill: '#C9B26A' })
            return known ? contact(i, pin) : pin
          })
          .join(''),
      turn,
    ),
  )

/** Four-character display of the Logix controllers. */
function charDisplay(x: number, y: number, w: number, h: number, on: Lamps) {
  const text = !on.power ? '' : on.error ? 'FLT ' : on.run ? 'RUN ' : on.stop ? 'PROG' : ''
  const cell = w / 4
  return (
    recess(x - 0.8, y - 0.8, w + 1.6, h + 1.6, '#050607', 0.6) +
    each(
      4,
      (i) =>
        box(x + i * cell + 0.35, y + 0.4, cell - 0.7, h - 0.8, { fill: '#121A15', r: 0.3 }) +
        label(x + (i + 0.5) * cell, y + h * 0.8, (text[i] ?? '').trim(), {
          size: Math.min(h * 0.86, cell * 1.3),
          color: on.error ? '#FF6A55' : '#4BE36C',
          anchor: 'middle',
          mono: true,
          weight: 700,
        }),
    )
  )
}

/** Ribbed plastic tab that locks a module in its chassis. */
const grip = (x: number, y: number, w: number, h: number, fill = '#24272A') =>
  box(x, y, w, h, { fill, r: 0.6, stroke: '#000000', sw: 0.2 }) +
  each(3, (i) => line(x + 1, y + (h * (i + 1)) / 4, x + w - 1, y + (h * (i + 1)) / 4, '#FFFFFF', 0.25, 0.25))

/** White label with the order code and room for the MAC address. */
const sticker = (x: number, y: number, w: number, h: number, code: string | null = '') =>
  box(x, y, w, h, { fill: STICKER, r: 0.4 }) +
  label(x + 1, y + h * 0.34, code ?? '', { size: Math.min(2.2, h * 0.3), color: '#23282B', weight: 600, max: w - 2 }) +
  label(x + 1, y + h * 0.66, 'MAC ID', { size: Math.min(1.7, h * 0.22), color: '#4A5257' }) +
  box(x + 1, y + h * 0.76, w - 2, h * 0.12, { fill: '#5B6368', opacity: 0.7 })

const cursorPad = (cx: number, cy: number, k: number, fill: string, ink = INK) =>
  button(cx - k / 2, cy - k * 1.35, k, k * 0.85, fill, '▴', ink) +
  button(cx - k / 2, cy + k * 0.5, k, k * 0.85, fill, '▾', ink) +
  button(cx - k * 1.6, cy - k * 0.425, k, k * 0.85, fill, '◂', ink) +
  button(cx + k * 0.6, cy - k * 0.425, k, k * 0.85, fill, '▸', ink)

const mode = (on: Lamps) => (on.error ? 'FAULT' : on.run ? 'RUN' : on.stop ? 'PROGRAM' : '')

/* ---------------------------------------------------------------- PLC-5 */

const plc5: Template = ({ w, h, model, lamps, param }) => {
  const net = portCount(model, 'ethernet') > 0
  // The 5/20 has one column of plugs; the bigger ones have a block for each channel.
  const wide = !/L[12]\d/.test(model.order_code ?? '')
  const two = param<string[]>('dh_channels', []).includes('2A')
  const small = (x: number, y: number, text: string) =>
    label(x, y, text, { size: 1.9, color: INK, anchor: 'middle', weight: 600 })
  const plug = (x: number, y: number, name: string) =>
    upright(x, y, 8, terminals(0, 0, 3, { pitch: 5, height: 8, color: PLUG_GREEN })) +
    label(x - 0.9, y + 7.5, name, { size: 1.9, color: INK, anchor: 'middle', rotate: -90, weight: 600 })
  /** The two lamps of a DH+ channel and the round socket that lies parallel to its plug A. */
  const dh = (x: number, y: number, n: number) =>
    each(2, (i) => {
      const name = 'AB'[i]!
      return (
        led(x - 2.4 + i * 4.8, y, false, 'green', { r: 0.9, name: n + name }) + small(x - 2.4 + i * 4.8, y - 1.8, name)
      )
    })
  const block = (y: number, n: number) =>
    recess(1.5, y, 16, 84, PIT, 0.6) +
    dh(9.5, y + 6, n) +
    miniDin(9.5, y + 17.5, 5, false, 90) +
    plug(6.4, y + 33, `${n}A`) +
    plug(6.4, y + 54, `${n}B`) +
    small(9.5, y + 80, `CH ${n}`)
  const memory = (y: number, y2: number) =>
    part(
      'connector',
      cover(18.6, y, 11.4, y2 - y, '#35383C', 0.6) +
        label(25.1, (y + y2) / 2, 'MEMORY MODULE', { size: 2, color: DIM, anchor: 'middle', rotate: -90 }),
    )
  /** White label for the day, month and year of the battery. */
  const battery = (x: number, y: number, bw: number, bh: number) =>
    box(x, y, bw, bh, { fill: STICKER, r: 0.4, stroke: '#000000', sw: 0.2 }) +
    ['BATTERY', 'INSTALLED']
      .map((t, i) =>
        label(x + bw / 2, y + bh - 8.2 + i * 1.9, t, { size: 1.7, color: '#23282B', anchor: 'middle', weight: 600 }),
      )
      .join('') +
    ['D', 'M', 'Y']
      .map((t, i) => {
        const cell = (bw - 1.6) / 3
        return (
          box(x + 0.8 + i * cell, y + bh - 5.4, cell, 4.6, { stroke: '#4A5257', sw: 0.2 }) +
          label(x + 0.8 + (i + 0.5) * cell, y + bh - 3.6, t, { size: 1.7, color: '#4A5257', anchor: 'middle' })
        )
      })
      .join('')
  // Only on the 5/20 the longer row of contacts is on the right.
  const serial = (x: number, y: number) =>
    dsub(x, y, 25, { vertical: wide || net ? 'left' : true, length: 53 }) +
    small(x + 6.2, wide ? y + 56 : y - 1.4, 'CH 0')
  const transceiver = (x: number, y: number) =>
    dsub(x, y, 15, { vertical: true, length: 39 }) + small(x + 6.2, y - 1.4, 'CH 2')
  const foot = wide || net ? 288 : 284
  // The lower half of the 5/20E sits lower, to make room for channel 2.
  const low = net ? 10 : 0
  return (
    housing(0, 0, w, h, '#2B2D30', 0.6) +
    // Cap over the card guide, with the lever that pulls the module out.
    box(1.2, 1.2, w - 2.4, 47.4, { fill: '#2F4E7E', r: 0.5 }) +
    grip(22.4, -2.4, 8, 41, '#3A3E42') +
    (net
      ? disc(12.6, 33, 4.6, { fill: '#17191B', stroke: '#9AA2A7', sw: 0.5 }) +
        box(9.6, 32.4, 6, 1.2, { fill: '#8D959A', r: 0.2 })
      : '') +
    param<string[]>('leds', [])
      .map((text, i) => {
        const [name, lit, color] = lamp(text, lamps)
        const y = 58.8 + i * 12.9
        return led(26.9, y, lit, color, { r: 1.5, name }) + small(26, y - 3.2, name)
      })
      .join('') +
    // The positions of the key stand at its left, each with a line to it.
    path('M7.4 67.3h6.4M4.6 75h1.6M6.4 82.7h7.4', { stroke: INK, sw: 0.25 }) +
    keyLock(13.8, 75, 6.6, -90) +
    small(4, 68, 'PROG') +
    ['R', 'E', 'M'].map((t, i) => small(2.9, 73.5 + i * 2.2, t)).join('') +
    small(3.6, 83.4, 'RUN') +
    (net
      ? ['STAT', 'XMIT']
          .map((text, i) => {
            const [name, lit, color] = lamp(text, lamps)
            return led(5.4 + i * 5.4, 93, lit, color, { r: 0.9, name }) + small(5.4 + i * 5.4, 97, name)
          })
          .join('') + label(13.4, 93.7, 'ENET', { size: 1.9, color: INK, weight: 600 })
      : '') +
    (wide
      ? (net ? transceiver(3.2, 116) : two ? block(97, 2) : '') +
        serial(17.6, 118) +
        block(183.6, 1) +
        memory(184, 268) +
        part('battery', battery(2, 271.6, 21, 11.6)) +
        screw(27.4, 277.6, 1.8)
      : (net ? transceiver(1.6, 109) : '') +
        memory(104, 172) +
        screw(24.3, 178, 1.8) +
        part('battery', cover(16.6, 182, 13.6, 64, '#35383C', 1) + battery(17.6, 200, 11.6, 23)) +
        serial(1.6, 153 + low) +
        dh(7.2, 231.4 + low, 1) +
        miniDin(7.2, 243.4 + low, 5, false, 90) +
        recess(1.5, 252 + low, w - 3, 24, PIT, 0.6) +
        plug(4.8, 256.5 + low, '1A') +
        plug(18.4, 256.5 + low, '1B')) +
    label(w / 2, foot + 4, model.name, { size: 4, color: '#FFFFFF', anchor: 'middle', weight: 700, max: w - 5 }) +
    label(w / 2, foot + 7.4, 'PROGRAMMABLE CONTROLLER', { size: 1.9, color: DIM, anchor: 'middle', max: w - 4 })
  )
}

/* -------------------------------------------------------------- SLC 500 */

/** Eight-pole socket without lamps, for DH-485. It lies on its side, with the latch on the left. */
const jack = (x: number, y: number) =>
  part(
    'serial',
    upright(
      x,
      y,
      12.4,
      box(0, 0, 15.4, 12.4, { fill: '#0B0D0E', r: 0.5, stroke: '#8D959A', sw: 0.4 }) +
        path('M2 1.6h11.4v6.6h-3v2.4h-5.4v-2.4h-3z', { fill: '#25292C' }) +
        each(8, (i) => contact(i, box(3.2 + i * 1.22, 1.6, 0.56, 2.4, { fill: '#C9A24A' }))),
    ),
  )

const slc500: Template = ({ w, h, model, lamps, param }) => {
  const kind = param<string>('channel1', 'dh485')
  const leds = param<string[]>('leds', [])
  // The 5/01 and 5/02 have neither key switch nor channel 0, only DH-485 and the battery behind the door.
  const early = !portCount(model, 'rs232')
  const note = (x: number, y: number, text: string) =>
    label(x, y, text, { size: 2, color: INK, anchor: 'middle', rotate: -90 })
  const shell =
    grip(w / 2 - 8, -1.8, 16, 4.6, '#6A6F73') +
    grip(w / 2 - 8, h - 2.8, 16, 4.6, '#6A6F73') +
    housing(0, 0, w, h, '#5C6165', 1) +
    box(1.8, 5, w - 3.6, h - 10, { fill: '#33373A', r: 0.8 }) +
    box(1.8, 5, w - 3.6, 7.4, { fill: '#C8CCCE', r: 0.8 }) +
    label(w / 2, 10, `${model.name.replace(/ \(.*/, '')} CPU`, {
      size: 3.3,
      color: '#1F2427',
      anchor: 'middle',
      weight: 700,
      max: w - 7,
    })
  if (early) {
    const [run = '', flt = '', batt = '', force = '', comm] = leds
    const bay = comm ? 41 : 35.5
    return (
      shell +
      recess(3, 13.8, w - 6, bay - 16, PIT, 0.5) +
      [run, flt, force, batt]
        .map((n, i) => namedLamp(5.6, 17.4 + i * 4.8, n, lamps, comm && !i ? 9 : 24, { size: 2.2, tone: 'red' }))
        .join('') +
      (comm ? namedLamp(19.6, 17.4, comm, lamps, 10, { size: 2.2, tone: 'red' }) : '') +
      // Shown with the door open: the battery with its plug and the socket for DH-485.
      recess(3, bay, w - 6, h - bay - 7, '#24282B', 0.6) +
      [`M9.6 82C10 66 20 72 27.2 65.6`, `M9.6 106C22 110 20 88 14 78S20 62 27.2 69.4`]
        .map((d, i) => path(d, { stroke: i ? '#1B1E20' : '#A23A3A', sw: 0.7 }))
        .join('') +
      box(24.8, 62.4, 4.6, 10.4, { fill: '#E3E6E6', r: 0.5, stroke: '#000000', sw: 0.2 }) +
      each(2, (i) => disc(27.2, 65.6 + i * 3.8, 0.8, { fill: '#2B3237' })) +
      part(
        'battery',
        box(6.6, 82.4, 6, 23.2, { fill: '#8D959A', r: 0.8 }) +
          box(4.6, 84, 10, 20, { fill: '#C8CCCE', r: 1, stroke: '#000000', sw: 0.2 }) +
          label(10.3, 94, 'BATTERY', { size: 2, color: '#23282B', anchor: 'middle', rotate: -90 }) +
          each(4, (i) =>
            box(3.8 + (i % 2) * 8.4, 85 + Math.floor(i / 2) * 14.4, 3.2, 3.6, { fill: '#F1F3F2', r: 0.3 }),
          ),
      ) +
      jack(18, 111) +
      note(16.6, 119, 'DH-485')
    )
  }
  const [run = '', flt = '', batt = '', force = '', first = '', second = ''] = leds
  const line2 = kind === 'dh_plus' ? 108 : kind === 'ethernet' ? 107 : 98
  const pointer = (x: number, x2: number) => path(`M${x} 34.6V38.4L${x2} 44.6`, { stroke: INK, sw: 0.3 })
  return (
    shell +
    recess(3, 13.8, w - 6, 15.4, PIT, 0.5) +
    [run, flt, batt].map((n, i) => namedLamp(14.4, 17 + i * 4.6, n, lamps, 9, { size: 2.2, left: true })).join('') +
    [force, first, second].map((n, i) => namedLamp(19.6, 17 + i * 4.6, n, lamps, 10.4, { size: 2.2 })).join('') +
    ['RUN', 'REM', 'PROG']
      .map((t, i) => label(8.6 + i * 8.9, 33.6, t, { size: 2, color: INK, anchor: 'middle' }))
      .join('') +
    pointer(8.6, 14.2) +
    pointer(17.5, 17.5) +
    pointer(26.4, 20.8) +
    keyLock(17.5, 49.4, 5) +
    recess(3, 60, w - 6, h - 67, '#24282B', 0.6) +
    (kind === 'ethernet'
      ? upright(11.4, 73, 13, rj45(0, 0, { link: lamps.link, w: 16, h: 13 })) + note(8.4, 81, 'CH 1  ENET')
      : kind === 'dh_plus'
        ? upright(11.4, 64.6, 10, terminals(0, 0, 3, { pitch: 6, height: 10, color: PLUG_GREEN, type: 'plug' })) +
          miniDin(17.5, 94.4, 5) +
          note(8.4, 80, 'CH 1  DH+')
        : jack(11.4, 71) + note(8.4, 78.6, 'CH 1  DH485')) +
    dsub(11.4, line2, 9, { vertical: true, male: true, length: 31 }) +
    note(8.4, line2 + 15.6, 'CH 0  RS232')
  )
}

/* ----------------------------------------------------------- MicroLogix */

/**
 * Terminal names from a short text: `I4-7` stands for four inputs, `O3` for one output, `V2` for the
 * supply of an output group and `_` for a space inside a name.
 */
const strip = (text: string, input: string, output: string, s: { digits?: number; supply?: string } = {}) =>
  text.split(' ').flatMap((t) => {
    const [, kind, from, to] = /^([IO])(\d+)(?:-(\d+))?$/.exec(t) ?? []
    if (!kind) return t ? [t.replace(/^V(?=\d?$)/, s.supply ?? 'VAC/DC').replaceAll('_', ' ')] : []
    const first = Number(from)
    return Array.from(
      { length: Number(to ?? from) - first + 1 },
      (_, i) => (kind === 'I' ? input : output) + String(first + i).padStart(s.digits ?? 1, '0'),
    )
  })

/**
 * Upper and lower terminals of a MicroLogix, in the order of the maker's terminal layouts: 24 V for sensors,
 * inputs and analog inputs above; supply, outputs and analog outputs below.
 */
function micrologixTerminals(series: string, code: string, points: number): [string[][], string[][]] {
  const dc = /B[WBX]B|DWD/.test(code)
  const fet = /B[BX]B/.test(code)
  // Only BWA types feed the sensors.
  const feed = /BWA/.test(code)
  const free = 'NOT_USED NOT_USED'
  const big = points > 24
  const com = /AW/.test(code) ? 'AC_COM' : 'DC_COM'
  const lines = (upper: string[], lower: string[], input: string, output: string, supply: string) =>
    [upper, lower].map((line) =>
      line.map((text) => strip(text, input, output, { supply })).filter((names) => names.length),
    ) as [string[][], string[][]]

  if (series === '1000') {
    const ins = { 10: `4-5 ${free} ${free}`, 16: '4-9', 20: '4-11', 32: '4-19' }[points]
    const outs = fet
      ? `V O0 V O1 DC24V+ O2-${big ? 11 : 5} DC24V- NOT_USED`
      : points === 10
        ? `V O0 V O1 V O2 V O3 ${free} NOT_USED`
        : points === 16
          ? 'V O0 V O1 V O2 V O3 V O4-5'
          : `V O0 V O1 V O2-3 V O4-7 ${big ? 'V O8-11' : 'NOT_USED'}`
    const analog = points === 20
    return lines(
      [
        feed ? '+24V 24V-' : '',
        `${feed ? '' : `${free} `}${com} I0-3 ${com} I${ins}`,
        analog ? 'IA_SHD IA/0_V(+) IA/1_V(+) IA_(-) IA_SHD IA/2_I(+) IA/3_I(+) IA_(-)' : '',
      ],
      [dc ? '+24V 24V- ⏚' : 'L1 L2/N ⏚', outs, analog ? 'OA_SHD OA/0_V(+) OA/0_I(+) OA_(-)' : ''],
      'I/',
      'O/',
      'VAC/VDC',
    )
  }
  if (series === '1100')
    return lines(
      [feed ? '+24V -' : '', `${feed ? '' : `${free} `}${com} I0-3 ${com} I4-9`, 'IA_COM IV1(+) IV2(+)'],
      [
        dc ? `${code.endsWith('DWD') ? '+12/24V' : '+24V'} - ⏚` : 'L1 L2/N ⏚',
        `NOT_USED V O0 V O1 ${fet ? `${free} DC24V+ O2-5 DC24V-` : 'V O2 V O3 V O4 V O5'} NOT_USED`,
      ],
      'I/',
      'O/',
      'VAC/VDC',
    )
  if (series === '1200') {
    const outs = fet
      ? big
        ? 'V0 O0 V1 O1 VDC_2 O2-9 COM_2 V3 O10-11 V4 O12-15'
        : 'V0 O0 V1 O1 VDC_2 O2-6 COM_2 V3 O7-9'
      : `V0 O0 V1 O1 V2 O2-3 V3 ${big ? 'O4-7 V4 O8-11 V5 O12-15' : 'O4-5 V4 O6-9'}`
    return lines(
      [feed ? '24_COM +24_VDC' : '', `${feed ? '' : 'NC NC '}COM_0 I0-3 COM_1 I4-7 ${big ? 'COM_2 I8-23' : 'I8-13'}`],
      [dc ? '+24_VDC ⏚ VDC_NEUT' : 'VAC_L1 ⏚ VAC_NEUT', outs],
      'IN ',
      'OUT ',
      'VAC DC ',
    )
  }
  if (series === '1400')
    return lines(
      [
        feed ? '+24_V_COM +24_V_DC' : '',
        'COM_0 I0-3 COM_1 I4-7 COM_2 I8-11 COM_3 I12-19',
        'COM_ANA IV0(+) IV1(+) IV2(+) IV3(+)',
      ],
      [
        dc ? 'VDC_+24 ⏚ VDC_NEUT' : 'VAC_L1 ⏚ VAC_L2/N',
        fet ? 'V0 O0 V1 O1 VDC2 O2-7 COM_2 V3 O8 V4 O9 V5 O10-11' : 'V0 O0 V1 O1 V2 O2 V3 O3 V4 O4-5 V5 O6-7 V6 O8-11',
        'COM_ANA OV0 OV1',
      ],
      'IN',
      'OUT',
      'VAC DC',
    )
  return lines(
    [feed ? '+24V COM' : '', `${feed ? '' : `${free} `}${com}_0 I0-3 ${com}_1 I4-7 ${com}_2 I8-${fet ? 15 : 11}`],
    [
      dc ? '+24V COM ⏚' : 'L1 L2 ⏚',
      fet ? 'V0 O0 V1 O1 VDC_2 O2-7 VDC_COM_2 V3 O8-9 V4 O10-11' : 'V0 O0 V1 O1 V2 O2 V3 O3 V4 O4-7 V5 O8-11',
    ],
    'I/',
    'O/',
    'VAC VDC ',
  )
}

const LIGHT = '#D3D7D8'
const PALE = '#E3E6E6'
const PRINT = '#3B4348'
const FAINT = '#6C757A'

/** Terminals of a strip, each group as a part of its own; its contacts are counted line by line. */
function groupsOf(groups: string[][], line: (i: number) => 0 | 1, draw: (name: string, i: number) => string) {
  let at = 0
  return groups
    .map((names) => {
      const first = at
      at += names.length
      const next: [number, number] = [0, names.filter((_, k) => line(first + k) === 0).length]
      return part('terminals', names.map((t, k) => contact(next[line(first + k)]++, draw(t, first + k))).join(''))
    })
    .join('')
}

/** Terminal row under a clear cover: screws in two staggered lines, from line `first` on, and the names inside. */
function clearCover(
  x: number,
  y: number,
  w: number,
  h: number,
  groups: string[][],
  up: boolean,
  first: 0 | 1,
  dark = false,
) {
  const pitch = (w - 6) / groups.flat().length
  const rows = up ? ([y + 2.8, y + h - 5] as const) : ([y + 5, y + h - 2.8] as const)
  const r = Math.min(1.7, pitch * 0.42)
  const line2 = (i: number) => ((i + first) % 2) as 0 | 1
  return (
    box(x, y, w, h, { fill: dark ? '#23282B' : '#AEB9BF', r: 0.8, stroke: '#7F8A90', sw: 0.3 }) +
    groupsOf(groups, line2, (t, i) => {
      const cx = x + 3 + (i + 0.5) * pitch
      const cy = rows[line2(i)]
      return (
        disc(cx, cy, r, { fill: '#E9ECEC', stroke: '#626B70', sw: 0.2 }) +
        line(cx - r * 0.6, cy, cx + r * 0.6, cy, '#50585D', 0.3) +
        label(cx, up ? cy + r + 1.9 : cy - r - 0.6, t, {
          size: Math.min(1.7, pitch * 0.42),
          color: dark ? INK : PRINT,
          anchor: 'middle',
          max: pitch * 1.85,
        })
      )
    }) +
    box(x + 0.6, y + 0.6, w - 1.2, h * 0.3, { fill: '#FFFFFF', r: 0.5, opacity: 0.16 })
  )
}

/** Finger-safe terminal band: wire openings and names on the light body. */
function slotBand(y: number, w: number, groups: string[][], up: boolean) {
  const pitch = (w - 12) / groups.flat().length
  const cx = (i: number) => 6 + (i + 0.5) * pitch
  return groupsOf(
    groups,
    () => 0,
    (t, i) =>
      each(2, (k) =>
        box(cx(i) - pitch * 0.3, y + (up ? 0 : 3.6) + k * 4, pitch * 0.6, 2.6, { fill: '#33393D', r: 0.5 }),
      ) +
      label(cx(i), up ? y + 10 : y + 2, t, {
        size: Math.min(1.7, pitch * 0.4),
        color: PRINT,
        anchor: 'middle',
        max: pitch * 0.9,
      }),
  )
}

/** Rows of input or output lamps without numbers, with their name at the end. */
const dots = (x: number, y: number, pitch: number, per: number, count: number, side: 'in' | 'out') =>
  each(count, (i) =>
    led(x + (i % per) * pitch, y + Math.floor(i / per) * 3.3, false, 'yellow', {
      w: 1.9,
      h: 1.3,
      off: '#4A5257',
      io: [side, i],
    }),
  ) +
  label(x + Math.min(per, count) * pitch + 0.4, y + 0.7, side.toUpperCase(), { size: 1.8, color: PRINT, weight: 600 })

/** Trim potentiometers 0 and 1, one below the other. The manuals describe both together, so they are one part. */
const trims = (x: number, y: number, dy: number, r: number, ink: string) =>
  part(
    'switch',
    each(
      2,
      (i) =>
        disc(x, y + i * dy, r, { fill: '#1B2024' }) +
        disc(x, y + i * dy, r * 0.86, { fill: '#C9CED1', stroke: '#000000', sw: 0.2 }) +
        group(x, y + i * dy, box(-r * 0.12, -r * 0.8, r * 0.24, r * 1.6, { fill: '#2B3237', r: 0.15 }), i ? 50 : -30),
    ),
  ) + each(2, (i) => label(x + r + 1.8, y + i * dy + 0.7, String(i), { size: 1.9, color: ink }))

/** Diamond pad with four arrows, ESC and OK beside it. */
const diamondPad = (cx: number, cy: number, r: number) =>
  path(`M${cx} ${cy - r}L${cx + r} ${cy}L${cx} ${cy + r}L${cx - r} ${cy}z`, {
    fill: '#5E676C',
    stroke: '#33393D',
    sw: 0.4,
  }) +
  (['▴', '▸', '▾', '◂'] as const)
    .map((t, i) => {
      const a = (i * Math.PI) / 2
      return label(cx + Math.sin(a) * r * 0.55, cy - Math.cos(a) * r * 0.55 + r * 0.14, t, {
        size: r * 0.4,
        color: INK,
        anchor: 'middle',
      })
    })
    .join('')

/** Connector for expansion modules at the right end, under its lid. */
const busConnector = (x: number, y: number, w: number, h: number) =>
  recess(x, y, w, h, '#8C969B', 0.6) + cover(x + w * 0.24, y + 2, w * 0.5, h - 4, '#3A4045', 0.5)

/** MicroLogix 1500 as in the figures of its manual: with the doors of the mode switch, the processor and channel 0 open. */
function micrologix1500(s: Scene, di: number, dq: number, upper: string[][], lower: string[][]) {
  const { w, h, model, lamps, param } = s
  const names = param<string[]>('leds', [])
  const grid = (x: number, y: number, per: number, count: number, side: 'in' | 'out') =>
    each(count, (i) =>
      led(x + (i % per) * 5.6, y + Math.floor(i / per) * 3.9, false, 'yellow', {
        w: 2.3,
        h: 1.5,
        off: '#4A5257',
        io: [side, i],
      }),
    )
  return (
    housing(0, 0, w, h, LIGHT, 2) +
    box(1, h - 9, w - 2, 8, { fill: '#23282B', r: 1 }) +
    clearCover(10, 3, w * 0.72, 17, upper, true, 0) +
    clearCover(10, h - 31, w * 0.72, 19, lower, false, 1, true) +
    cover(3, 23, 20, 81, PALE, 1) +
    recess(4.2, 45, 17.6, 38, '#5B6468', 0.8) +
    label(13, 50, 'REM', { size: 1.9, color: INK, anchor: 'middle' }) +
    label(5, 52.6, 'RUN', { size: 1.9, color: INK }) +
    label(21, 52.6, 'PROG', { size: 1.9, color: INK, anchor: 'end' }) +
    slider(9.6, 53.6, 6.8, 3, 0.5) +
    line(5.4, 59.6, 20.6, 59.6, INK, 0.2) +
    trims(13, 65, 11, 2.6, INK) +
    // The processor: battery with its connector, place for a second battery, memory module.
    recess(24.4, 23, 76, 81, '#5B6468', 1) +
    part(
      'battery',
      cover(29, 62, 21, 34, '#3A4045', 2) + label(39.5, 80, 'BATTERY', { size: 1.9, color: INK, anchor: 'middle' }),
    ) +
    part(
      'battery',
      recess(33, 31, 36, 17, '#434B4F', 0.8) +
        label(51, 40.3, 'BATTERY 2', { size: 1.9, color: INK, anchor: 'middle' }),
    ) +
    recess(52, 62, 9, 34, '#434B4F', 0.6) +
    box(55, 67, 3, 24, { fill: '#15191C', r: 0.4 }) +
    cover(67, 54, 29, 42, '#7C868B', 1.4) +
    label(81.5, 76, 'MEMORY', { size: 1.9, color: INK, anchor: 'middle' }) +
    cover(101, 23, 21.4, 81, PALE, 1) +
    label(111.7, 31, 'MicroLogix', { size: 3.2, color: PRINT, anchor: 'middle', weight: 600, max: 18.6 }) +
    label(111.7, 36, '1500', { size: 3.2, color: PRINT, anchor: 'middle', weight: 600 }) +
    label(111.7, 40.4, model.order_code ?? '', { size: 2, color: FAINT, anchor: 'middle', max: 18.6 }) +
    path('M123.6 23H160V80H135.6V104H123.6z', { fill: PALE, stroke: '#9AA3A8', sw: 0.3 }) +
    label(141.2, 34.4, 'INPUTS', { size: 2.2, color: PRINT, anchor: 'middle' }) +
    grid(132.8, 37.4, 4, di, 'in') +
    label(141.3, 58.6, 'OUT', { size: 2.2, color: PRINT, anchor: 'middle' }) +
    grid(135.7, 61.4, 3, dq, 'out') +
    // The names of these lamps stand on the processor beside them.
    names
      .map((text, i) => {
        const [name, lit, color] = lamp(text, lamps)
        const y = 57.6 + i * 3.9
        return (
          led(129.2, y, lit, color, { w: 3.2, h: 2, name }) +
          label(121.4, y + 0.7, name, { size: 1.9, color: PRINT, anchor: 'end' })
        )
      })
      .join('') +
    recess(138, 82, 23.4, 23.4, '#8C969B', 0.8) +
    miniDin(149.7, 91.6, 5.6, true) +
    label(149.7, 102.6, 'CH 0', { size: 2, color: PRINT, anchor: 'middle' })
  )
}

const micrologix: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const series = param<string>('series', '1000')
  const points = param<number>('points', 16)
  const half = { 16: [10, 6], 32: [20, 12], 40: [24, 16] }[points] ?? (series === '1500' ? [12, 12] : [14, 10])
  const di = model.digital_inputs ?? half[0]!
  const dq = model.digital_outputs ?? half[1]!
  const [ai] = param<number[]>('analog', [0, 0])
  const code = model.order_code ?? ''
  const [upper, lower] = micrologixTerminals(series, code, points)
  if (series === '1500') return micrologix1500(s, di, dq, upper, lower)

  const leds = param<string[]>('leds', [])
  const status = (x: number, y: number, dy: number, size = 2) =>
    lampGrid(x, y, 1, 19, dy, leds, lamps, { size, color: PRINT })
  const base = railClip(w * 0.2, -1.4) + railClip(w * 0.75, -1.4) + housing(0, 0, w, h, LIGHT, 1.8)

  if (series === '1000') {
    const end = 24 + Math.min(10, di) * 3.2 + 6
    return (
      base +
      slotBand(2.4, w, upper, true) +
      slotBand(h - 13.4, w, lower, false) +
      box(4, 15.6, w - 8, h - 31.2, { fill: PALE, r: 1.2, stroke: '#A4ACB0', sw: 0.35 }) +
      cover(5.6, 17.4, 14.6, h - 34.8, LIGHT, 0.8) +
      miniDin(12.9, 37, 5, true) +
      label(12.9, 45.4, 'COMM', { size: 1.8, color: PRINT, anchor: 'middle' }) +
      dots(25, 21, 3.2, 10, di, 'in') +
      status(25, 30, 4.6) +
      dots(25, 51, 3.2, 10, dq, 'out') +
      each(2, (i) => line(end + 8 + i * 2.4, 19, end + i * 2.4, 60, '#7D878C', 0.4)) +
      label(w - 7, 42, 'MicroLogix 1000', { size: 4, color: PRINT, anchor: 'end', weight: 600, max: w - end - 18 }) +
      (ai ? label(w - 7, 47, 'ANALOG', { size: 2.6, color: '#3E68A8', anchor: 'end' }) : '') +
      label(w - 7, 58, code, { size: 2.3, color: FAINT, anchor: 'end' })
    )
  }

  if (series === '1200') {
    const cw = w * 0.72
    // The programming port of the types with an R at the end sits on the left side of the body.
    return (
      base +
      clearCover(6, 2, cw, 16, upper, true, 1) +
      clearCover(6, h - 19, cw, 17, lower, false, 0) +
      box(3, 20, w - 6, h - 41, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
      label(5, 25.6, 'MicroLogix 1200', { size: 3.4, color: PRINT, weight: 600 }) +
      label(w - 5, 67, code, { size: 2.3, color: FAINT, anchor: 'end' }) +
      cover(4.4, 28.4, 45, 18.6, LIGHT, 0.8) +
      label(6.4, 32.6, '▹', { size: 3, color: PRINT }) +
      recess(4.4, 48.6, 29.6, 18.6, '#AEB7BB', 0.8) +
      miniDin(11.2, 56.6, 5, true) +
      label(11.2, 65.6, 'CH 0', { size: 1.8, color: PRINT, anchor: 'middle' }) +
      trims(24.4, 51.8, 6, 2.2, PRINT) +
      part('button', disc(24.4, 63.6, 1.5, { fill: '#5E676C', stroke: '#33393D', sw: 0.3 })) +
      label(27, 64.2, 'COM', { size: 1.7, color: PRINT }) +
      status(w - 37, 24.6, 4.1, 1.9) +
      (['in', 'out'] as const)
        .map(
          (side, g) =>
            each(g ? dq : di, (i) => {
              const x = 38 + i * 3.3
              const y = 51.6 + g * 7.4
              return (
                led(x, y, false, 'yellow', { w: 1.8, h: 1.2, off: '#4A5257', io: [side, i] }) +
                label(x, y + 2.9, String(i), { size: 1.6, color: PRINT, anchor: 'middle' })
              )
            }) +
            label(38 + (g ? dq : di) * 3.3, 52.3 + g * 7.4, side.toUpperCase(), {
              size: 1.8,
              color: PRINT,
              weight: 600,
            }),
        )
        .join('') +
      busConnector(w - 17, 28, 11, 21)
    )
  }

  // 1100 and 1400 carry a display with a pad; the states of the inputs and outputs stand on it.
  const big = series === '1400'
  const [dx, dy, dw, dh] = big ? [59, 31.4, 34, 24.4] : [36.6, 21, 34, 27]
  const picture = (side: 'in' | 'out', count: number, y: number) =>
    each(count, (i) =>
      led(dx + 3.4 + (i % 10) * 3, y + Math.floor(i / 10) * 2.7, false, 'yellow', {
        w: 1.8,
        h: 1.6,
        off: lamps.power ? '#2F5A2A' : '#55605C',
        io: [side, i],
      }),
    )
  const key = (cx: number, cy: number, name: string) => button(cx - 4.2, cy - 2.8, 8.4, 5.6, '#5E676C', name, INK)
  const front =
    lcd(dx, dy, dw, dh, [mode(lamps), '', ''], lamps.power, { back: '#8FCB6E', ink: '#17301A' }) +
    picture('in', di, dy + dh * 0.5) +
    picture('out', dq, dy + dh * 0.77)
  const plate = (x: number, y: number, pw: number, ph: number) =>
    box(x, y, pw, ph, { fill: '#F1F3F2', r: 0.8, stroke: '#B8BFC2', sw: 0.25 })
  const battery = (x: number, y: number, bw: number, bh: number) =>
    part(
      'battery',
      cover(x, y, bw, bh, LIGHT, 0.8) +
        label(x + bw / 2, y + bh / 2 + 0.7, 'BATTERY', { size: 1.9, color: FAINT, anchor: 'middle', max: bw - 3 }),
    )

  if (!big)
    // Ethernet and channel 0 are on the left side of the body.
    return (
      base +
      slotBand(2.4, w, upper, true) +
      slotBand(h - 13.4, w, lower, false) +
      box(3, 15, w - 6, h - 30.6, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
      plate(14.6, 17, 19.6, 33) +
      leds
        .map((n, i) => namedLamp(30.8, 21.6 + i * 4.2, n, lamps, 12, { size: 1.8, color: PRINT, left: true }))
        .join('') +
      label(16, 43, 'MicroLogix', { size: 2.7, color: PRINT, weight: 600, max: 16.6 }) +
      label(32.6, 47, series, { size: 2.6, color: PRINT, anchor: 'end' }) +
      front +
      cover(4.2, 52.6, 32, 20.4, LIGHT, 0.8) +
      label(20.2, 63.6, 'MEMORY MODULE', { size: 1.9, color: FAINT, anchor: 'middle' }) +
      diamondPad(54.6, 64, 7.6) +
      key(43, 59.2, 'ESC') +
      key(66.4, 59.2, 'OK') +
      battery(80, 17.4, 24, 16.6) +
      busConnector(90, 36, 11, 19.6) +
      box(89, 58.4, 9, 4.6, { fill: '#F1F3F2', r: 0.4, stroke: '#7F8A90', sw: 0.3 }) +
      each(2, (i) => disc(91.8 + i * 3.4, 60.7, 0.8, { fill: '#2B3237' })) +
      label(w - 7, 71.6, code, { size: 2.2, color: FAINT, anchor: 'end' })
    )

  const [first = [], ...rest] = upper
  const feed = rest.length > 1
  return (
    base +
    (feed
      ? box(19.6, 2, 13.4, 18, { fill: '#AEB9BF', r: 0.8, stroke: '#7F8A90', sw: 0.3 }) +
        groupsOf(
          [first],
          () => 0,
          (t, i) =>
            disc(23 + i * 6.6, 7, 1.7, { fill: '#E9ECEC', stroke: '#626B70', sw: 0.2 }) +
            line(22 + i * 6.6, 7, 24 + i * 6.6, 7, '#50585D', 0.3) +
            t
              .split(/ (?=\w+$)/)
              .map((part, k) =>
                label(23 + i * 6.6, 11 + k * 2.4, part, { size: 1.8, color: PRINT, anchor: 'middle', max: 6 }),
              )
              .join(''),
        )
      : '') +
    clearCover(34, 2, 130, 18, feed ? rest : upper, true, 1) +
    clearCover(55, h - 20, 115, 18, lower, false, 0) +
    box(33.6, 23, w - 37.6, 43, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
    recess(2.6, 23, 14.4, 40, '#AEB7BB', 0.8) +
    label(9.8, 27.2, 'CH 2', { size: 1.9, color: PRINT, anchor: 'middle' }) +
    dsub(3.6, 29.6, 9, { male: true, vertical: true, length: 31 }) +
    cover(18.4, 25.6, 13.6, 37.4, LIGHT, 0.8) +
    label(25.2, 44.3, 'MEMORY', { size: 1.9, color: FAINT, anchor: 'middle', max: 11 }) +
    plate(35.4, 25, 21.2, 38) +
    status(38.6, 30.6, 4.6, 2) +
    label(37, 55, 'MicroLogix', { size: 3.2, color: PRINT, weight: 600, max: 18 }) +
    label(55, 59.6, series, { size: 2.6, color: PRINT, anchor: 'end' }) +
    front +
    diamondPad(111, 45, 8.6) +
    key(124.4, 32.6, 'ESC') +
    key(124.4, 57.4, 'OK') +
    battery(137, 27.6, 17, 29) +
    busConnector(157.4, 31, 11, 24) +
    box(157, 58, 12, 4.6, { fill: '#F1F3F2', r: 0.4, stroke: '#7F8A90', sw: 0.3 }) +
    each(3, (i) => disc(160 + i * 3, 60.3, 0.8, { fill: '#2B3237' })) +
    label(133, 64.4, code, { size: 2.2, color: FAINT, anchor: 'end' }) +
    miniDin(19.8, 77.6, 5) +
    label(19.8, 69.6, 'CH 0', { size: 1.8, color: PRINT, anchor: 'middle' }) +
    // The Ethernet socket opens downwards.
    box(30, h - 7, 16, 7, { fill: '#8C969B', r: 0.6 }) +
    label(38, h - 8.6, 'CH 1  ENET', { size: 1.8, color: PRINT, anchor: 'middle', max: 16 })
  )
}

/* ------------------------------------------------------------- Micro800 */

const GREEN_BLOCK = '#2E8B57'

/** Input and output terminals by the number of points, from the user manuals; 21 is the transistor type with 20. */
const MICRO800: Record<number, [string, string]> = {
  10: ['COM0 I0-3 COM1 I4-5 NC NC NC NC', '+DC24 -DC24 CM0 O0 CM1 O1 CM2 O2 CM3 O3 NC NC'],
  16: ['COM0 I0-3 COM1 I4-9', '+DC24 -DC24 CM0 O0 CM1 O1 CM2 O2 CM3 O3-5'],
  20: ['+DC10 -DC24 I0-3 COM0 I4-11 NU', '+DC24 -DC24 -DC24 VO-0 NU CM0 O0 CM1 O1 CM2 O2-3 CM3 O4-6'],
  21: ['+DC10 -DC24 I0-3 COM0 I4-11 NU', '+DC24 -DC24 -DC24 VO-0 NU +CM0 O0-3 -CM0 +CM1 O4-6 -CM1'],
  24: ['COM0 I0-7 COM1 I8-13', '+DC24 -DC24 CM0 O0 CM1 O1 CM2 O2-5 CM3 O6-9'],
  48: [
    'COM0 I0-5 COM1 I6-11 COM2 I12-19 COM3 I20-27',
    '+DC24 -DC24 CM0 O0 CM1 O1 CM2 O2 CM3 O3 CM4 O4 CM5 O5 CM6 O6 CM7 O7-11 CM8 O12-15 CM9 O16-19',
  ],
}

/** Terminals of the Micro810 by its type; the general entry has only the numbers. */
const MICRO810: Record<string, [string, string]> = {
  '12AWA': ['L1_VAC L2/N_VAC L2/N_VAC NC I0-7', 'CM0 O0 CM1 O1 CM2 O2 CM3 O3'],
  '12QWB': ['+DC24 -DC24 COM0 I0-3 -DC24 I4-7', 'CM0 O0 CM1 O1 CM2 O2 CM3 O3'],
  '12DWD': ['+DC12 -DC12 COM0 I0-3 -DC12 I4-7', 'CM0 O0 CM1 O1 CM2 O2 CM3 O3'],
  '12QBB': ['+DC24 -DC24 COM0 I0-3 -DC24 I4-7', '+CM0 +CM0 O0-3 -CM0 -CM0'],
  '': ['1 2 3 4 5 6 7 8 9 10 11 12', 'CM0 O0 CM1 O1 CM2 O2 CM3 O3'],
}

const micro800: Template = ({ w, h, model, lamps, param }) => {
  const points = param<number>('points', 24)
  const plugins = param('plugins', 0)
  const di = model.digital_inputs ?? Math.round(points * (points === 12 ? 0.667 : 0.583))
  const dq = model.digital_outputs ?? points - di
  const code = model.order_code ?? ''
  const names =
    points === 12
      ? MICRO810[code.split('-').pop() ?? '']
      : MICRO800[points === 20 && code.includes('QBB') ? 21 : points]
  const [upper = [], lower = []] = names?.map((text) => strip(text, 'I-', 'O-', { digits: 2 })) ?? []
  // Blocks that can be taken off are green; the fixed ones have the colour of the body.
  const removable = points > 20 || code.endsWith('R')
  const row = (names: string[], y: number, side: 'top' | 'bottom', x0: number, x1: number) => {
    const pitch = Math.min(6.6, (x1 - x0) / names.length)
    return terminals((x0 + x1 - names.length * pitch) / 2, y, names.length, {
      pitch,
      height: 8.6,
      color: removable ? GREEN_BLOCK : '#8A9297',
      names,
      nameColor: PRINT,
      nameSide: side,
      fitNames: true,
    })
  }
  const shell =
    railClip(w * 0.18, -1.4) + railClip(w * 0.76, -1.4) + housing(0, 0, w, h, LIGHT, 2) + vents(w - 3, 30, 1.4, 30, 9)
  const name = model.name.split(' ')[0] ?? ''

  if (param('lcd', false)) {
    // The Micro810 has a plug-in display in place of plug-in modules. Its outputs lie in four pairs.
    const pair = (i: number) => 9.6 + Math.floor(i / 2) * 15.2
    return (
      shell +
      row(upper, 3, 'bottom', 6.8, w - 6.8) +
      part(
        'terminals',
        lower
          .map((t, i) => {
            const cx = pair(i) + 2.5 + (i % 2) * 5
            return (
              (i % 2 ? '' : box(pair(i), h - 11.4, 10, 8.4, { fill: '#8A9297', r: 0.5, stroke: '#000000', sw: 0.2 })) +
              contact(
                i,
                disc(cx, h - 7.2, 1.8, { fill: '#AEB6BB', stroke: '#000000', sw: 0.2 }) +
                  line(cx - 1.1, h - 6.5, cx + 1.1, h - 7.9, '#3C454B', 0.45),
              ) +
              label(cx, h - 12.2, t, { size: 1.7, color: PRINT, anchor: 'middle', max: 4.4 })
            )
          })
          .join(''),
      ) +
      led(8, 19.4, lamps.power, 'green', { r: 1, name: 'PWR' }) +
      label(10.4, 20.1, 'PWR', { size: 1.7, color: PRINT }) +
      box(5, 22.6, w - 10, h - 47, { fill: PALE, r: 1.4, stroke: '#7F8A90', sw: 0.5 }) +
      each(2, (i) => box(w * 0.4, 20.8 + i * 44.4, w * 0.2, 3, { fill: LIGHT, r: 1.2, stroke: '#7F8A90', sw: 0.3 })) +
      box(8, 27.4, 41, 34, { fill: '#2C3236', r: 2 }) +
      lcd(11, 30.4, 35, 28, [name, '', mode(lamps)], lamps.power, { back: '#A9B7B4', ink: '#16232E' }) +
      button(54, 26.4, 10, 5.4, '#7D878C', 'ESC', INK) +
      cursorPad(59, 44.4, 5, '#7D878C') +
      button(54, 57, 10, 5.4, '#7D878C', 'OK', INK) +
      label(7, h - 19.6, name, { size: 2.6, color: PRINT, weight: 600 }) +
      label(20, h - 19.6, code || '2080-LC10', { size: 2, color: FAINT }) +
      // Lid over the socket for the USB adapter.
      cover(48.6, 69.4, 18.6, 7.6, LIGHT, 0.6) +
      box(55.4, 75.4, 5, 1.2, { fill: '#7F8A90', r: 0.4 }) +
      label(57.9, 73.6, 'USB', { size: 1.8, color: PRINT, anchor: 'middle' })
    )
  }

  const usbB = portCount(model, 'usb_b') > 0
  const net = portCount(model, 'ethernet') > 0
  const leds = param<string[]>('leds', [])
  const plug = (x: number, y: number, pw: number, ph: number, i: number) =>
    cover(x + 0.5, y, pw - 1.2, ph, PALE, 0.8) +
    disc(x + pw - 3.4, y + 2.6, 1.1, { fill: '#2C3236' }) +
    disc(x + 3, y + ph - 2.8, 1.1, { fill: '#2C3236' }) +
    label(x + pw / 2 - 0.2, y + ph / 2 + 1, String(i + 1), { size: 4, color: '#A4ACB0', anchor: 'middle', weight: 600 })
  /** Numbers that light up by themselves. */
  const numbers = (x: number, y: number, per: number, pitch: number, count: number, side: 'in' | 'out') =>
    each(count, (i) => {
      const cx = x + (i % per) * pitch
      const cy = y + Math.floor(i / per) * 3.5
      return (
        led(cx, cy, false, 'yellow', { w: pitch * 0.78, h: 2.5, off: '#C3C9CB', io: [side, i] }) +
        label(cx, cy + 0.7, String(i), { size: 1.8, color: PRINT, anchor: 'middle' })
      )
    }) +
    label(
      x + per * pitch - pitch * 0.5,
      y + Math.ceil(count / per) * 3.5 - 2.8 + (count % per ? 0 : 3.2),
      side.toUpperCase(),
      {
        size: 1.6,
        color: PRINT,
        anchor: 'end',
        weight: 600,
      },
    )

  if (!usbB) {
    // Micro820: serial port on a six-pole block and Ethernet; the slot for the microSD card is on the right side.
    const x0 = 36
    const pw = (w - x0 - 3) / Math.max(plugins, 1)
    return (
      shell +
      row(upper, 2.6, 'bottom', 5, w - 5) +
      row(lower, h - 11.2, 'top', 5, w - 5) +
      terminals(6.4, 15.4, 6, {
        pitch: 4.2,
        height: 6.4,
        type: 'plug',
        color: GREEN_BLOCK,
        names: ['D+', 'D-', 'G', 'Rx', 'Tx', 'G'],
        nameColor: PRINT,
        nameSide: 'bottom',
      }) +
      box(2.4, 25.4, 31.2, 36.4, { fill: PALE, r: 0.8, stroke: '#A4ACB0', sw: 0.3 }) +
      numbers(6, 28.4, 6, 4.4, di, 'in') +
      lampGrid(6, 39.8, 2, 14.4, 4.3, leds, lamps, { size: 1.9, color: PRINT }) +
      numbers(6, 54, 4, 4.4, dq, 'out') +
      (net
        ? rj45(5, 63.4, { link: lamps.link, h: 11.6 }) + label(20.2, 65.4, 'ENET', { size: 1.7, color: PRINT })
        : '') +
      (portCount(model, 'usb_c')
        ? usb(22.8, 70.6, 'c') + label(27.3, 69.6, 'USB', { size: 1.7, color: PRINT, anchor: 'middle' })
        : '') +
      each(plugins, (i) => plug(x0 + i * pw, 17, pw, h - 38, i)) +
      label(x0 + 1, h - 17.4, name, { size: 2.6, color: PRINT, weight: 600 }) +
      label(w - 4, h - 17.6, code, { size: 2, color: FAINT, anchor: 'end' })
    )
  }

  const wide = points >= 48
  const x0 = wide ? 54 : 37.4
  const pw = Math.min(34.5, (w - x0 - (w > 120 ? 14 : 2)) / Math.max(plugins, 1))
  const end = x0 + pw * plugins
  const states = leds.filter((n) => n !== 'MS' && n !== 'NS')
  return (
    shell +
    row(upper, 3, 'bottom', x0, end) +
    row(lower, h - 11.6, 'top', x0, end) +
    // Ports lie in a column of their own at the left end.
    box(1.4, 15, 18, h - 17, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
    label(2.4, 6.6, code, { size: 2.2, color: PRINT, max: x0 - 6 }) +
    (net
      ? label(2.4, 13, 'MAC ID', { size: 1.7, color: PRINT }) + rj45(3.4, 17.6, { link: lamps.link })
      : cover(3.4, 17.6, 14, 12, LIGHT, 0.6)) +
    miniDin(10.4, 38.4, 5, true) +
    label(10.4, 47, 'RS232/485', { size: 1.5, color: PRINT, anchor: 'middle', max: 15 }) +
    usb(4.4, 48.6, 'b') +
    slider(4.8, 66, 11, 3.6, 0.5) +
    label(10.4, 74, 'RUN REM PRG', { size: 1.6, color: PRINT, anchor: 'middle', max: 15 }) +
    box(20.4, 17, x0 - 21.4, h - 27, { fill: PALE, r: 0.8, stroke: '#A4ACB0', sw: 0.3 }) +
    numbers(22.8, 20, wide ? 10 : 4, wide ? 3.2 : 3.7, di, 'in') +
    lampGrid(
      23,
      34.6,
      2,
      7,
      1,
      leds.filter((n) => n === 'MS' || n === 'NS'),
      lamps,
      { size: 1.7, color: PRINT },
    ) +
    lampGrid(23, 39.4, 1, 14, 4.2, states, lamps, { size: 1.8, color: PRINT }) +
    numbers(22.8, 62, wide ? 10 : 4, wide ? 3.2 : 3.7, dq, 'out') +
    label(21.6, h - 11.6, name, { size: 2.8, color: PRINT, weight: 600, max: x0 - 24 }) +
    each(plugins, (i) => plug(x0 + i * pw, 17, pw, h - 34, i)) +
    (w - end > 6 ? cover(end + 0.6, 17, w - end - 4, h - 34, PALE, 0.8) : '')
  )
}

/* ---------------------------------------------------- CompactLogix 5370 */

const LOGIX_1769 = '#5B6064'
const SLOT = '#17191B'

/** Shadow of a body that is lower than the whole device, because the latches count into its height. */
function bodyShadow(s: Scene, top: number, bottom: number) {
  s.shadow = { top: s.h, r: 0 }
  // Smaller than the body, whose colour the sides take from the largest surface.
  return box(1.8, top + 1.4, s.w - 1, bottom - top, { fill: '#000000', opacity: 0.18, r: 2 })
}

/** Latch for the DIN rail that stands out above or below the body. */
const latch = (x: number, y: number, w: number, h: number) =>
  box(x, y, w, h, { fill: '#7C8286', r: 1, stroke: '#000000', sw: 0.2 }) +
  box(x + w * 0.25, y + h * 0.3, w * 0.5, h * 0.36, { fill: '#2B2F32', r: 0.6 })

/** Names of the 16 points of a two-column terminal block, a row for every two of them. */
const pointRows = (digits: number) =>
  Array.from({ length: 8 }, (_, i) => [i, i + 8].map((v) => String(v).padStart(digits, '0')).join(' '))

/**
 * Spring terminals in two columns with their names beside them (`_` for a space). The contacts run row
 * by row, as the names are printed.
 */
const twinRows = (
  x: number,
  y: number,
  rows: string[],
  s: { dx: number; dy: number; nameX: number; nameDx: number; size: number },
) =>
  part(
    'terminals',
    rows
      .flatMap((row, r) =>
        row.split(' ').map((name, c) => {
          const [cx, cy] = [x + c * s.dx, y + r * s.dy]
          return (
            contact(
              r * 2 + c,
              box(cx - s.dx * 0.42, cy - s.dy * 0.4, s.dx * 0.16, s.dy * 0.8, { fill: '#8D959A', r: 0.15 }) +
                disc(cx + s.dx * 0.12, cy, s.dy * 0.38, { fill: '#050607', stroke: '#9AA2A7', sw: 0.25 }),
            ) +
            label(s.nameX + c * s.nameDx, cy + s.size * 0.36, name.replaceAll('_', ' '), {
              size: s.size,
              color: INK,
              anchor: 'middle',
              max: s.nameDx - 0.9,
            })
          )
        }),
      )
      .join(''),
  )

/** Plug whose poles lie below each other: an opening and a screw for each, its name at the right. */
const polePlug = (
  x: number,
  y: number,
  w: number,
  names: string[],
  s: { pitch: number; nameX: number; size?: number; anchor?: 'start' | 'middle' },
) =>
  part(
    'terminals',
    names
      .map((name, i) => {
        const cy = y + (i + 0.5) * s.pitch
        const r = Math.min(s.pitch * 0.42, w * 0.2)
        const [hole, head] = [x + w * 0.27, x + w * 0.72]
        const size = s.size ?? 2
        return (
          contact(
            i,
            box(x + 0.4, cy - s.pitch / 2 + 0.15, w - 0.8, s.pitch - 0.3, { fill: '#23272A', r: 0.3 }) +
              box(hole - r, cy - r, r * 2, r * 2, { fill: '#050607', r: 0.2, stroke: '#8D959A', sw: 0.25 }) +
              disc(head, cy, r, { fill: '#AEB6BB', stroke: '#000000', sw: 0.2 }) +
              line(head - r * 0.6, cy + r * 0.4, head + r * 0.6, cy - r * 0.4, '#3C454B', 0.4),
          ) + label(s.nameX, cy + size * 0.36, name, { size, color: INK, anchor: s.anchor ?? 'start' })
        )
      })
      .join(''),
  )

/** Two columns of lamps: the names of the first stand at its left, those of the second at its right. */
const lampPairs = (x: number, y: number, dx: number, dy: number, names: string[], on: Lamps, size = 1.9) => {
  const half = Math.ceil(names.length / 2)
  return names
    .map((name, i) => namedLamp(x + (i < half ? 0 : dx), y + (i % half) * dy, name, on, 14, { size, left: i < half }))
    .join('')
}

/** Lamps of eight inputs or outputs with their numbers above them. */
const lampRow = (x: number, y: number, dx: number, side: 'in' | 'out', first: number) =>
  each(
    8,
    (i) =>
      label(x + i * dx, y - 1.3, String(first + i), { size: 1.5, color: DIM, anchor: 'middle' }) +
      led(x + i * dx, y, false, 'yellow', { w: Math.min(2.4, dx * 0.7), h: 1.4, io: [side, first + i] }),
  )

/** The place behind the door, drawn open. The mode switch is at the same height on all sizes. */
const doorBay = (x: number, y: number, w: number, h: number) =>
  recess(x, y, w, h, '#2B2F32', 0.8) +
  box(x, y + 1, 1.5, h - 2, { fill: '#74797D', r: 0.4 }) +
  cardSlot(3.4, y + 3.4, { w: 25, h: 3.2, vertical: true }) +
  label(x + w - 8, y + 4.2, 'SD', { size: 2.2, color: INK, anchor: 'middle' }) +
  modeSlide(9.4, 47.4, 10.4, 1.8) +
  pinhole(11.3, 61) +
  label(13.4, 61.6, 'RESET', { size: 1.5, color: DIM })

/** USB port and, below it, which of the two Ethernet sockets on the underside lies in front. */
const lowerLeft1769 = (x: number, y: number, bottom: number) =>
  usb(x, y, 'b') +
  label(x + 14.4, y + 7.6, 'USB', { size: 1.8, color: DIM }) +
  label(x + 7, bottom - 9.2, 'EtherNet/IP', { size: 2.2, color: INK, anchor: 'middle', weight: 600 }) +
  label(x + 7, bottom - 5.6, '1 (Front)', { size: 1.9, color: INK, anchor: 'middle' }) +
  label(x + 7, bottom - 2.8, '2 (Rear)', { size: 1.9, color: INK, anchor: 'middle' })

/** L1: the height of the maker includes the latches above and below the body. */
function compactLogixL1(s: Scene, tag: string) {
  const { w, h, model, lamps, param } = s
  const [top, bottom] = [h * 0.056, h * 0.948]
  const rows = pointRows(1)
  const name = (text: string, x: number, y: number) =>
    box(x - 4.4, y, 8.8, 3.6, { fill: SLOT, r: 0.3 }) +
    label(x, y + 2.4, text, { size: 1.5, color: INK, anchor: 'middle', max: 8 })
  const column = { dx: 7.4, dy: 4.36, nameDx: 3.7, size: 1.7 }
  return (
    bodyShadow(s, top, bottom) +
    [30.6, 81].map((x) => latch(x, 0, 9.4, top + 1) + latch(x, bottom - 1, 9.4, h - bottom + 1)).join('') +
    housing(0, top, w, bottom - top, LOGIX_1769, 1.4) +
    label(34, top + 6, 'CompactLogix', { size: 3, color: INK, weight: 600 }) +
    label(w - 4, top + 6, tag, { size: 2.4, color: INK, anchor: 'end', max: 26 }) +
    lampPairs(11.8, 21.5, 9.2, 4.5, param<string[]>('leds', []), lamps) +
    // Lamps of the points.
    recess(33.6, 17.4, 62, 22.4, SLOT) +
    (['in', 'out'] as const)
      .map((side, i) => {
        const y = 20.8 + i * 10.8
        return (
          label(38.8, y + 1.6, 'DC', { size: 1.7, color: INK, anchor: 'middle' }) +
          label(38.8, y + 4.2, side === 'in' ? 'INPUT' : 'OUTPUT', { size: 1.7, color: INK, anchor: 'middle' }) +
          lampRow(46.6, y + 0.6, 6.4, side, 0) +
          lampRow(46.6, y + 5.6, 6.4, side, 8)
        )
      })
      .join('') +
    sticker(39, 47.4, 46, 9.4, model.order_code) +
    doorBay(0.8, 41.4, 23.2, 47.4) +
    lowerLeft1769(3, 96, bottom) +
    // The connections lie on a lower step of the front.
    box(25.6, 67, w - 26.6, bottom - 68, { fill: '#4A4F53', r: 0.8, stroke: '#2B2F32', sw: 0.3 }) +
    box(28.2, 91.4, 12.6, 35.4, { fill: SLOT, r: 0.6, stroke: '#000000', sw: 0.2 }) +
    screw(34.5, 94.4, 1.8) +
    screw(34.5, 123.8, 1.8) +
    polePlug(28.2, 97.2, 12.6, ['VDC+', 'VDC-', 'NC', 'FP+', 'FP-'], { pitch: 4.72, nameX: 41.4, size: 1.5 }) +
    box(55.4, 75.6, 32, 58.6, { fill: SLOT, r: 0.6, stroke: '#000000', sw: 0.2 }) +
    each(4, (i) => screw(60.4 + i * 7.4, 78.6, 1.5) + screw(60.4 + i * 7.4, 131.2, 1.5)) +
    name('INPUT', 49.6, 78.6) +
    name('INPUT', 49.6, 127.4) +
    name('OUTPUT', 93.6, 78.6) +
    name('OUTPUT', 93.6, 127.4) +
    twinRows(60.4, 85.3, [...rows, 'V V', 'V V'], { ...column, nameX: 47.8 }) +
    twinRows(75.2, 85.3, [...rows, 'C C', 'C C'], { ...column, nameX: 91.8 })
  )
}

/** Left part of the L2 and the whole of the L3; the heights of the L3 follow the L2. */
function cpu1769({ h, model, lamps, param }: Scene, w: number, title: string, tag: string) {
  const k = h / 118
  const door = 55 * k
  return (
    label(23, 5.6 * k, title, { size: title.length > 14 ? 2.1 : 2.6, color: INK, weight: 600, max: (w - 27) * 0.62 }) +
    label(w - 3, 5.6 * k, tag, { size: 2, color: INK, anchor: 'end', max: (w - 27) * 0.36 }) +
    lampPairs(w * 0.63, 12.4 * k, 5.6, 4.4 * k, param<string[]>('leds', []).slice(0, 8), lamps) +
    path(`M21 ${28 * k}a12 ${14 * k} 0 0 1 0 ${28 * k}z`, { fill: '#4A4F53', stroke: '#2B2F32', sw: 0.3 }) +
    doorBay(1.2, 9.4 * k, 19.8, door) +
    lowerLeft1769(5, 9.4 * k + door + 3.6, h - 1) +
    sticker(24.6, 80 * k, Math.min(w - 28, 34), 9, model.order_code)
  )
}

/** L2: a strip of 2 x 20 terminals for the digital points, a second one for counters and analog. */
function compactLogixL2(s: Scene, tag: string, analog: boolean) {
  const { w, h, lamps } = s
  const cpu = 60
  const [code, type = ''] = tag.split(/-(?=Q)/)
  const cap = (x: number, y: number, text: string) =>
    box(x, y, 9.6, 2.8, { fill: SLOT, r: 0.3 }) +
    label(x + 4.8, y + 2, text, { size: 1.6, color: INK, anchor: 'middle', max: 9 })
  const strip20 = (x: number, upper: [string, string[]], lower: [string, string[]]) => {
    const column = { dx: 7.4, dy: 4.42, nameX: x + 2.4, nameDx: 4.8, size: 1.5 }
    return (
      cap(x, 20.6, upper[0]) +
      cap(x, 111, lower[0]) +
      box(x + 10.2, 20.2, 15.4, 94.4, { fill: SLOT, r: 0.5, stroke: '#000000', sw: 0.2 }) +
      line(x + 11, 22, x + 24.8, 22, '#5E666B', 0.5) +
      line(x + 11, 112.8, x + 24.8, 112.8, '#5E666B', 0.5) +
      twinRows(x + 14.2, 25.4, upper[1], column) +
      twinRows(x + 14.2, 25.4 + 44.2, lower[1], column)
    )
  }
  const digital = (y: number, side: 'in' | 'out') =>
    label(71.4, y + 3.4, side === 'in' ? 'IN' : 'OUT', { size: 1.6, color: INK }) +
    lampRow(77, y, 2.9, side, 0) +
    lampRow(77, y + 3.3, 2.9, side, 8)
  const named = (x: number, y: number, dx: number, rows: string[]) =>
    rows.map((row, r) => lampGrid(x, y + r * 2.7, 4, dx, 1, row.split(','), lamps, { size: 1.3 })).join('')
  const rows = pointRows(2)
  return (
    [21.5, analog ? 111.5 : 88].map((x) => latch(x, -5, 9.4, 6) + latch(x, h - 1, 9.4, 6)).join('') +
    housing(0, 0, w, h, LOGIX_1769, 1.4) +
    // Dark cover of the bus connector on the right.
    box(w - 6.4, 1.4, 5, h - 2.8, { fill: '#24282B', r: 2 }) +
    cpu1769(s, cpu, 'CompactLogix', code ?? '') +
    label(cpu - 3, 8.8, type, { size: 2, color: INK, anchor: 'end' }) +
    terminals(27, 100.6, 3, {
      pitch: 10,
      height: 10,
      color: '#1D2022',
      names: ['+24VDC', 'COM', 'FG'],
      nameColor: INK,
      nameSide: 'bottom',
    }) +
    seam(cpu + 3, 1, cpu + 3, h - 1) +
    recess(69.6, 4.4, 29.4, 14.6, SLOT) +
    digital(7, 'in') +
    digital(14.3, 'out') +
    strip20(69.6, ['DC IN', [...rows, 'COM_0 COM_1', 'NC NC']], ['DC OUT', ['+V +V', ...rows, 'COM_0 COM_1']]) +
    (analog
      ? recess(101.4, 4.4, 28.4, 14.6, SLOT) +
        named(103.8, 6.8, 6.6, ['A0,B0,Z0', 'A1,B1,Z1', '0,2,,FUSE', '1,3,,OK']) +
        strip20(
          103,
          [
            'HSC',
            [
              ...['A0', 'B0', 'Z0', 'A1', 'B1', 'Z1'].map((n) => `${n}+ ${n}-`),
              '+V +V',
              'OUT_0 OUT_2',
              'OUT_1 OUT_3',
              'COM COM',
            ],
          ],
          [
            'ANALOG',
            [
              'V_in_0+ V_in_2+',
              'I_in_0+ I_in_2+',
              'V/I_in_0- V/I_in_2-',
              'CJC_+ V_in_3+',
              'CJC_- I_in_3+',
              'V_in_1+ V/I_in_3-',
              'I_in_1+ V/I_in_1-',
              'V_OUT_0+ V_OUT_1+',
              'I_OUT_0+ I_OUT_1+',
              'COM COM',
            ],
          ],
        )
      : '')
  )
}

const compactLogix5370: Template = (s) => {
  const { w, h, model, param } = s
  const layout = param<string>('layout', 'l3')
  const tag = (model.order_code ?? '').replace('1769-', '')
  if (layout === 'l1') return compactLogixL1(s, tag)
  if (layout !== 'l3') return compactLogixL2(s, tag, layout === 'l2-analog')
  return (
    grip(w * 0.5 - 6, -1.8, 12, 4, '#74797D') +
    grip(w * 0.5 - 6, h - 2.2, 12, 4, '#74797D') +
    housing(0, 0, w, h, LOGIX_1769, 1.4) +
    cpu1769(s, w, 'CompactLogix', tag)
  )
}

/* ------------------------------------------- CompactLogix 5380 and 5480 */

const LOGIX_5069 = '#3A3E42'
const PANEL_5069 = '#141618'

/** Narrow strip with a printed name, as above and below the power lamps. */
const strap = (x: number, y: number, w: number, text: string, fill: string, ink: string) =>
  box(x, y, w, 4, { fill, r: 0.2 }) +
  label(x + w / 2, y + 2.8, text, { size: 2.2, color: ink, anchor: 'middle', weight: 600, max: w - 2 })

/** Removable power plug of the 5069 series with its handle. The first pole is on top. */
const plug5069 = (x: number, y: number, w: number, names: string[], pitch: number, nameX: number) =>
  box(x, y - 6.4, w, names.length * pitch + 9.4, { fill: '#1D2022', r: 0.6, stroke: '#000000', sw: 0.2 }) +
  box(x + 0.8, y - 5.6, w - 1.6, 4.2, { fill: '#5E666B', r: 0.4 }) +
  polePlug(x, y, w, names, { pitch, nameX, size: 2.4, anchor: 'middle' })

/** 5380: the height of the maker includes the latches. Both Ethernet sockets are on the underside. */
function compactLogix5380(s: Scene, red = false) {
  const { w, h, model, lamps, param } = s
  const [top, bottom] = [h * 0.079, h * 0.922]
  const cpu = w * 0.727
  const px = cpu + 0.6
  const [strapFill, strapInk] = red ? [RED, '#FFFFFF'] : ['#AEB6BB', '#17191B']
  const leds = param<string[]>('leds', [])
  return (
    bodyShadow(s, top, bottom) +
    [13.9, 75].map((x) => latch(x, 0, 14, top + 1)).join('') +
    latch(72, bottom - 1, 14, h - bottom + 1) +
    housing(0, top, w, bottom - top, LOGIX_5069, 1.4) +
    // Display and lamps.
    box(1, top + 1.4, cpu - 1.4, 31.8, { fill: PANEL_5069, r: 0.8 }) +
    (red ? box(1, top + 1.4, cpu - 1.4, 1.8, { fill: RED, r: 0.4 }) : '') +
    charDisplay(3.4, 20, 17, 8, lamps) +
    label(24, 23.4, red ? 'Compact' : 'CompactLogix', { size: 3.4, color: INK, weight: 600 }) +
    label(24, 27.8, red ? 'GuardLogix 5380' : '5380', { size: 3.4, color: INK, weight: 600, max: cpu - 27 }) +
    lampGrid(5.4, 35, Math.ceil(leds.length / 2), 16.6, 5, leds, lamps, { size: 2 }) +
    // Behind the door, drawn open.
    recess(1, 45.4, cpu - 1.4, 53, '#4B5156', 0.6) +
    box(1.4, 46, 3.4, 51.8, { fill: '#2B2F32', r: 0.4 }) +
    box(cpu - 6, 52, 4.8, 41, { fill: '#2B2F32', r: 0.8 }) +
    cardSlot(20.6, 47.4, { w: 28, h: 4.2, vertical: true }) +
    label(28.4, 73.4, 'SD', { size: 2.4, color: INK }) +
    modeSlide(20.6, 77.6, 11.4, 2) +
    pinhole(22.5, 94, 1.3) +
    label(27, 94.7, 'RESET', { size: 1.9, color: DIM }) +
    path(`M1 99.6h${cpu - 1.4}v27q${-(cpu - 1.4) / 2} 6 ${-(cpu - 1.4)} 0z`, { fill: PANEL_5069 }) +
    label(8.4, 110, 'USB', { size: 2.2, color: INK, anchor: 'middle' }) +
    usb(14, 102.4, 'b') +
    label(cpu - 6, 107, 'EtherNet/IP', { size: 3, color: INK, anchor: 'end', weight: 600 }) +
    label(cpu - 6, 111.4, 'A1  A2', { size: 2.2, color: DIM, anchor: 'end' }) +
    // Power part.
    seam(cpu, top + 1, cpu, bottom - 1) +
    box(px, top + 1, w - px - 1.4, 22.4, { fill: PANEL_5069, r: 0.4 }) +
    strap(px, top + 1, w - px - 1.4, model.order_code ?? param('text', ''), strapFill, strapInk) +
    namedLamp(px + 3.4, 18.8, 'MOD POWER', lamps, 18, { size: 2 }) +
    namedLamp(px + 3.4, 26, 'SA POWER', lamps, 18, { size: 2 }) +
    strap(px, 30.4, w - px - 1.4, 'CPU', strapFill, strapInk) +
    plug5069(px + 0.4, 51.8, 12.4, ['+', '+', '-', '-'], 5.2, px + 15.2) +
    label(px + 20.4, 62.2, 'MOD POWER', { size: 2, color: INK, anchor: 'middle', rotate: 90 }) +
    plug5069(px + 0.4, 101, 12.4, ['+', '+', '-', '-', '⏚', '⏚'], 5, px + 15.2) +
    label(px + 20.4, 116, 'SA POWER', { size: 2, color: INK, anchor: 'middle', rotate: 90 }) +
    // Bus connectors to the next module.
    box(w - 3, 71.6, 2.4, 7.6, { fill: '#0B0D0E', r: 0.3 }) +
    box(w - 3, 108, 2.4, 7.6, { fill: '#0B0D0E', r: 0.3 })
  )
}

/** Grille of a fan that can be changed from the front. */
const fanGrille = (x: number, y: number, w: number, h: number) =>
  recess(x, y, w, h, '#24272A', 0.6) + vents(x + 2, y + 1.6, w - 4, h - 3.2, 14, { vertical: true })

/** The port X1 of the Windows side, USB 3.0 and DisplayPort are on the underside. */
const compactLogix5480: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const [top, bottom] = [h * 0.0687, h * 0.976]
  const left = w * 0.234
  const right = w * 0.717
  const [mx, mw] = [left + 4.8, right - left - 9.6]
  const nets = model.ports.filter((p) => p.kind === 'ethernet' && /^[AB]\d$/.test(p.label))
  // From top to bottom the sockets are B1, A1 and A2.
  nets.sort((a, b) => (a.label[0] === b.label[0] ? a.label.localeCompare(b.label) : b.label.localeCompare(a.label)))
  const plug = (y: number, title: string, names: string[]) =>
    plug5069(right + 1.2, y, 12.6, names, 4.9, right + 17.4) +
    label(right + 17.4, y - 2, title, { size: 2.4, color: INK, anchor: 'middle', weight: 600 })
  return (
    bodyShadow(s, top, bottom) +
    [33, 76.4, 104.6].map((x) => latch(x, 0, 13.6, top + 1)).join('') +
    [33, 84].map((x) => latch(x, bottom - 1, 7, h - bottom + 1)).join('') +
    housing(0, top, w, bottom - top, LOGIX_5069, 1.4) +
    // Left column: door, drawn open, then USB and the three sockets one below the other.
    recess(1.2, top + 1, left - 2.4, 50, '#4B5156', 0.6) +
    box(1.6, top + 1.6, 2.4, 48.8, { fill: '#2B2F32', r: 0.4 }) +
    modeSlide(7, top + 3.4, 11, 2) +
    cardSlot(7.4, top + 17.4, { w: 26, h: 3.6, vertical: true }) +
    label(13.6, top + 31, 'SD', { size: 2.4, color: INK }) +
    pinhole(8.9, top + 47, 1.2) +
    label(12, top + 47.7, 'RESET', { size: 1.9, color: DIM }) +
    usb(6, 65.4, 'b') +
    label(20, 73.4, 'USB', { size: 2, color: INK }) +
    nets
      .map((p, i) => {
        const y = 93.8 + i * 26
        return (
          (i ? box(1.2, y - 9.6, left - 2.4, 4, { fill: '#2B2F32', r: 0.4 }) : '') +
          label(5.4, y + 8.6, p.label, { size: 3.2, color: INK, anchor: 'middle', weight: 700 }) +
          upright(11, y, 13.4, rj45(0, 0, { link: lamps.link, w: 15.4, h: 13.4 }))
        )
      })
      .join('') +
    // Middle: fans above and below the panel with the display.
    seam(left, top + 1, left, bottom - 1) +
    fanGrille(mx, top + 5.4, mw, 8.8) +
    fanGrille(mx, bottom - 13.8, mw, 8.8) +
    path(`M${mx} 28h${mw}v112q${-mw / 2} 9 ${-mw} 0z`, { fill: PANEL_5069, stroke: '#5E666B', sw: 0.3 }) +
    label(mx + mw / 2, 36, param('text', ''), { size: 3, color: INK, anchor: 'middle', weight: 600 }) +
    charDisplay(mx + 3.6, 46.4, 17, 9, lamps) +
    lampGrid(mx + 25.4, 47.2, 2, 13.4, 4.4, param<string[]>('leds', []), lamps, { size: 1.9 }) +
    nets
      .map((p, i) => {
        const y = 97.4 + i * 14
        return (
          box(mx + 1.4, y, 21.4, 9.6, { fill: '#2B2F32', r: 1 }) +
          namedLamp(mx + 5, y + 2.7, `NET ${p.label}`, lamps, 14) +
          namedLamp(mx + 5, y + 6.9, `LINK ${p.label}`, lamps, 14)
        )
      })
      .join('') +
    namedLamp(mx + 30, 128, 'SPEED X1', lamps, 18) +
    namedLamp(mx + 30, 132.2, 'LINK X1', lamps, 18) +
    label(mx + mw / 2, 141.4, 'CompactLogix 5480', {
      size: 3,
      color: INK,
      anchor: 'middle',
      weight: 600,
      max: mw - 6,
    }) +
    // Right column: power lamps and the three plugs.
    seam(right, top + 1, right, bottom - 1) +
    strap(right + 0.8, top + 0.8, w - right - 2.2, 'CONTROLLER', PANEL_5069, INK) +
    namedLamp(right + 7, 19.4, 'MOD POWER', lamps, 22) +
    namedLamp(right + 7, 26.4, 'SA POWER', lamps, 22) +
    strap(right + 0.8, 30.4, w - right - 2.2, model.order_code ?? '', PANEL_5069, INK) +
    plug(44, 'UPS', ['R', 'B', 'F', 'I']) +
    plug(84, 'MP', ['+', '+', '-', '-']) +
    plug(125, 'SA', ['+', '+', '-', '-', '⏚', '⏚']) +
    box(w - 3, 71, 2.4, 8.6, { fill: '#0B0D0E', r: 0.3 }) +
    box(w - 3, 107.4, 2.4, 10, { fill: '#0B0D0E', r: 0.3 })
  )
}

/* ------------------------------------------ ControlLogix and GuardLogix */

/** Lamps in a row, each with its name below it. */
const lampsNamedBelow = (x: number, y: number, dx: number, names: string[], on: Lamps) =>
  names
    .map((text, i) => {
      const [name, lit, color] = lamp(text, on)
      return (
        led(x + i * dx, y, lit, color, { w: 2.8, h: 1.4, name }) +
        label(x + i * dx, y + 3.4, name, { size: 1.9, color: INK, anchor: 'middle', max: dx - 0.6 })
      )
    })
    .join('')

/** 1756-L6x, series B: socket, card and battery stand behind one door, which is drawn open. */
function front5560({ w, h, lamps, param }: Scene) {
  const leds = param<string[]>('leds', [])
  return (
    recess(1.8, 10.2, w - 3.6, 23.4, '#101213', 0.6) +
    leds
      .map((text, i) => {
        const side = i % 2
        return namedLamp(side ? 20.4 : 14, 14.4 + Math.floor(i / 2) * 6, text, lamps, 11, { size: 2.3, left: !side })
      })
      .join('') +
    ['RUN', 'REM', 'PROG']
      .map((t, i) => label(w / 2 + (i - 1) * 11, 32.4, t, { size: 2.1, color: INK, anchor: 'middle' }))
      .join('') +
    path(`M${w / 2 - 11} 34.6V48H${w / 2 + 11}V34.6M${w / 2} 34.6V48`, { stroke: '#8D959A', sw: 0.35 }) +
    keyLock(w / 2, 48, 5.4) +
    recess(1.8, 60, w - 3.6, h - 63, '#1B1E20', 0.6) +
    dsub(4.6, 63.4, 9, { vertical: true, male: true, length: 31 }) +
    label(10.8, 98, 'RS232', { size: 2, color: INK, anchor: 'middle' }) +
    cardSlot(24, 63.4, { w: 44, h: 3.8, vertical: true }) +
    // Latch of the card.
    box(22.2, 101, 2.6, 5.6, { fill: '#0B0D0E', stroke: '#5E666B', sw: 0.2, r: 0.2 }) +
    // The wires of the battery end in a plug on the right.
    part(
      'battery',
      box(4, 104, 14, 34, { fill: '#C9CED1', r: 2.4, stroke: '#000000', sw: 0.25 }) +
        box(7.2, 111, 10.8, 22, { fill: '#8D959A', r: 0.6 }) +
        label(12.6, 123, 'UP', { size: 3, color: '#17191B', anchor: 'middle', weight: 600 }) +
        path('M12 138q3 5 7 -3L25 122', { stroke: '#B23A34', sw: 0.9 }) +
        path('M9.6 138q6 8 11.6 -3L26.6 122', { stroke: '#0B0D0E', sw: 0.9 }) +
        box(23.2, 114.6, 5.4, 8.4, { fill: '#E4E6E4', r: 0.3, stroke: '#000000', sw: 0.2 }),
    )
  )
}

/** 1756-L7x: the energy module with the key switch fills the left side, card above and USB below stand beside it. */
function front5570({ w, lamps, param }: Scene) {
  return (
    recess(1.8, 11.4, w - 3.6, 23, '#101213', 0.6) +
    charDisplay(4.4, 14.4, 17.6, 9, lamps) +
    lampsNamedBelow(6.4, 27.6, 7, param<string[]>('leds', []), lamps) +
    part(
      'battery',
      cover(1.8, 35.8, w - 3.6, 100, '#4A4F54', 0.8) +
        each(6, (i) => line(2.2, 62.4 + i * 8.3, w - 2.2, 62.4 + i * 8.3, '#17191B', 0.4)) +
        label(w / 2, 76, 'ESM', { size: 3, color: INK, anchor: 'middle', weight: 600 }) +
        // Its grip
        box(3.6, 111, 8.4, 24, { fill: '#0B0D0E', r: 2, stroke: '#5E666B', sw: 0.3 }) +
        box(4.4, 120, 6.4, 6.4, { fill: '#2B2F32', r: 1.2 }),
    ) +
    keyLock(12.6, 48, 6.6) +
    label(12.6, 38.8, 'REM', { size: 1.8, color: INK, anchor: 'middle' }) +
    label(2.4, 41.4, 'RUN', { size: 1.8, color: INK }) +
    label(18, 41.4, 'PROG', { size: 1.8, color: INK }) +
    recess(22.8, 43.2, 8.6, 32, '#1B1E20', 0.6) +
    cardSlot(25.2, 44.6, { w: 26, h: 3.6, vertical: true }) +
    label(27.1, 74.2, 'SD', { size: 2, color: INK, anchor: 'middle' }) +
    recess(15.6, 110.6, 15, 17.6, '#1B1E20', 0.6) +
    usb(17.6, 111.8, 'b', true) +
    label(23.1, 127, 'USB', { size: 2, color: INK, anchor: 'middle' }) +
    seam(1.8, 137.4, w - 1.8, 137.4)
  )
}

/** 1756-L9x: card and USB have their marks low on the right of the door. The door is drawn with a window. */
function front5590({ w, lamps }: Scene) {
  const r = w - 1.8
  return (
    recess(1.8, 9.8, w - 3.6, 24.4, '#101213', 0.6) +
    charDisplay(5, 13.2, 17.6, 7.2, lamps) +
    lampsNamedBelow(6.4, 24.2, 7.2, ['NET 2', 'LINK 2', 'RUN', 'MOD'], lamps) +
    lampsNamedBelow(6.4, 29.8, 7.2, ['NET 1', 'LINK 1', 'FORCE', 'SD'], lamps) +
    path(`M1.8 35H${r}v19q0 7 -1.3 9t-1.3 7v12q0 6 1.3 8t1.3 8H1.8q0 -6 1.3 -8t1.3 -8v-12q0 -5 -1.3 -7t-1.3 -9z`, {
      fill: '#17191B',
      stroke: '#5E666B',
      sw: 0.3,
    }) +
    recess(6, 39.4, w - 12, 44, '#24272A', 0.8) +
    modeSlide(9, 43.6) +
    pinhole(11, 67) +
    label(11, 71, 'RESET', { size: 1.8, color: DIM, anchor: 'middle' }) +
    cardSlot(24, 61.6, { w: 12, h: 3.2, vertical: true }) +
    label(22.8, 68.4, 'SD', { size: 2, color: INK, anchor: 'end' }) +
    usb(18.6, 77.4, 'c') +
    label(17.4, 79.9, 'USB', { size: 2, color: INK, anchor: 'end' }) +
    ['LIFT', 'TO', 'OPEN'].map((t, i) => label(4.6, 88.8 + i * 2.4, t, { size: 1.8, color: DIM })).join('') +
    each(2, (i) => {
      // Port 1 is the lower one.
      const y = 122.8 - i * 22.2
      return (
        box(9.6, y - 0.8, 20, 16.8, { fill: '#5A6066', r: 0.4, stroke: '#000000', sw: 0.25 }) +
        upright(12.4, y, 14.4, rj45(0, 0, { link: lamps.link, w: 15.2, h: 14.4 })) +
        label(5.4, y + 9.4, String(i + 1), { size: 3.2, color: INK, anchor: 'middle', weight: 700 })
      )
    })
  )
}

/** 1756-L8x and the safety partner. No manual that shows this front was found; the places are an estimate. */
function front5580({ w, h, model, lamps, param }: Scene, red: boolean) {
  const leds = [...param<string[][]>('net_leds', []).flat(), ...param<string[]>('leds', [])]
  const top = 11
  const ledTop = top + 13
  const panelH = 13 + (Math.ceil(leds.length / 2) - 1) * 4.4 + 2.8
  const keyY = top + panelH + 9.6
  const partner = !model.ports.length
  const doorTop = partner ? top + panelH + 3 : keyY + 7
  const doorEnd = partner ? h - 6 : h - 21.6
  const doorH = doorEnd - doorTop
  const inner = doorTop + 2.2
  return (
    recess(2, top, w - 4, panelH, '#101213', 0.7) +
    charDisplay(4.6, top + 2.2, w - 9.2, 7.6, lamps) +
    lampGrid(5.2, ledTop, 2, (w - 6) / 2, 4.4, leds, lamps, { size: 2.1 }) +
    cover(2, doorTop, w - 4, doorH, '#4A4F54', 0.8) +
    (red ? box(2, doorTop, 1.7, doorH, { fill: RED, r: 0.4 }) : '') +
    box(w - 3.9, doorTop + doorH / 2 - 5, 1.9, 10, { fill: '#1B1E20', r: 0.6 }) +
    (partner
      ? box(7, doorTop + 8, w - 14, 9, { fill: STICKER, r: 0.4 }) +
        label(w / 2, doorTop + 13.4, 'SIL 3', { size: 2.8, color: RED, anchor: 'middle', weight: 700 }) +
        vents(8, doorEnd - 46, w - 16, 36, 9)
      : keySwitch(w / 2, keyY, 4.2, 2) +
        recess(4.6, inner, w - 9.8, doorH - 4.4, '#1B1E20', 0.6) +
        cardSlot(7, inner + 5.4, { w: 26, h: 3.2, vertical: true }) +
        label(8.6, inner + 4, 'SD', { size: 1.9, color: INK, anchor: 'middle' }) +
        usb(w - 18.4, inner + 5.6, 'b') +
        label(w - 12, inner + 19.6, 'USB', { size: 1.9, color: INK, anchor: 'middle' }) +
        pinhole(w - 12, inner + 25) +
        label(w - 12, inner + 29, 'RESET', { size: 1.7, color: DIM, anchor: 'middle' }) +
        sticker(7, inner + 36, w - 14.6, 14, model.order_code ?? model.name) +
        rj45((w - 16) / 2, doorEnd + 1.8, { link: lamps.link, w: 16, h: 13.4 }))
  )
}

/** A module of the 1756 chassis. GuardLogix adds red to the same body. */
function module1756(s: Scene, red = false) {
  const { w, h, model, param } = s
  const newest = portCount(model, 'micro_sd') > 0
  const front = portCount(model, 'cf')
    ? front5560(s)
    : newest
      ? front5590(s)
      : portCount(model, 'sd') && !portCount(model, 'ethernet')
        ? front5570(s)
        : front5580(s, red)
  return (
    grip(w / 2 - 6, -1.6, 12, 4, '#54595D') +
    grip(w / 2 - 6, h - 2.4, 12, 4, '#54595D') +
    housing(0, 0, w, h, '#3B3E42', 1) +
    box(1.2, 3, w - 2.4, 6.6, { fill: red ? RED : newest ? '#B9BFBC' : '#24272A', r: 0.6 }) +
    label(w / 2, 7.4, (newest && model.order_code) || param('text', ''), {
      size: 3,
      color: newest ? '#17191B' : '#FFFFFF',
      anchor: 'middle',
      weight: 600,
      max: w - 7,
    }) +
    front
  )
}

const compactGuardLogix: Template = (s) => {
  if (s.param('layout', '5069') === '5069') return compactLogix5380(s, true)
  const { w, h, model, lamps, param } = s
  const cpu = Math.min(55, w)
  const mid = (cpu + w) / 2 - 0.6
  return (
    grip(cpu * 0.5 - 6, -1.8, 12, 4, '#74797D') +
    grip(cpu * 0.5 - 6, h - 2.2, 12, 4, '#74797D') +
    housing(0, 0, w, h, LOGIX_1769, 1.4) +
    cpu1769(s, cpu, 'Compact GuardLogix', (model.order_code ?? '').replace('1769-', '')) +
    // The safety part takes the extra width of this controller; the third column of lamps belongs to it.
    cover(cpu, 3, w - cpu - 2.4, h - 6, RED, 1) +
    label(mid, 8.6, 'SAFETY CPU', { size: 3, color: '#FFFFFF', anchor: 'middle', weight: 600, max: w - cpu - 6 }) +
    recess(cpu + 3, 10.8, w - cpu - 8.4, 20, '#33373A', 0.8) +
    lampGrid(cpu + 6, 13.9, 1, w - cpu - 10, 4.9, param<string[]>('leds', []).slice(8), lamps, { size: 2.1 }) +
    box(cpu + 4, 36, w - cpu - 10.4, h - 72, { fill: '#33373A', r: 0.8 }) +
    vents(cpu + 6, h - 30, w - cpu - 14.4, 19, 6)
  )
}

/* ------------------------------------------------------------ PanelView */

/** Picture size of a panel in millimetres, made smaller when it would not fit. */
function pictureSize(model: Model, maxW: number, maxH: number, ratio?: number) {
  const { inches = Math.hypot(maxW, maxH) / 25.4, px_width, px_height } = model.screen ?? {}
  const wide = inches < 5 ? 16 / 9 : /wide/i.test(model.name) ? 1.66 : 4 / 3
  const r = px_width && px_height ? px_width / px_height : (ratio ?? wide)
  const ph = (inches * 25.4) / Math.hypot(r, 1)
  const fit = Math.min(1, maxW / (ph * r), maxH / ph)
  return [ph * r * fit, ph * fit] as const
}

const KEY = '#C8CBCD'
const KEY_INK = '#23282B'

/** Key of a panel; its text grows with the key. */
const panelKey = (x: number, y: number, w: number, h: number, fill: string, text: string, ink: string) =>
  button(x, y, w, h, fill) +
  label(x + w / 2, y + h * (text.length > 3 ? 0.62 : 0.66), text, {
    size: h * (text.length > 3 ? 0.34 : 0.46),
    color: ink,
    anchor: 'middle',
    weight: 600,
    max: w * 0.84,
  })

/** Arrow on a key, `turn` quarter turns from up. The clear key has a line behind it, the enter key a bent one. */
function arrow(cx: number, cy: number, r: number, turn: number, ink: string, tail: '' | 'clear' | 'enter' = '') {
  const head = path(`M0 ${-r}L${r * 0.9} ${r * 0.6}H${-r * 0.9}Z`, { fill: ink })
  if (!tail) return group(cx, cy, head, turn * 90)
  const end = cx + r * (tail === 'enter' ? 2.6 : 1.8)
  return (
    group(cx - r, cy, head, turn * 90) +
    line(cx - r, cy, end, cy, ink, r * 0.45) +
    (tail === 'enter' ? line(end, cy + r * 0.22, end, cy - r, ink, r * 0.45) : '')
  )
}

/** Digits from the top row down, as on both PanelView keypads. The last row differs. */
const DIGITS = ['7', '8', '9', '4', '5', '6', '1', '2', '3']

/**
 * Places on the front of the PanelView Standard with keys, as parts of its width and height (2711-UM014G p. 29, 40, 44).
 * `digit` and `f` hold the middle of the first key and the steps, `cross` the height of the cursor keys and their distance.
 */
const STANDARD_KEYS = {
  550: {
    picture: [0.394, 0.502],
    digit: [0.683, 0.0805, 0.291, 0.0935],
    key: [0.066, 0.073],
    cross: [0.806, 0.042],
    f: [0.1975, 0.0977, 0.761, 0.09],
    fw: 0.082,
    cols: 5,
  },
  1000: {
    picture: [0.385, 0.465],
    digit: [0.7, 0.0596, 0.245, 0.088],
    key: [0.048, 0.058],
    cross: [0.795, 0.041],
    f: [0.16, 0.0643, 0.805, 0.072],
    fw: 0.052,
    cols: 8,
  },
  1400: {
    picture: [0.442, 0.491],
    digit: [0.801, 0.0512, 0.253, 0.081],
    key: [0.042, 0.054],
    cross: [0.715, 0.057],
    f: [0.2004, 0.0689, 0.826, 0.0665],
    fw: 0.044,
    cols: 8,
  },
} as const

const panelViewStandard: Template = ({ w, h, model, lamps, param }) => {
  const keys = param<string>('keys', 'none')
  const count = param('function_keys', 0)
  const mono = (model.screen?.inches ?? 6) < 8
  const title = model.name.replace(/ (Keypad|Touch)$/, '')
  const low = '#AEB5BA'
  const light = '#DDE0E1'
  const picture = (cx: number, cy: number, maxW: number, maxH: number, rim: number) => {
    const [sw, sh] = pictureSize(model, maxW, maxH, mono ? 2 : undefined)
    return (
      recess(cx - sw / 2 - rim, cy - sh / 2 - rim, sw + 2 * rim, sh + 2 * rim, '#101315', 1.4) +
      screen(cx - sw / 2, cy - sh / 2, sw, sh, lamps.power, { mono })
    )
  }
  /** Key around its middle, with a text or an arrow. */
  const key = (cx: number, cy: number, kw: number, kh: number, fill: string, face: string | number) =>
    panelKey(cx - kw / 2, cy - kh / 2, kw, kh, fill, typeof face === 'string' ? face : '', KEY_INK) +
    (typeof face === 'number' ? arrow(cx, cy, Math.min(kw, kh) * 0.24, face, KEY_INK) : '')

  if (keys === 'function-row') {
    // PanelView 300 Micro: cursor keys beside the picture, no digits (2711-UM014G p. 26).
    const k = w * 0.087
    const enter = [w * 0.835, h * 0.7785] as const
    return (
      housing(0, 0, w, h, '#4A4D50', 9) +
      box(w * 0.079, h * 0.0946, w * 0.841, h * 0.81, { fill: '#3B3E41', stroke: '#A9AFB3', sw: 0.4, r: 2.6 }) +
      line(w * 0.211, h * 0.181, w * 0.92, h * 0.181, '#A9AFB3', 0.6) +
      label(w * 0.8775, h * 0.222, title, { size: 3.8, color: INK, anchor: 'end', weight: 600 }) +
      picture(w / 2, h / 2, w * 0.52, h * 0.31, 1.8) +
      key(w * 0.163, h * 0.432, k, k, low, 3) +
      key(w * 0.163, h * 0.568, k, k, low, 1) +
      key(w * 0.835, h * 0.432, k, k, low, 0) +
      key(w * 0.835, h * 0.568, k, k, low, 2) +
      each(count, (i) => key(w * (0.296 + i * 0.1354), enter[1], w * 0.105, k, light, `F${i + 1}`)) +
      key(...enter, k, k, low, '') +
      arrow(enter[0] - k * 0.1, enter[1], k * 0.16, 3, KEY_INK, 'enter')
    )
  }

  // A raised rib stands along the left and the right edge; a line with the name below it crosses the top.
  const rib = Math.max(14, w * 0.057)
  const top = Math.max(16, h * 0.09)
  const size = Math.min(8, Math.max(4.2, w * 0.018))
  const shell =
    housing(0, 0, w, h, '#4A4D50', 4) +
    box(rib, 2, w - 2 * rib, h - 4, { fill: '#424548' }) +
    line(rib, 0.6, rib, h - 0.6, '#1E2022', 0.6) +
    line(w - rib, 0.6, w - rib, h - 0.6, '#1E2022', 0.6) +
    line(rib + w * 0.09, top, w - rib, top, '#A9AFB3', 0.6) +
    label(w - rib - w * 0.04, top + size * 1.25, title, { size, color: INK, anchor: 'end', weight: 600 })

  if (keys !== 'full') return shell + picture(w / 2, h * 0.5, w * 0.7, h * 0.62, Math.min(w, h) * 0.022)

  const { picture: at, digit, key: k, cross, f, fw, cols } = STANDARD_KEYS[count > 16 ? 1400 : count > 10 ? 1000 : 550]
  const kw = k[0] * w
  const kh = k[1] * h
  const column = (i: number) => (digit[0] + i * digit[1]) * w
  const row = (i: number) => (digit[2] + i * digit[3]) * h
  const cursor = (i: number, dy: number, turn: number) =>
    key(column(i), (cross[0] + dy * cross[1]) * h, kw, kh * 0.88, low, turn)
  return (
    shell +
    picture(at[0] * w, at[1] * h, w * 0.53, h * 0.58, Math.min(w, h) * 0.013) +
    each(12, (i) => key(column(i % 3), row(Math.floor(i / 3)), kw, kh, KEY, [...DIGITS, '.', '0', '−'][i] ?? '')) +
    key(column(0), row(4), kw, kh, low, '') +
    arrow(column(0), row(4), kh * 0.19, 3, KEY_INK, 'clear') +
    key((column(1) + column(2)) / 2, row(4), column(2) - column(1) + kw, kh, low, '') +
    arrow((column(1) + column(2)) / 2, row(4), kh * 0.19, 3, KEY_INK, 'enter') +
    cursor(1, -1, 0) +
    cursor(2, 0, 1) +
    cursor(1, 1, 2) +
    cursor(0, 0, 3) +
    each(count, (i) =>
      i < cols * 2
        ? key(
            (f[0] + (i % cols) * f[1]) * w,
            (f[2] + Math.floor(i / cols) * f[3]) * h,
            fw * w,
            kh * 0.9,
            light,
            `F${i + 1}`,
          )
        : // F17 and up of the PanelView 1400 stand in a column before the digits.
          key(column(-1), row(i - cols * 2), kw, kh, light, `F${i + 1}`),
    )
  )
}

const panelView800: Template = ({ w, h, model, lamps }) => {
  // The 4 inch type has four function keys below the picture. The power lamp is at the lower left of all.
  const keys = (model.screen?.inches ?? 7) < 5
  const [sw, sh] = pictureSize(model, w * (keys ? 0.74 : 0.84), h * (keys ? 0.5 : 0.76))
  const x = (w - sw) / 2
  const y = (h - sh) / 2 - (keys ? h * 0.02 : 0)
  const rim = Math.min(4, x * 0.3)
  const lampY = keys ? h * 0.83 : h * 0.9
  const strip = 7 + h * 0.045
  return (
    housing(0, 0, w, h, '#33373B', 5) +
    box(2.6, 2.6, w - 5.2, h - 5.2, { fill: '#3D4246', r: 3.6 }) +
    // The front has a strip with the name along its upper edge and a narrow one along the lower edge.
    seam(2.6, strip, w - 2.6, strip) +
    seam(2.6, h * 0.94, w - 2.6, h * 0.94) +
    box(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, { fill: '#121517', r: 1.6, stroke: '#0B0D0E', sw: 0.4 }) +
    screen(x, y, sw, sh, lamps.power) +
    label(6, strip - 2.6, 'PanelView 800', { size: strip * 0.36, color: INK, weight: 600 }) +
    led(x - rim + 1.6, lampY, lamps.power, 'green', { r: 1.1, name: 'POWER' }) +
    (keys ? each(4, (i) => panelKey(w * (0.2 + i * 0.163), lampY - 6, w * 0.12, 12, '#24282B', `F${i + 1}`, INK)) : '')
  )
}

/** Frame round a picture whose sides bulge a little. */
function bulge(x: number, y: number, w: number, h: number, fill: string, stroke: string) {
  const b = h * 0.035
  return path(
    `M${x + 2} ${y}H${x + w - 2}Q${x + w} ${y} ${x + w + b * 0.3} ${y + b}Q${x + w + b * 1.6} ${y + h / 2} ${x + w + b * 0.3} ${y + h - b}Q${x + w} ${y + h} ${x + w - 2} ${y + h}H${x + 2}Q${x} ${y + h} ${x - b * 0.3} ${y + h - b}Q${x - b * 1.6} ${y + h / 2} ${x - b * 0.3} ${y + b}Q${x} ${y} ${x + 2} ${y}Z`,
    { fill, stroke, sw: 0.4 },
  )
}

/** Name strip above, keys as in 2711P-UM006A p. 16. COMM and FAULT are on the back. */
const panelViewPlus6: Template = ({ w, h, model, lamps, param }) => {
  const full = param<string>('keys', 'none') === 'full'
  const count = param('function_keys', 0)
  const [sw, sh] = pictureSize(model, w * (full ? 0.54 : 0.65), h * 0.66)
  const cx = w * (full ? 0.426 : 0.51)
  const x = cx - sw / 2
  const y = h * 0.495 - sh / 2
  const strip = h * 0.064
  const side = w * (full ? 0.031 : 0.05)
  const size = strip * 0.46
  const tag = model.name.replace('PanelView Plus 6', '').replace('Keypad', '').trim()
  const oval = (mx: number, my: number, kw: number, kh: number, text: string) =>
    box(mx - kw / 2, my - kh / 2, kw, kh, { fill: '#8A9298', r: kh / 2, stroke: '#0F1214', sw: 0.25 }) +
    label(mx, my + kh * 0.17, text, {
      size: kh * 0.48,
      color: '#0F1214',
      anchor: 'middle',
      weight: 600,
      max: kw * 0.8,
    })
  const keys = () => {
    const kw = w * 0.04
    const kh = h * 0.047
    const nx = (i: number) => w * (0.842 + i * 0.0405)
    const ny = (i: number) => h * (0.219 + i * 0.0588)
    // K1 to K12 on the 700, half of them on each side of the picture.
    const soft = count > 10 ? 8 : 6
    const cols = Math.ceil(count / 2) || 1
    const cy = h * 0.722
    const r = w * 0.053
    return (
      each(soft * 2, (i) => {
        const right = i >= soft
        const ky = y + sh * (0.085 + ((i % soft) * 0.83) / (soft - 1))
        const kx = right ? x + sw + w * 0.066 : x - w * 0.06
        const edge = right ? x + sw + 2 : x - 2
        return line(edge, ky, kx, ky, '#8A9298', 0.6) + oval(kx, ky, kw, kh, `K${i + 1}`)
      }) +
      each(count, (i) =>
        oval(
          x + ((i % cols) + 0.5) * (sw / cols),
          h * (0.866 + Math.floor(i / cols) * 0.05),
          Math.min(sw / cols - 1, w * 0.05),
          h * 0.041,
          `F${i + 1}`,
        ),
      ) +
      each(12, (i) => oval(nx(i % 3), ny(Math.floor(i / 3)), kw * 0.92, kh, [...DIGITS, '−', '0', '.'][i] ?? '')) +
      oval(nx(0), ny(4), kw * 0.92, kh, '') +
      arrow(nx(0), ny(4), kh * 0.19, 3, '#0F1214', 'clear') +
      oval(nx(1.5), ny(4), kw * 1.95, kh, '') +
      arrow(nx(1.5), ny(4), kh * 0.19, 3, '#0F1214', 'enter') +
      each(6, (i) =>
        oval(nx(i % 3), ny(5 + Math.floor(i / 3)), kw * 0.92, kh, ['⇥', '⇤', 'SHIFT', 'ESC', 'CTRL', 'ALT'][i] ?? ''),
      ) +
      disc(nx(1), cy, r, { fill: '#2A2E31', stroke: '#0F1214', sw: 0.4 }) +
      each(4, (i) => {
        const [dx, dy] = [
          [0, -1],
          [1, 0],
          [0, 1],
          [-1, 0],
        ][i] as [number, number]
        const [ax, ay] = [nx(1) + dx * r * 0.64, cy + dy * r * 0.64]
        return disc(ax, ay, r * 0.3, { fill: '#8A9298' }) + arrow(ax, ay, r * 0.15, i, '#0F1214')
      })
    )
  }
  return (
    housing(0, 0, w, h, '#3F4448', 6) +
    box(w * 0.024, strip * 0.55, w * 0.952, strip, { fill: '#24282B', stroke: '#6F777D', sw: 0.35, r: 1.2 }) +
    label(w * 0.955, strip * 1.21, `PanelView Plus ${tag}`, { size, color: INK, anchor: 'end', weight: 600 }) +
    box(w * 0.03, strip * 1.62, w * 0.94, h * 0.97 - strip * 1.62, {
      fill: '#33373B',
      stroke: '#1C1F21',
      sw: 0.6,
      r: 2,
    }) +
    bulge(x - side, y - h * 0.035, sw + 2 * side, sh + h * 0.07, '#24282B', '#565D62') +
    box(x - 1, y - 1, sw + 2, sh + 2, { fill: '#101315' }) +
    screen(x, y, sw, sh, lamps.power) +
    (full ? keys() : '')
  )
}

/**
 * Black front with a thin silver edge, shared by the Plus 7 and the 5000. STS and ERR are on the back.
 * `name` stands in the upper strip, below the picture or in the lower strip.
 */
function darkPanel(
  { w, h, model, lamps }: Scene,
  o: { name: string; at?: 'top' | 'picture' | 'foot'; key?: boolean; slim?: boolean },
) {
  const [sw, sh] = pictureSize(model, w * 0.84, h * 0.72)
  const x = (w - sw) / 2
  const y = (h - sh) * 0.47
  const strip = h * 0.068
  // Room between the picture and the lower edge of the panel around it.
  const room = h - strip - y - sh
  const foot = y + sh + room / 2
  const k = Math.min(Math.max(9, w * 0.027), room * 0.56)
  const edge = o.slim ? 0.9 : 1.8
  const size = o.at === 'picture' ? room * 0.24 : strip * 0.5
  const ink = { size, color: '#C9CED1', weight: 600 }
  return (
    housing(0, 0, w, h, '#9EA3A6', 6) +
    box(edge, edge, w - 2 * edge, h - 2 * edge, { fill: '#1F2225', r: 5 }) +
    box(w * 0.024, strip, w * 0.952, h - 2 * strip, { fill: '#181B1D', stroke: '#565D62', sw: 0.45, r: 3 }) +
    path(`M${w * 0.6} ${edge}H${w - edge - 5}L${w * 0.36} ${h - edge}H${w * 0.14}Z`, {
      fill: '#FFFFFF',
      opacity: 0.025,
    }) +
    (o.slim ? bulge(x - w * 0.05, y - h * 0.065, sw + w * 0.1, sh + h * 0.13, '#121517', '#3A4045') : '') +
    box(x - 1.4, y - 1.4, sw + 2.8, sh + 2.8, { fill: '#0C0E10', r: 0.8 }) +
    screen(x, y, sw, sh, lamps.power) +
    (o.at === 'picture'
      ? label(x + sw, y + sh + room * 0.5 + size * 0.36, o.name, { ...ink, anchor: 'end' })
      : o.at === 'foot'
        ? label(w - strip * 0.9, h - strip * 0.36, o.name, { ...ink, anchor: 'end' })
        : label(w * 0.045, strip * 0.72, o.name, ink)) +
    (o.key
      ? // Navigation button.
        box(w / 2 - k * 0.77, foot - k / 2, k * 1.54, k, {
          fill: '#24282B',
          stroke: '#C9CED1',
          sw: 0.35,
          r: k * 0.16,
        }) +
        box(w / 2 - k * 0.4, foot - k * 0.2, k * 0.8, k * 0.4, { stroke: '#E9ECEE', sw: k * 0.05, r: k * 0.1 }) +
        path(
          `M${w / 2 - k * 0.15} ${foot + k * 0.08}L${w / 2} ${foot - k * 0.08}L${w / 2 + k * 0.15} ${foot + k * 0.08}Z`,
          {
            fill: '#E9ECEE',
          },
        )
      : '')
  )
}

/** The 5310 prints its name below the picture, only the 5510 has a navigation button. */
const panelView5000: Template = (s) => {
  const series = s.param<string>('series', '5000')
  return darkPanel(s, {
    name: `PanelView ${series}`,
    ...(series === '5310' ? { at: 'picture' } : { key: true }),
  })
}

const panelViewPlus7: Template = (s) =>
  s.param<string>('edition', '') === 'standard'
    ? darkPanel(s, { name: 'PanelView Plus', at: 'foot', slim: true })
    : darkPanel(s, { name: 'PanelView Plus 7' })

export const rockwell: Record<string, Template> = {
  'rockwell-plc-5': plc5,
  'rockwell-slc-500': slc500,
  'rockwell-micrologix': micrologix,
  'rockwell-micro800': micro800,
  'rockwell-compactlogix-5370': compactLogix5370,
  'rockwell-compactlogix-5380': (s) => compactLogix5380(s),
  'rockwell-compactlogix-5480': compactLogix5480,
  'rockwell-controllogix': (s) => module1756(s),
  'rockwell-guardlogix': (s) => module1756(s, true),
  'rockwell-compact-guardlogix': compactGuardLogix,
  'rockwell-panelview-standard': panelViewStandard,
  'rockwell-panelview-800': panelView800,
  'rockwell-panelview-plus-6': panelViewPlus6,
  'rockwell-panelview-plus-7': panelViewPlus7,
  'rockwell-panelview-5000': panelView5000,
}
