import type { Model } from '../api/types.ts'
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
  led,
  ledColumn,
  line,
  part,
  path,
  portCount,
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  slider,
  statusLed,
  type Template,
  type Terminal,
  terminalLamp,
  terminalLit,
  terminals,
  usb,
  vents,
} from './kit.ts'

const BRICK = '#2B2D30'
const CJ = '#3E4145'
const NJ = '#1F2124'
const NX = '#2A2C2F'
const BLOCK = '#1C1E20'
const INK = '#E8E8E8'
const SOFT = '#A9AFB4'
const PRINT = '#2B2B2B'
const METAL = '#B9BCBE'
const SLIDER = '#E3B505'

/**
 * The kit decides what a lamp means; this adds the colours and the names that only Omron uses.
 * COMM next to RUN belongs to the serial port, which is not read, so only a network port lights it.
 * The link lamp has four names: LINK/ACT, LNK/ACT, L/A and one with the name of its port.
 */
const lampRows = (names: string[], on: Lamps, network = false) =>
  names.map((name): ReturnType<typeof statusLed> => {
    if (name === 'NET ERR') return [name, false, 'red']
    if (/^(L|LNK|LINK|PORT1[AB] LINK)\/A(CT)?$/.test(name)) return [name, on.link, 'yellow']
    const [, lit, color] = statusLed(name, on)
    if (name === 'COMM') return [name, network && lit, 'yellow']
    return [name, lit, color]
  })

/* ---------- Bricks: CPM and CP ---------- */

/** One screw of a barrier block. */
const tile = (cx: number, cy: number, pitch: number, h: number, r: number, cell = '#33373A') =>
  box(cx - pitch * 0.42, cy - h * 0.2, pitch * 0.84, h * 0.4, { fill: cell, r: 0.4 }) +
  disc(cx, cy, r, { fill: METAL, stroke: '#000000', sw: 0.2 }) +
  line(cx - r * 0.65, cy + r * 0.3, cx + r * 0.65, cy - r * 0.3, '#3C4246', 0.5)

interface IoStyle {
  pitch: number
  /** Points of one channel: 12 inputs or 8 outputs. */
  per: number
  color: string
  off?: string
  /** Channels below each other at this distance instead of side by side. */
  row?: number
  /** Names of the channels, left of the lamps. Then the numbers have two digits and stand below the lamps. */
  channels?: string[]
}

/** Input or output lamps with their numbers, which begin again in every channel. */
const ioLamps = (
  x: number,
  y: number,
  count: number,
  side: 'in' | 'out',
  { pitch, per, color, off = '#5E6266', row, channels = [] }: IoStyle,
) =>
  each(count, (i) => {
    const ch = Math.floor(i / per)
    const cx = x + (row ? i % per : i) * pitch + (row ? 0 : ch * 2.4)
    const cy = y + (row ? ch * row : 0)
    return (
      led(cx, cy, false, 'yellow', { w: 1.9, h: 1.2, off, io: [side, i] }) +
      (channels.length
        ? label(cx, cy + 2.9, String(i % per).padStart(2, '0'), { size: 1.5, color, anchor: 'middle' })
        : label(cx, cy - 1.3, String(i % per), { size: 1.5, color, anchor: 'middle' }))
    )
  }) +
  each(Math.min(channels.length, Math.ceil(count / per)), (ch) =>
    label(x - 8.1, y + ch * (row ?? 0) + 2.9, channels[ch]!, { size: 1.5, color }),
  )

/** One row of terminals: the printed names and the centre of each. */
interface Row {
  names: string[]
  at: number[]
}

const from = (first: number, pitch: number, names: string[]): Row => ({
  names,
  at: names.map((_, i) => first + i * pitch),
})

const fill = (names: string[], count: number) => [...names, ...Array(Math.max(count - names.length, 0)).fill('NC')]

/** Supply and inputs: odd numbers above, even numbers below. Free screws are NC. */
const inputNames = (count: number, free: [number, number], below = 'LG'): [string[], string[]] => {
  const numbers = (odd: number) =>
    Array.from({ length: Math.floor(count / 2) }, (_, i) => String((i * 2 + odd) % 12).padStart(2, '0'))
  return [fill(['L1', 'L2/N', 'COM', ...numbers(1)], free[0]), fill([below, 'PE', ...numbers(0)], free[1])]
}

/** Outputs by their count. The commons lie between them, so there is no simple rule. */
const OUTPUTS: Record<number, [string, string]> = {
  4: ['+ 00 01 02', '− COM COM COM 03'],
  6: ['+ 00 01 02 04 05 NC', '− COM COM COM 03 COM NC'],
  8: ['+ 00 01 02 04 05 07', '− COM COM COM 03 COM 06'],
  12: ['+ 00 01 02 04 05 07 00 02', '− COM COM COM 03 COM 06 COM 01 03'],
  16: ['+ 00 01 02 03 04 06 00 01 03 04 06', '− COM COM COM COM 05 07 COM 02 COM 05 07'],
  24: [
    '+ 00 01 02 04 05 07 00 02 04 05 07 00 02 04 05 07',
    '− COM COM COM 03 COM 06 COM 01 03 COM 06 COM 01 03 COM 06',
  ],
}
const outputNames = ([upper, lower]: [string, string], free: [number, number] = [0, 0]): [string[], string[]] => [
  fill(upper.split(' '), free[0]),
  fill(lower.split(' '), free[1]),
]

/** LG and PE are printed as ground signs, LG under an arc and PE in a circle. Fonts lack them, so they are drawn. */
const terminalName = (x: number, y: number, name: string, size: number, color: string, max: number) =>
  name === 'LG' || name === 'PE'
    ? group(
        x,
        y - size * 0.36,
        path('M0 -0.9V0.1M-0.9 0.1H0.9M-0.55 0.45H0.55M-0.2 0.8H0.2', { stroke: color, sw: 0.2 }) +
          (name === 'PE'
            ? disc(0, 0, 1.15, { stroke: color, sw: 0.18 })
            : path('M-1.1 0.1A1.1 1.1 0 0 1 1.1 0.1', { stroke: color, sw: 0.18 })),
      )
    : label(x, y, name, { size, color, anchor: 'middle', max })

/** Lamps by channel and number, where the terminals skip some numbers. */
type Order = Record<'in' | 'out', string[]>

/**
 * The names between a terminal block and the face, in two rows like the terminals. Where `lamp` is
 * given, the number of an input or output is its lamp.
 */
const nameRows = (
  rows: Row[],
  y: number,
  gap: number,
  s: { size: number; color: string; lamp?: 'in' | 'out'; order?: Order },
) =>
  rows
    .map(({ names, at }, r) => {
      const cy = y + r * gap
      const pitch = (at[1] ?? 0) - (at[0] ?? 0)
      let [channel, last] = [0, -1]
      return names
        .map((name, i) => {
          const x = at[i] ?? 0
          if (!s.lamp || !/^\d\d$/.test(name)) return terminalName(x, cy, name, s.size, s.color, pitch * 0.9)
          // The numbers of a row grow within a channel and start again in the next one.
          if (Number(name) <= last) channel++
          last = Number(name)
          const index = s.order?.[s.lamp].indexOf(`${channel}.${name}`) ?? channel * (s.lamp === 'in' ? 12 : 8) + last
          const io: Terminal = [s.lamp, index]
          const wide = s.size * 1.5
          return terminalLamp(
            io,
            box(x - wide / 2, cy - s.size * 0.95, wide, s.size * 1.2, { fill: '#17191B', r: 0.3 }) +
              label(x, cy, name, { size: s.size, color: terminalLit(io) ? LED.yellow : SOFT, anchor: 'middle' }),
          )
        })
        .join('')
    })
    .join('')

const cross = (cx: number, cy: number, r: number) =>
  disc(cx, cy, r, { fill: METAL, stroke: '#000000', sw: 0.2 }) +
  line(cx - r * 0.55, cy - r * 0.55, cx + r * 0.55, cy + r * 0.55, '#3C4246', 0.5) +
  line(cx - r * 0.55, cy + r * 0.55, cx + r * 0.55, cy - r * 0.55, '#3C4246', 0.5)

/**
 * Barrier block of a CPM: both rows of screws, one contact each, counted from the upper left. The block
 * reaches over the screws that hold it, and `under` below the centres of the lower row.
 */
function barrier(rows: [Row, Row], cy: [number, number], pitch: number, fixed: number[] = [], under = 5) {
  const first = Math.min(...rows.map((r) => (r.at[0] ?? 0) - pitch * 0.65), ...fixed.map((x) => x - 3.2))
  const last = Math.max(...rows.map((r) => (r.at.at(-1) ?? 0) + pitch * 0.65), ...fixed.map((x) => x + 3.2))
  let n = 0
  return part(
    'terminals',
    box(first, cy[0] - 5, last - first, cy[1] - cy[0] + 5 + under, {
      fill: BLOCK,
      r: 0.6,
      stroke: '#000000',
      sw: 0.25,
    }) +
      rows
        .map((row, r) =>
          row.at
            .map((x) =>
              contact(
                n++,
                box(x - pitch * 0.45, cy[r]! - 4.4, pitch * 0.9, r ? 3.8 + under : 8.8, { fill: '#33373A', r: 0.4 }) +
                  cross(x, cy[r]!, 2.6),
              ),
            )
            .join(''),
        )
        .join(''),
  )
}

/** Ears for the mounting screws. They stand out 10 mm, of which the picture shows the beginning. */
const ears = (w: number, h: number, fill: string, count = 4) =>
  each(4, (i) =>
    // The two narrow bodies have one ear at the upper left and one at the lower right.
    count < 4 && (i === 1 || i === 2)
      ? ''
      : box(i % 2 ? w - 9.8 : 0, i > 1 ? h - 1.4 : -2.6, 9.8, 4, { fill, r: 0.8, stroke: '#000000', sw: 0.25 }),
  )

/** Slides that hold the body on the rail. Their ends stand out at the bottom. */
const feet = (at: number[], h: number, width: number) =>
  at.map((x) => box(x, h - 0.6, width, 2.2, { fill: '#17181A', r: 0.5 })).join('')

/** Places on CPM1A by width: L1, N, COM above, LG, earth, 00 below, + and − of the outputs, slides on the rail. */
const CPM1A: Record<
  number,
  { above: number[]; below: number[]; pitch: number; out: [number, number]; feet: number[] }
> = {
  66: { above: [10.8, 22.5, 33.2], below: [16.1, 27.9, 36.8], pitch: 7.8, out: [26.4, 22.4], feet: [27.2] },
  86: { above: [10.8, 21.6, 30.5], below: [15.5, 26.8, 34.5], pitch: 7.5, out: [25.4, 21.5], feet: [36.8] },
  130: { above: [19.2, 31.2, 40.3], below: [25, 36.4, 44.1], pitch: 7.46, out: [34.6, 30.8], feet: [33.2, 87.6] },
  150: { above: [19.8, 31, 40.6], below: [25.1, 36.6, 44.4], pitch: 7.62, out: [30.2, 26.4], feet: [35.4, 104.4] },
}

const cpm1a: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 6
  const dq = model.digital_outputs ?? 4
  const place = CPM1A[w] ?? CPM1A[130]!
  const ink = { size: 1.6, color: PRINT }
  const io = { pitch: w < 80 ? 5.2 : 4.28, color: PRINT, off: '#8D908C', row: 5 }
  const [above, below] = inputNames(di, [0, 0])
  const row = (names: string[], [a = 0, b = 0, c = 0]: number[]): Row => ({
    names,
    at: names.map((_, i) => (i < 2 ? [a, b][i]! : c + (i - 2) * place.pitch)),
  })
  const inputs: [Row, Row] = [row(above, place.above), row(below, place.below)]
  // The 40-point type numbers its outputs like two blocks of eight.
  const names = outputNames(
    dq === 16 ? ['+ 00 01 02 04 05 07 00 02 04 05 07', '− COM COM COM 03 COM 06 COM 01 03 COM 06'] : OUTPUTS[dq]!,
  )
  const outputs: [Row, Row] = [from(place.out[0], place.pitch, names[0]), from(place.out[1], place.pitch, names[1])]
  const tag = (y: number, text: string) =>
    box(23.4, y - 2.9, 5.2, 2.9, { fill: PRINT, r: 0.4 }) +
    label(26, y - 0.7, text, { size: 2, color: '#D8D7CF', anchor: 'middle', weight: 600 })
  const slim = w < 80
  const two = di > 12
  const right = w < 100 ? 64 : w - 39.5
  const out = two ? 54.5 : 59
  return (
    ears(w, h, '#BDBCB4', w < 100 ? 2 : 4) +
    feet(place.feet, h, 10.6) +
    housing(0, 0, w, h, '#D8D7CF') +
    // The upper block ends close below its screws; the names follow at once.
    barrier(inputs, [5.3, 14.7], place.pitch, [], 3.6) +
    barrier(outputs, [74.8, 84.2], place.pitch) +
    nameRows(inputs, 20.5, 2.6, ink) +
    line(inputs[0].at[0]! - 2.4, 21.3, inputs[0].at.at(-1)! + 4, 21.3, PRINT, 0.15) +
    nameRows(outputs, 66.6, 2.4, ink) +
    line(outputs[1].at[0]! - 3, 67.1, outputs[0].at.at(-1)! + 4, 67.1, PRINT, 0.15) +
    // Panel with the two adjusters and the port for the programming cable under its cover.
    box(1.8, 24.4, 19, 40, { fill: '#CBCAC1', r: 1, stroke: '#8B8A82', sw: 0.3 }) +
    each(2, (i) => dial(8.8 + i * 7.4, 28, 1.9, i ? 40 : -30) + label(8.8 + i * 7.4, 32.6, String(i), ink)) +
    cover(3.4, 34, 12.4, 28.6, '#BDBCB4') +
    box(6.2, 38, 6.8, 18, { stroke: '#8B8A82', sw: 0.3, r: 0.6 }) +
    box(7.6, 58.8, 4, 1.2, { fill: '#8B8A82', r: 0.5 }) +
    tag(29, 'IN') +
    ioLamps(31.4, 29, di, 'in', { ...io, per: 12, channels: ['0CH', '1CH'] }) +
    lampRows(param('leds', ['PWR', 'RUN', 'ERR/ALM', 'COMM']), lamps)
      .map(([name, lit, color], i) => {
        const x = 27.2 + Math.floor(i / 2) * 12.2
        const y = (slim ? 45.5 : 41.8) + (i % 2) * 4.2
        return (
          led(x, y, lit, color, { w: 2.8, h: 1.6, off: '#8D908C', name }) +
          label(x + 2.2, y + 0.8, name, { size: 2.1, color: PRINT, max: 9 })
        )
      })
      .join('') +
    tag(out, 'OUT') +
    ioLamps(31.4, out, dq, 'out', { ...io, per: 8, channels: ['10CH', '11CH'] }) +
    (slim
      ? label(27.4, 40, 'SYSMAC', { size: 3, color: PRINT }) +
        label(41.2, 40, 'CPM1A', { size: 3.6, color: PRINT, weight: 700 }) +
        label(w - 5, 36.4, model.name.replace('CPM1A-', ''), { size: 1.9, color: PRINT, anchor: 'end' })
      : label(right, 40, 'SYSMAC', { size: 3, color: PRINT }) +
        label(right, 44.6, 'CPM1A', { size: 4.6, color: PRINT, weight: 700 }) +
        label(right, 48.4, model.name.replace('CPM1A-', ''), { size: 2.2, color: PRINT })) +
    (param('expansion', false)
      ? cover(w - 17.4, 28.2, 16.6, 34, '#CBCAC1') +
        label(w - 9, 66.8, 'EXP', { size: 2.1, color: PRINT, anchor: 'middle' })
      : '')
  )
}

/** Places on CPM2A by width: first screw of each row, the fixing screws, the panel with the port, slides on the rail. */
const CPM2A: Record<
  number,
  { pitch: number; in: number[]; out: number[]; fixed: [number, number][]; port: number; feet: number[] }
> = {
  130: {
    pitch: 8.5,
    in: [14.1, 18.2],
    out: [45, 40.8],
    fixed: [
      [10, 15.6],
      [115.8, 6],
      [36.6, 74.8],
      [121, 74.8],
    ],
    port: 88,
    feet: [30.4, 93.2],
  },
  150: {
    pitch: 8.45,
    in: [13.9, 18.1],
    out: [40.6, 44.7],
    fixed: [
      [10, 15.6],
      [136.4, 15.6],
      [36.5, 84.4],
      [140.4, 74.8],
    ],
    port: 86.6,
    feet: [30.6, 113.4],
  },
  195: {
    pitch: 8.2,
    in: [14.3, 18.4],
    out: [45.8, 41.6],
    fixed: [
      [10.2, 15.6],
      [182.2, 15.6],
      [37.8, 74.8],
      [180.6, 84.4],
    ],
    port: 84,
    feet: [35.4, 150.8],
  },
}

const cpm2a: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 12
  const dq = model.digital_outputs ?? 8
  const place = CPM2A[w] ?? CPM2A[130]!
  const p = place.port
  const ink = { size: 1.7, color: PRINT }
  const row = (first: number, names: string[]) => from(first, place.pitch, names)
  // The 20-point type has the terminal blocks of the 30-point type. The rest of the screws is free.
  const [above, below] = inputNames(di, w === 130 ? [12, 12] : [0, 0])
  const [upper, lower] = outputNames(OUTPUTS[dq]!, w === 130 ? [9, 10] : [0, 0])
  const inputs: [Row, Row] = [row(place.in[0]!, above), row(place.in[1]!, below)]
  const outputs: [Row, Row] = [row(place.out[0]!, upper), row(place.out[1]!, lower)]
  const three = di > 24
  const io = { pitch: 4.3, color: PRINT, off: '#7F837F', row: 4.6 }
  const held = place.fixed.map(([x]) => x)
  const tag = (y: number, text: string) =>
    box(23.4, y - 2.9, 6, 3, { fill: PRINT, r: 0.4 }) +
    label(26.4, y - 0.6, text, { size: 2.1, color: '#D3D5CF', anchor: 'middle', weight: 600 })
  const exp = w === 130 ? 11.2 : 15.4
  const name = three ? 119.6 : 24
  return (
    ears(w, h, '#A6A8A2') +
    feet(place.feet, h, 12) +
    housing(0, 0, w, h, '#B9BBB5') +
    barrier(inputs, [6, 15.6], place.pitch, held.slice(0, 2)) +
    barrier(outputs, [74.8, 84.4], place.pitch, held.slice(2)) +
    place.fixed
      .map(([x, y]) => disc(x, y, 2.6, { fill: '#26282A', stroke: '#000000', sw: 0.2 }) + screw(x, y, 2, 45))
      .join('') +
    box(1, 20.6, w - 2, 49.2, { fill: '#C6C8C2', r: 0.8, stroke: '#6F726E', sw: 0.25 }) +
    nameRows(inputs, 22.8, 2.5, ink) +
    line(9.6, 23.3, inputs[1].at.at(-1)! + 4, 23.3, PRINT, 0.15) +
    nameRows(outputs, 66.8, 2.5, ink) +
    line(36, 67.3, Math.max(outputs[0].at.at(-1)!, outputs[1].at.at(-1)!) + 4, 67.3, PRINT, 0.15) +
    // Adjusters and the port for the programming cable under its cover.
    box(2.5, 26.4, 19.6, 40, { fill: '#AFB1AB', r: 1, stroke: '#767973', sw: 0.3 }) +
    each(
      2,
      (i) =>
        dial(8.7 + i * 8, 30, 1.9, i ? 40 : -30) + label(8.7 + i * 8, 34.4, String(i), { ...ink, anchor: 'middle' }),
    ) +
    (param('peripheral_port', true)
      ? cover(4, 35.8, 13, 29, '#A6A8A2') +
        box(7, 40, 7, 18, { stroke: '#767973', sw: 0.3, r: 0.6 }) +
        box(8.5, 60.6, 4, 1.4, { fill: '#767973', r: 0.5 }) +
        label(4.6, 69.2, 'PERIPHERAL', { size: 1.9, color: PRINT, max: 14 })
      : '') +
    cover(3.4, 71.6, 25.6, 16, '#AFB1AB') +
    box(6, 78.6, 20, 2.4, { stroke: '#767973', sw: 0.3 }) +
    label(6, 76.6, 'BATTERY', { size: 1.9, color: PRINT }) +
    tag(30.4, 'IN') +
    ioLamps(32, 30.4, di, 'in', { ...io, per: 12, channels: ['0CH', '1CH', '2CH'] }) +
    lampRows(param('leds', ['PWR', 'RUN', 'COMM', 'ERR/ALM']), lamps)
      .map(([text, lit, color], i) => {
        const x = [25.2, 36.6, 48, 62][i] ?? 25.2
        return (
          led(x, 45.2, lit, color, { w: 2.8, h: 1.6, off: '#7F837F', name: text }) +
          label(x + 2.4, 46, text, { size: 2.2, color: PRINT })
        )
      })
      .join('') +
    tag(50.6, 'OUT') +
    ioLamps(32, 50.6, dq, 'out', { ...io, per: 8, channels: ['10CH', '11CH', '12CH'] }) +
    label(name, three ? 45.6 : 41.8, 'SYSMAC', { size: 3, color: PRINT }) +
    label(name + 13.4, three ? 45.6 : 41.8, 'CPM2A', { size: 4, color: PRINT, weight: 700 }) +
    label(name + 28, three ? 45.6 : 41.8, model.name.replace('CPM2A-', ''), { size: 2.1, color: PRINT }) +
    // The switch chooses between the settings of the program and the standard ones of the port.
    box(p, 27.4, 26, 35.4, { fill: '#D3D5CF', r: 0.8, stroke: '#4F524E', sw: 0.35 }) +
    line(p + 8.4, 27.4, p + 8.4, 62.8, '#4F524E', 0.3) +
    slider(p + 3, 40.6, 2.8, 9.4, 1) +
    label(p + 5.2, 38.6, 'ON', { size: 2.1, color: PRINT, rotate: -90 }) +
    label(p + 5.2, 57, 'OFF', { size: 2.1, color: PRINT, rotate: -90 }) +
    each(portCount(model, 'rs232'), () => uprightDsub(p + 17, 45)) +
    label(p - 1.2, 62.4, 'PORT', { size: 2.2, color: PRINT, anchor: 'end' }) +
    each(
      portCount(model, 'expansion'),
      () =>
        cover(w - exp - 0.4, 28.6, exp, 34.4, '#AFB1AB') +
        label(w - exp / 2 - 0.4, 66.6, 'EXP', { size: 2.1, color: PRINT, anchor: 'middle' }),
    )
  )
}

/** 9-pin port that stands upright with pin 1 at the upper left. */
const uprightDsub = (cx: number, cy: number, length = 31) =>
  group(cx - (12.5 * length) / 62, cy + length / 2, dsub(0, 0, 9, { length }), -90)

/** Printed name plate in the free part of a face. */
const plate = (x: number, y: number, w: number, model: Model) =>
  w < 14
    ? ''
    : box(x, y, w, 9, { fill: '#25272A', r: 0.8, stroke: '#000000', sw: 0.2 }) +
      label(x + w / 2, y + 5.6, model.order_code ?? model.name, {
        size: 2.5,
        color: SOFT,
        anchor: 'middle',
        max: w - 3,
      })

/** Hinged see-through cover over the screws, from `x` to the right side of the body. */
const smoked = (w: number, y: number, x = 2) =>
  box(x, y - 0.4, w - x - 2, 14.8, { fill: '#0C0E10', r: 0.8, opacity: 0.5 }) +
  box(x + 0.4, y, w - x - 2.8, 0.5, { fill: '#FFFFFF', opacity: 0.3 }) +
  box(x, y - 0.4, w - x - 2, 14.8, { stroke: '#6A7076', sw: 0.3, r: 0.8, opacity: 0.7 }) +
  box((w + x) / 2 - 7, y + 5.6, 12, 2.4, { fill: '#0C0E10', r: 1.2, opacity: 0.6 })

/** Block with a screw above or below each printed name, one contact each, for under a see-through cover. */
const screwsAt = (rows: Row[], x: number, y: number, w: number) => {
  let n = 0
  return part(
    'terminals',
    box(x, y, w, 14, { fill: BLOCK, r: 0.6, stroke: '#000000', sw: 0.25 }) +
      rows
        .map(({ at }, r) => {
          const pitch = (at[1] ?? 0) - (at[0] ?? 0)
          return at
            .map((cx) => contact(n++, tile(cx, y + (r ? 10.36 : 3.78), pitch, 14, Math.min(pitch * 0.29, 2.38))))
            .join('')
        })
        .join(''),
  )
}

/** The dark strip between a covered terminal block and the face, with the names of the terminals. */
const strip = (x: number, y: number, w: number, h = 6.2) =>
  box(x, y, w, h, { fill: '#17191B', r: 0.3, stroke: '#000000', sw: 0.2 })

/** IN or OUT in a small frame. */
const tag = (x: number, y: number, text: string) =>
  box(x, y - 2.2, text.length * 1.3 + 2, 3, { stroke: SOFT, sw: 0.25, r: 0.5 }) +
  label(x + text.length * 0.65 + 1, y, text, { size: 1.9, color: SOFT, anchor: 'middle' })

/** Both rows of names between `x` and `right`. The lower row stands half a step to the side. */
const pair = ([upper, lower]: [string[], string[]], x: number, right: number, shift: 1 | -1): [Row, Row] => {
  const pitch = (right - x) / (Math.max(upper.length, lower.length) + 0.5)
  const first = x + pitch * (shift < 0 ? 1 : 0.5)
  return [from(first, pitch, upper), from(first + (shift * pitch) / 2, pitch, lower)]
}

/** Terminals of CP1E and CP2E by their count of inputs. The commons of the 14 and 20-point types are few. */
const cpNames = (di: number, dq: number): { inputs: [string[], string[]]; outputs: [string[], string[]] } => ({
  inputs: inputNames(di, di > 12 ? [0, di === 18 ? 12 : 0] : di > 6 ? [9, 8] : [0, 0], di > 12 ? 'LG' : 'NC'),
  outputs:
    di > 12
      ? outputNames(OUTPUTS[dq]!)
      : di > 6
        ? outputNames(
            dq > 6
              ? ['00 01 02 03 04 05 07', 'COM COM NC COM NC COM 06']
              : ['00 01 02 03 04 05', 'COM COM NC COM NC COM'],
            [7, 7],
          )
        : outputNames(['00 01 02 03', 'COM COM NC COM NC']),
})

/** Middle of both terminal blocks of CP1E and its rail slides, by the width of the body. */
const CP1E: Record<number, { in: number; out: number; feet: number[] }> = {
  66: { in: 36.5, out: 43, feet: [27] },
  86: { in: 47.8, out: 53.5, feet: [37.6] },
  130: { in: 76.2, out: 85.9, feet: [30.4, 87] },
  150: { in: 85.4, out: 94.4, feet: [31.7, 107] },
  195: { in: 108.6, out: 114, feet: [32.4, 153] },
}
const CP1E_PITCH = 7.64

/** Both rows of a block around its middle. The lower row stands half a step to the side. */
const centred = ([upper, lower]: [string[], string[]], middle: number, shift: 1 | -1): [Row, Row] => {
  const half = (shift * CP1E_PITCH) / 2
  const last = Math.max((upper.length - 1) * CP1E_PITCH, half + (lower.length - 1) * CP1E_PITCH)
  const first = middle - (Math.min(half, 0) + last) / 2
  return [from(first, CP1E_PITCH, upper), from(first + half, CP1E_PITCH, lower)]
}

/** Upright strip left of the option slots: the status lamps with their names below them. */
const lampStrip = (leds: string[], lamps: Scene['lamps']) =>
  path('M24.3 25.9H33.9V58.4L31.4 60.9H24.3Z', { fill: '#17191B' }) +
  lampRows(leds, lamps)
    .map(
      ([name, lit, color], i) =>
        led(29.1, 28 + i * 5.3, lit, color, { w: 2.4, h: 1.4, name }) +
        label(29.1, 30.9 + i * 5.3, name, { size: 1.7, color: INK, anchor: 'middle', max: 8.6 }),
    )
    .join('')

/** Lid over the place of an option board, with a clip above and below. */
const lid = (x: number, y = 27.4) =>
  cover(x, y, 36.1, 36.3, '#3A3D41', 0.8) +
  each(2, (i) =>
    box(x + 9.4, y + (i ? 33 : -0.4), 17.4, 3.6, { fill: '#1A1C1E', r: 0.5, stroke: '#000000', sw: 0.2 }),
  ) +
  each(18, (i) => disc(x + 6 + (i % 6) * 4.8, y + 18.4 + Math.floor(i / 6) * 4.8, 1, { fill: '#1A1C1E' }))

/** Narrow cover of the connector for expansion units at the right edge. */
const expCover = (w: number) =>
  cover(w - 9, 27.2, 8.7, 36.2, '#3F4347') + label(w - 4.7, 31, 'EXP', { size: 1.9, color: SOFT, anchor: 'middle' })

/** Left and right end of a block, a little beyond its outer screws. */
const ends = (rows: [Row, Row], pitch: number): [number, number] => [
  Math.min(...rows.map((r) => r.at[0] ?? 0)) - pitch * 0.65,
  Math.max(...rows.map((r) => r.at.at(-1) ?? 0)) + pitch * 0.65,
]

/** Both terminal blocks of a CP1 with the names on their inner edge, where the numbers are the lamps. */
const bothBlocks = (above: [Row, Row], below: [Row, Row], pitch: number, h: number, order?: Order) => {
  const names = (rows: [Row, Row], y: number, lamp: 'in' | 'out') => {
    const [left, right] = ends(rows, pitch)
    return strip(left, y, right - left, 6.5) + nameRows(rows, y + 2.6, 2.8, { size: 1.8, color: SOFT, lamp, order })
  }
  // OUT is printed where one of the rows begins later.
  const lower = (below[1].at[0] ?? 0) > (below[0].at[0] ?? 0)
  return (
    barrier(above, [5.3, 14], pitch) +
    label(ends(above, pitch)[0] + 0.8, 14.8, 'IN', { size: 2.3, color: SOFT }) +
    names(above, 19.4, 'in') +
    barrier(below, [h - 14, h - 5.3], pitch) +
    label(ends(below, pitch)[0] + 0.4, h - (lower ? 4.5 : 13.2), 'OUT', { size: 2.1, color: SOFT, max: 4 }) +
    names(below, h - 25.9, 'out')
  )
}

/** Dials that are one thing to look up. `dial` of the kit marks each of them on its own. */
const dials = (list: number[][], names = '') =>
  part(
    'switch',
    list
      .map(
        ([x = 0, y = 0, r = 2, turn = 0]) =>
          disc(x, y, r, { fill: '#1B2024' }) +
          disc(x, y, r * 0.86, { fill: '#D9DDE0', stroke: '#000000', sw: 0.2 }) +
          group(x, y, box(-r * 0.12, -r * 0.8, r * 0.24, r * 1.6, { fill: '#2B3237', r: 0.15 }), turn),
      )
      .join('') + names,
  )

/** CP1E. The doors on the left stand open, so that the USB port and the adjusters are seen. */
const cp1e: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const slim = w < 100
  if (/[EN]\d+S/.test(model.name)) return slim ? cp1eNarrow(s) : cp1eStanding(s)
  const serial = portCount(model, 'rs232') > 0
  const dq = model.digital_outputs ?? 6
  const place = CP1E[w] ?? CP1E[150]!
  const { inputs, outputs } = cpNames(model.digital_inputs ?? 8, dq)
  const above = centred(inputs, place.in, 1)
  // The commons of the 40-point type stand half a step to the right of the numbers.
  const below = centred(outputs, place.out, dq === 16 ? 1 : -1)
  const [series = '', type = ''] = model.name.split('-')
  const door = slim ? 28.4 : 30.6
  const bay = slim ? 45.2 : 37.6
  const slots = serial ? param('option_slots', 0) : w < 80 ? 0 : slim ? 1 : 2
  const named = serial ? label(10.8, slim ? 85 : 24, 'BATTERY', { size: 1.9, color: SOFT, anchor: 'middle' }) : ''
  const flap = slim
    ? cover(0.4, 64, 20.2, 24.2, '#313438', 0.6)
    : cover(0.6, 1.6, 20.4, 25.2, '#313438', 0.6) + label(2.4, 5.4, 'SYSMAC', { size: 2, color: SOFT })
  return (
    ears(w, h, '#1A1C1E', slim ? 2 : 4) +
    feet(place.feet, h, 11) +
    housing(0, 0, w, h, BRICK, 1.2) +
    bothBlocks(above, below, CP1E_PITCH, h) +
    (serial ? part('battery', flap + named) : flap) +
    label(slim ? 1.4 : 2.4, 9.8, series, { size: 3.8, color: INK, weight: 700, max: 9.8 }) +
    label(slim ? 1.4 : 2.4, 13.2, type, { size: 2.1, color: SOFT, max: 9.8 }) +
    recess(0.4, door, 22.8, 32.4, '#141618') +
    label(5.2, door + 7.6, 'USB', { size: 2.2, color: SOFT, anchor: 'middle' }) +
    usb(8.6, door + 1.8, 'b') +
    dials(
      [0, 1].map((i) => [6.6, door + 20 + i * 7.6, 2.2, i ? 30 : -40]),
      each(2, (i) => label(10.2, door + 20.7 + i * 7.6, String(i), { size: 1.9, color: SOFT })),
    ) +
    each(3, (i) => box(13.4, door + 17.4 + i * 4.4, 7.4, 3.2, { fill: '#25272A', r: 0.3 })) +
    lampStrip(param('leds', []), lamps) +
    (serial
      ? cover(bay, 27.4, 36.1, 36.3, '#3A3D41', 0.8) +
        led(bay + 8, 34.6, false, 'yellow', { w: 2.4, h: 1.4, name: 'COMM' }) +
        label(bay + 10.4, 35.3, 'COMM', { size: 1.9, color: INK }) +
        dsub(bay + 2.5, 44.6, 9) +
        each(slots, (i) => lid(bay + 40.1 * (i + 1)))
      : each(slots, (i) => lid(bay + 40.1 * i))) +
    (slim
      ? plate(38, 41, slots || serial ? 0 : w - 42, model)
      : plate(117, 41, Math.min(w - 129, 46), model) + expCover(w))
  )
}

/** Inputs or outputs of an S type as round lamps, each channel in its own row with its name before it. */
const channelRows = (side: 'in' | 'out', count: number, x: number, y: number, step: number) => {
  const per = side === 'in' ? 12 : 8
  return (
    each(count, (i) =>
      led(x + (i % per) * step, y + Math.floor(i / per) * step, false, 'yellow', {
        r: 0.85,
        off: '#6A7076',
        io: [side, i],
      }),
    ) +
    each(Math.ceil(count / per), (ch) =>
      label(x - 1.1, y + 0.5 + ch * step, `${side === 'in' ? '0' : '10'}${ch}CH`, {
        size: 1.3,
        color: SOFT,
        anchor: 'end',
      }),
    )
  )
}

/**
 * CP1E with an S in its name: the ports stand below each other on the left, and all lamps are on one
 * panel. The S1 types also have an RS-485 port with the switch of its terminating resistor, the E types
 * neither a battery nor a serial port.
 */
const cp1eStanding: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 18
  const dq = model.digital_outputs ?? 12
  const rs232 = portCount(model, 'rs232')
  const rs485 = portCount(model, 'rs485')
  const { inputs, outputs } = cpNames(di, dq)
  const above = pair(inputs, 31, w - 7, 1)
  // The commons of the 40-point type stand half a step to the right of the numbers, all others to the left.
  const below = pair(outputs, 49.4, w - 7, dq === 16 ? 1 : -1)
  const [rowsIn, rowsOut] = [Math.ceil(di / 12), Math.ceil(dq / 8)]
  const [first, step] = [36, 3.05]
  const out = first + rowsIn * step
  const end = out + rowsOut * step
  const ink = { size: 1.6, color: SOFT }
  const small = { size: 1.5, color: SOFT }
  return (
    feet([34, w * 0.75], h, 8) +
    housing(0, 0, w, h, BRICK, 1.2) +
    screwsAt(above, 26, 1.4, w - 31) +
    smoked(w - 3, 1.4, 25.4) +
    screwsAt(below, 45, h - 15.4, w - 50) +
    smoked(w - 3, h - 15.4, 44.4) +
    strip(30, 19, w - 35.6) +
    nameRows(above, 21.6, 2.7, ink) +
    strip(47.4, 65.4, w - 53) +
    nameRows(below, 68, 2.7, ink) +
    (rs232
      ? part(
          'battery',
          cover(0.6, 0.6, 22, 24.2, '#313438') +
            path('M10.6 3.8h2l-1 -1.8z', { fill: SOFT }) +
            label(11.6, 7.4, 'BATTERY', { size: 2.2, color: SOFT, anchor: 'middle' }),
        )
      : cover(0.6, 0.6, 22, 24.2, '#313438')) +
    recess(0.6, 27, 22.6, 23, '#141618') +
    label(3, 30.4, 'SYSMAC CP1E', { size: 2.3, color: SOFT, max: 18 }) +
    usb(5.6, 33, 'b') +
    label(11.6, 48, 'PERIPHERAL', { size: 2, color: SOFT, anchor: 'middle', max: 15 }) +
    each(
      rs232,
      () =>
        recess(0.8, 51.6, 21.2, 37, '#1D1F21') +
        uprightDsub(10.9, 70.3) +
        label(20.6, 70.3, 'RS-232C', { size: 1.7, color: SOFT, anchor: 'middle', rotate: -90 }),
    ) +
    each(
      rs485,
      () =>
        label(26.6, 74, 'ON', { size: 1.7, color: SOFT, anchor: 'middle' }) +
        slider(24.8, 75.8, 3.6, 10, 1) +
        terminals(30.6, 75.4, 3, {
          pitch: 3.47,
          height: 12.4,
          type: 'push',
          color: '#5C6166',
          names: ['A-', 'B+', 'FG'],
          nameColor: INK,
        }) +
        label(35.8, 72.2, 'RS-485', { size: 1.7, color: SOFT, anchor: 'middle' }),
    ) +
    cover(25.3, 28, 65.4, 34, '#3A3D41', 1.6) +
    box(26.6, 29.4, 62.8, 31, { fill: '#222528', r: 1 }) +
    ledColumn(36.9, first, step, lampRows(param('leds', []), lamps), {
      size: 1.8,
      r: 0.85,
      off: '#6A7076',
      color: INK,
      side: 'left',
    }) +
    // A line above, between and below the two groups, and the numbers once under all of them.
    each(3, (i) => {
      const y = [first, out, end][i]! - step / 2
      return line(38.6, y, 84.4, y, SOFT, 0.15)
    }) +
    tag(38.6, first + 2.2, 'IN') +
    channelRows('in', di, 49.2, first, step) +
    tag(37.9, out + 2.2, 'OUT') +
    channelRows('out', dq, 49.2, out, step) +
    each(12, (i) => label(49.2 + i * step, end + 1, String(i).padStart(2, '0'), { ...small, anchor: 'middle' })) +
    plate(95, 40, Math.min(w - 108, 46), model) +
    cover(w - 9.4, 27, 9, 36, '#3F4347') +
    label(w - 5, 30.6, 'EXP', { size: 1.9, color: SOFT, anchor: 'middle' })
  )
}

/** CP1E-E14S and -E20S. The only door is at the lower left, so the USB port is drawn there. */
const cp1eNarrow: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 12
  const { inputs, outputs } = cpNames(di, model.digital_outputs ?? 8)
  const pitch = 7.6
  const above: [Row, Row] = [from(17.3, pitch, inputs[0]), from(21.1, pitch, inputs[1])]
  const below: [Row, Row] = [from(32.5, pitch, outputs[0]), from(28.7, pitch, outputs[1])]
  const step = 3
  const ink = { size: 1.6, color: SOFT }
  return (
    ears(w, h, '#1A1C1E', 2) +
    feet([35.6], h, 14.8) +
    housing(0, 0, w, h, BRICK, 1.2) +
    screwsAt(above, 12.6, 1.4, 70.2) +
    smoked(w - 0.8, 1.4, 12.1) +
    screwsAt(below, 24.2, h - 15.4, 58.6) +
    smoked(w - 0.8, h - 15.4, 23.7) +
    strip(12.8, 19, 70.4) +
    nameRows(above, 21.6, 2.7, ink) +
    strip(24.4, 65.4, 58.8) +
    nameRows(below, 68, 2.7, ink) +
    path('M0.4 25.6H69.6A6.6 6.6 0 0 1 76.2 32.2V57.6A6.6 6.6 0 0 1 69.6 64.2H0.4Z', {
      fill: '#3A3D41',
      stroke: '#000000',
      sw: 0.25,
    }) +
    box(5.5, 29.4, 65.5, 31, { fill: '#222528', r: 1.4 }) +
    ledColumn(17.3, 36, step, lampRows(param('leds', []), lamps), {
      size: 1.8,
      r: 0.85,
      off: '#6A7076',
      color: INK,
      side: 'left',
    }) +
    each(3, (i) => line(23.6, 37.5 + i * step, 64.2, 37.5 + i * step, SOFT, 0.15)) +
    ['IN', 'OUT']
      .map(
        (text, i) =>
          box(18.7, 37.6 + i * step, 4.7, 2.7, { stroke: SOFT, sw: 0.25, r: 0.5 }) +
          label(21.05, 39.6 + i * step, text, { size: 1.7, color: SOFT, anchor: 'middle', max: 3.9 }),
      )
      .join('') +
    channelRows('in', di, 29.4, 39, step) +
    channelRows('out', model.digital_outputs ?? 8, 29.4, 42, step) +
    each(12, (i) => label(29.4 + i * step, 46, String(i).padStart(2, '0'), { ...ink, size: 1.5, anchor: 'middle' })) +
    label(68.4, 57.6, model.order_code ?? model.name, { size: 2.2, color: SOFT, anchor: 'end' }) +
    recess(0.6, 65, 21, 23.6, '#141618') +
    label(2.4, 68.4, 'SYSMAC CP1E', { size: 2.2, color: SOFT, max: 17 }) +
    usb(5, 71.4, 'b') +
    label(11, 86.4, 'PERIPHERAL', { size: 1.9, color: SOFT, anchor: 'middle', max: 15 })
  )
}

/** Small white socket for an external 0 to 10 V setting. */
const analogPlug = (x: number, y: number) =>
  box(x, y, 5.2, 5.2, { fill: '#DADDD8', r: 0.4, stroke: '#000000', sw: 0.2 }) +
  each(2, (i) => box(x + 1.1 + i * 1.8, y + 1.6, 1.2, 2, { fill: '#3A3D41' }))

/** DIP switch that stands upright: the side of its numbers and the side of its levers. */
const uprightDip = (
  x: number,
  y: number,
  count: number,
  step: number,
  numbers: 'left' | 'right',
  levers: 'left' | 'right',
) =>
  part(
    'switch',
    box(x, y, 5, count * step + 0.8, { fill: '#9E2B25', r: 0.4, stroke: '#000000', sw: 0.2 }) +
      each(count, (i) => {
        const cy = y + 0.4 + (i + 0.5) * step
        return (
          box(x + 0.8, cy - 0.75, 3.4, 1.5, { fill: '#2A0E0C' }) +
          box(x + (levers === 'left' ? 0.8 : 2.6), cy - 0.75, 1.6, 1.5, { fill: '#F1EFEA' }) +
          label(numbers === 'left' ? x - 1.1 : x + 6.1, cy + 0.6, String(i + 1), {
            size: 1.8,
            color: SOFT,
            anchor: 'middle',
          })
        )
      }),
  )

/** Closed door over the battery, on which the name of the controller stands. */
const batteryDoor = (y: number, w: number, h: number, model: Model) => {
  const [series = '', type = ''] = model.name.split('-')
  return part(
    'battery',
    cover(0.5, y, w, h, '#313438', 0.6) +
      label(2.4, y + 4, 'SYSMAC', { size: 2, color: SOFT }) +
      label(2.4, y + 8.6, series, { size: 4, color: INK, weight: 700 }) +
      label(2.4, y + 12, type, { size: 2.2, color: SOFT }) +
      label(0.5 + w / 2, y + h - 2.2, 'BATTERY', { size: 1.9, color: SOFT, anchor: 'middle' }),
  )
}

/**
 * Compartment of CP1L and CP1H, drawn with its door open: the USB port and below it the adjuster, the
 * socket for an external setting and the DIP switch.
 */
const usbBay = () =>
  recess(0.4, 28.1, 23.2, 32.8, '#141618') +
  label(4.9, 37, 'USB', { size: 2.2, color: SOFT, anchor: 'middle' }) +
  usb(9, 30.7, 'b') +
  box(2.2, 43.8, 19.8, 16.4, { fill: '#25272A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
  dial(6.9, 47.9, 2.6, -35) +
  part('connector', recess(3.7, 52.5, 8.2, 7.2, '#17191B', 0.4) + analogPlug(5.2, 53.5)) +
  uprightDip(16.4, 44.4, 6, 2.42, 'left', 'left')

/** Slots for option boards under their lids. The base sticks out at both sides, with the numbers on it. */
const lids = (at: number[], numbers = true) => {
  const [first = 0, right = first] = at
  const tab = { fill: '#25272A', stroke: '#000000', sw: 0.2 }
  return (
    (at.length > 1
      ? path(`M${first - 7} 63.2v-2.4l2.2 -2.2h5v4.6z`, tab) +
        path(`M${right + 40.1} 63.2v-2.4l-2.2 -2.2h-2.2v4.6z`, tab) +
        (numbers
          ? label(first - 4, 62.6, '1', { size: 2.4, color: SOFT }) +
            label(right + 37, 62.6, '2', { size: 2.4, color: SOFT })
          : '')
      : '') + at.map((x) => lid(x)).join('')
  )
}

/** CP1L by its width: first screw of the inputs, both first screws of the outputs, slides on the rail. */
const CP1L: Record<number, { pitch: number; in: number; out: [number, number]; feet: number[] }> = {
  66: { pitch: 7.57, in: 17.4, out: [31.6, 27.8], feet: [25.6] },
  86: { pitch: 7.82, in: 16.6, out: [31.9, 28], feet: [35.2] },
  130: { pitch: 7.85, in: 30.4, out: [52.9, 49], feet: [28.3, 86.6] },
  150: { pitch: 7.85, in: 30.4, out: [49.3, 53.2], feet: [29.6, 105.5] },
  195: { pitch: 7.85, in: 30.4, out: [52.9, 49], feet: [29.3, 150.2] },
}

/** Both rows of a block from their first screws. */
const rowsFrom = ([upper, lower]: [string[], string[]], [a, b]: [number, number], pitch: number): [Row, Row] => [
  from(a, pitch, upper),
  from(b, pitch, lower),
]

/** CP1L-L and -M. On the narrow L types the battery is below the USB port, on the M types above it. */
const cp1l: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (portCount(model, 'ethernet')) return cp1lEthernet(s)
  const slim = w < 100
  const di = model.digital_inputs ?? 6
  const { pitch, ...place } = CP1L[w] ?? CP1L[150]!
  const inputs = rowsFrom(
    inputNames(di, di === 8 ? [9, 8] : [0, di === 18 ? 12 : 0]),
    [place.in, place.in + pitch / 2],
    pitch,
  )
  const outputs = rowsFrom(outputNames(OUTPUTS[model.digital_outputs ?? 4]!), place.out, pitch)
  return (
    ears(w, h, '#1A1C1E', slim ? 2 : 4) +
    feet(place.feet, h, 15) +
    housing(0, 0, w, h, BRICK, 1.2) +
    bothBlocks(inputs, outputs, pitch, h) +
    usbBay() +
    lampStrip(param('leds', []), lamps) +
    (slim
      ? batteryDoor(64, 20.2, 24, model) +
        part(
          'connector',
          cover(0.4, 8, 9.5, 18, '#3F4347', 0.6) +
            label(5.9, 17, 'MEMORY', { size: 1.9, color: SOFT, anchor: 'middle', rotate: -90 }),
        )
      : batteryDoor(1.9, 23, 22.6, model) + memorySlot(64)) +
    lids(Array.from({ length: param('option_slots', 0) }, (_, i) => 37.5 + i * 40)) +
    plate(slim ? 38 : 121, 41, w < 80 ? 24 : slim ? 0 : Math.min(w - 132, 46), model) +
    each(portCount(model, 'expansion'), () => expCover(w))
  )
}

/** Slot for the memory cassette below the lamps, with its narrow lower part. */
const memorySlot = (y: number) =>
  part(
    'connector',
    cover(24.4, y, 18, 7.6, '#3F4347', 0.5) +
      box(26, y + 7.4, 15, 1.4, { fill: '#25272A', r: 0.3 }) +
      label(33.4, y + 4.6, 'MEMORY', { size: 1.9, color: SOFT, anchor: 'middle' }),
  )

/** Round battery. */
const coin = (x: number, y: number, r: number) =>
  disc(x, y, r, { fill: METAL, stroke: '#000000', sw: 0.3 }) + disc(x, y, r - 1.6, { stroke: '#7E878D', sw: 0.3 })

/** CP1L-EL and -EM: no USB. The Ethernet socket opens downwards at the lower left corner. */
const cp1lEthernet: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const slots = param('option_slots', 1)
  const [series = '', type = ''] = model.name.split('-')
  const di = model.digital_inputs ?? 12
  // The 20-point type has short terminal blocks in the same body as the 30-point type.
  const short = di < 18
  // Only for 24 V DC, and the relay types have nothing on the first screws of the outputs.
  const free: Record<string, string> = { L1: '+', 'L2/N': '−', LG: 'NC' }
  const [upper, lower] = inputNames(di, [0, di === 18 ? 12 : 0])
  const screws: [string[], string[]] = [upper.map((n) => free[n] ?? n), lower.map((n) => free[n] ?? n)]
  const [first, second] = outputNames(OUTPUTS[model.digital_outputs ?? 8]!)
  const pitch = 7.6
  return (
    feet([w * 0.25, w * 0.75], h, 8) +
    housing(0, 0, w, h, BRICK, 1.8) +
    bothBlocks(
      rowsFrom(screws, [31.4, 35.2], pitch),
      rowsFrom(
        [
          ['NC', ...first.slice(1)],
          ['NC', ...second.slice(1)],
        ],
        di < 24 ? [52.3, 48.5] : [50.7, 54.5],
        pitch,
      ),
      pitch,
      h,
    ) +
    recess(2.4, 1.4, 21.4, 32.6, '#1A1C1E') +
    part('battery', coin(12.4, 10.4, 7.8) + analogPlug(9.8, 20.4)) +
    dip(short ? 8.2 : 6.4, 27.6, short ? 4 : 6) +
    label(3, 39.4, series, { size: 4.2, color: INK, weight: 700 }) +
    label(14.6, 39.4, type, { size: 2.2, color: INK, max: 8.6 }) +
    part('connector', cover(0.4, 44, 9.8, 18, '#3F4347', 0.6) + label(12, 53.8, 'MEMORY', { size: 1.7, color: SOFT })) +
    lampStrip(param('leds', []), lamps) +
    lids(Array.from({ length: slots }, (_, i) => 37.5 + i * 40)) +
    each(portCount(model, 'expansion'), () => expCover(w)) +
    box(26.4, 65.6, 15.7, 23.4, { fill: '#25272A', r: 0.6, stroke: '#000000', sw: 0.25 }) +
    label(34.2, 68.6, 'ANALOG INPUT', { size: 1.7, color: INK, anchor: 'middle', max: 14 }) +
    terminals(29, 74, 3, {
      pitch: 3.5,
      height: 12.4,
      type: 'push',
      color: '#5C6166',
      names: ['V1+', 'V2+', 'COM'],
      nameColor: INK,
    }) +
    box(4.8, 77.6, 19.2, 6.4, { fill: '#C9CCCE', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    label(14.4, 80.4, 'MAC ADDRESS', { size: 1.7, color: PRINT, anchor: 'middle', max: 16 }) +
    box(6.6, 81.4, 15.6, 1.2, { fill: '#7E878D' }) +
    label(14.4, 76.4, 'ETHERNET', { size: 1.7, color: SOFT, anchor: 'middle' }) +
    path(`M5.8 ${h - 0.2}L8.4 ${h - 3.6}H20.8L23.4 ${h - 0.2}Z`, { fill: '#0C0F11', stroke: '#7E878D', sw: 0.3 }) +
    box(9.6, h - 2.4, 10, 2, { fill: '#B9C0C5' }) +
    plate(39.6 + slots * 40, 41, Math.min(w - 54.6 - slots * 40, 46), model)
  )
}

/** Red digit with its point. Always dark, because its text is not read. */
function digit(x: number, y: number, h: number) {
  const w = h * 0.52
  return (
    group(x, y, path(`M0 0H${w.toFixed(2)}V${h}H0ZM0 ${h / 2}H${w.toFixed(2)}`, { stroke: '#5A1C1C', sw: h * 0.12 })) +
    disc(x + w + h * 0.2, y + h, h * 0.07, { fill: '#5A1C1C' })
  )
}

/** Row of small DIP switches. */
const dip = (x: number, y: number, count: number, on = 0) =>
  part(
    'switch',
    box(x, y, count * 1.9 + 0.8, 5, { fill: '#9E2B25', r: 0.4, stroke: '#000000', sw: 0.2 }) +
      each(count, (i) => {
        const up = on & (1 << i)
        return (
          box(x + 0.8 + i * 1.9, y + 0.8, 1.2, 3.4, { fill: '#2A0E0C' }) +
          box(x + 0.8 + i * 1.9, y + (up ? 0.8 : 2.6), 1.2, 1.6, { fill: '#F1EFEA' })
        )
      }),
  )

/** Terminals of CP1H-Y. The pulse inputs and outputs for a line driver have names instead of numbers. */
const CP1H_Y = {
  inputs: ['+ − A0+ B0+ Z0+ A1+ B1+ Z1+ COM 01 05 11 01 03 05', 'NC PE A0- B0- Z0- A1- B1- Z1- 00 04 10 00 02 04'],
  outputs: ['NC CW0+ CCW0+ CW1+ CCW1+ NC NC 04 05 07 00 02', 'NC CW0- CCW0- CW1- CCW1- + − COM 06 COM 01 03'],
  order: {
    in: ['0.00', '0.01', '0.04', '0.05', '0.10', '0.11', '1.00', '1.01', '1.02', '1.03', '1.04', '1.05'],
    out: ['0.04', '0.05', '0.06', '0.07', '1.00', '1.01', '1.02', '1.03'],
  },
}

/** CP1H: the body of CP1L-M40, with a display between the lamps and the memory slot. */
const cp1h: Template = ({ w, h, model, lamps, param }) => {
  const special = param('line_driver', false)
  const { pitch, ...place } = CP1L[150]!
  const words = ([a, b]: string[]): [string[], string[]] => [a!.split(' '), b!.split(' ')]
  const inputs = special ? words(CP1H_Y.inputs) : inputNames(model.digital_inputs ?? 24, [0, 0])
  const outputs = special ? words(CP1H_Y.outputs) : outputNames(OUTPUTS[model.digital_outputs ?? 16]!)
  // Three lamps on the left and three on the right of a small panel.
  const at: Record<string, [number, number]> = {
    POWER: [0, 0],
    'ERR/ALM': [0, 1],
    BKUP: [0, 2],
    RUN: [1, 0],
    INH: [1, 1],
    PRPHL: [1, 2],
  }
  return (
    ears(w, h, '#1A1C1E') +
    feet([29.5, 105.4], h, 15) +
    housing(0, 0, w, h, BRICK, 1.2) +
    bothBlocks(
      rowsFrom(inputs, [place.in, place.in + pitch / 2], pitch),
      rowsFrom(outputs, place.out, pitch),
      pitch,
      h,
      special ? CP1H_Y.order : undefined,
    ) +
    batteryDoor(1.9, 23, 22.6, model) +
    usbBay() +
    box(24.4, 26.2, 24, 10.2, { fill: '#17191B', r: 0.4, stroke: '#000000', sw: 0.25 }) +
    lampRows(param('leds', []), lamps)
      .map(([name, lit, color]) => {
        const [column, row] = at[name] ?? [0, 0]
        const [x, y] = [26.4 + column * 12.2, 28.2 + row * 3.1]
        return (
          led(x, y, lit, color, { w: 2.4, h: 1.7, name }) +
          label(x + 1.8, y + 0.6, name, { size: 1.7, color: INK, max: 7.4 })
        )
      })
      .join('') +
    recess(24.4, 36.4, 24, 16.4, '#1A0A0A', 0.6) +
    line(36.4, 36.6, 36.4, 52.6, '#000000', 0.4) +
    each(2, (i) => digit(27 + i * 12, 39.2, 10.6)) +
    memorySlot(53.8) +
    lids([52.2, 92.2], false) +
    // The connector for expansion units is wider than on CP1L.
    each(
      portCount(model, 'expansion'),
      () =>
        cover(w - 17, 27.3, 16.6, 34.5, '#3F4347') +
        label(w - 12, 32.6, 'EXP', { size: 2.1, color: SOFT, anchor: 'middle' }),
    ) +
    // Four inputs above two outputs, and the switches between voltage and current of the inputs.
    (param('analog', false)
      ? recess(23.4, 64.4, 14.4, 5.6, '#17191B', 0.4) +
        dip(26.4, 64.7, 4) +
        label(4.6, 69.4, 'ANALOG', { size: 1.9, color: SOFT }) +
        part('terminals', springBlock(4.6, 70.9, 30, 16.4, 8, 2, true))
      : '')
  )
}

/**
 * Solid covers over the terminals and between them a flat face with two printed strips. The numbers in
 * the strips are the lamps of the inputs and outputs. The serial blocks are drawn open: on the device
 * they lie under the lower cover.
 */
const cp2e: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 8
  const slim = w < 100
  const net = portCount(model, 'ethernet')
  const usbB = portCount(model, 'usb_b')
  const slots = param('option_slots', 0)
  const dq = model.digital_outputs ?? 6
  const { inputs, outputs } = cpNames(di, dq)
  const ink = { size: 1.6, color: SOFT }
  const right = slim ? w - 5.6 : w - 7.5
  const column = usbB || !slim ? 26.6 : 23.9
  const first = usbB ? 31.5 : slim ? 35.5 : 33.5
  const rows = lampRows(param('leds', []), lamps)
  const free = slots ? 118 : 48
  const socket = (x: number, name: string, names: string[]) => {
    const wide = names.length * 2.6 + 1.4
    return (
      recess(x - wide / 2, 73.6, wide, 14.6, '#0F1112') +
      terminals(x - names.length * 1.3, 76, names.length, {
        pitch: 2.6,
        height: 11.4,
        type: 'push',
        color: '#5C6166',
        names,
        nameColor: INK,
      }) +
      label(x, 69.6, name, { size: 1.9, color: INK, anchor: 'middle' })
    )
  }
  return (
    ears(w, h, '#1A1C1E', slim ? 2 : 4) +
    feet(slim ? [w / 2 - 7.5] : [29, w - 45], h, 15) +
    housing(0, 0, w, h, '#1F2123', 0.6) +
    cover(0.4, 0.4, w - 0.8, 18.2, '#2B2D30', 0.4) +
    cover(0.4, 71.2, w - 0.8, 18.2, '#2B2D30', 0.4) +
    each(4, (i) => {
      const [left, top] = [i % 2 === 0, i < 2]
      const [x, y] = [left ? 0.2 : w - 0.2, top ? 12 : 78]
      return path(`M${x} ${y}l${left ? 3.4 : -3.4} ${top ? 3.4 : -3.4}v${top ? 12 : -12}h${left ? -3.4 : 3.4}z`, {
        fill: '#17191B',
      })
    }) +
    box(5, 18.8, w - 10, 52.4, { fill: '#27292C', stroke: '#000000', sw: 0.25 }) +
    strip(5.4, 19.2, w - 10.8) +
    tag(slim ? 7.6 : 22, 23.2, 'IN') +
    nameRows(pair(inputs, slim ? 13.3 : 28, right, 1), 21.8, 2.7, { ...ink, lamp: 'in' }) +
    strip(5.4, 64.6, w - 10.8) +
    tag(slim ? 18.6 : 41, 67.6, 'OUT') +
    nameRows(pair(outputs, slim ? 23.8 : 47, right, dq === 16 ? 1 : -1), 67.2, 2.7, { ...ink, lamp: 'out' }) +
    each(
      usbB,
      () =>
        cover(0.6, 27, 21, 36.2, '#2B2D30') +
        recess(2.2, 31, 17.6, 27.8, '#141618') +
        label(11, 37.4, 'USB', { size: 2.4, color: SOFT, anchor: 'middle' }) +
        usb(5, 41.4, 'b'),
    ) +
    (usbB
      ? ''
      : label(7, 34, 'CP2E', { size: 4.2, color: INK, weight: 700 }) +
        label(7, 38, model.name.replace('CP2E-', ''), { size: 2, color: SOFT })) +
    rows
      .map(([name, lit, color], i) => {
        const y = first + i * 3.82
        const [port = '', link] = name.split(' ')
        return (
          led(column, y, lit, color, { w: 2.4, h: 1.5, name }) +
          (link
            ? label(column + 2, y - 0.2, port, { size: 1.5, color: INK }) +
              label(column + 2, y + 1.3, link, { size: 1.5, color: INK, max: 6.4 })
            : label(column + 2, y + 0.7, name, {
                size: slots ? 1.7 : 1.9,
                color: INK,
                max: slim ? 8.6 : slots ? 5.4 : 12,
              }))
        )
      })
      .join('') +
    // Both link lamps belong to the two sockets on the underside.
    (net > 1
      ? path(`M${column - 1.8} ${first + 19.1}h-1.4v3.82h1.4`, { stroke: SOFT, sw: 0.2 }) +
        label(column - 3.8, first + 21.6, 'Ethernet', { size: 1.6, color: SOFT, anchor: 'end' }) +
        label(22.6, 66.8, 'Ethernet', { size: 1.7, color: INK, anchor: 'middle' }) +
        path('M13.2 68.2v-0.8h20v0.8', { stroke: SOFT, sw: 0.2 }) +
        each(2, (i) => label(13.2 + i * 20, 70, i ? 'PORT1B' : 'PORT1A', { size: 1.7, color: INK, anchor: 'middle' }))
      : each(net, () => label(11.8, 70, 'Ethernet', { size: 1.9, color: INK, anchor: 'middle' }))) +
    each(slots, (i) => {
      const x = 35.2 + i * 42.3
      return (
        cover(x, 27, 36.3, 36, '#313438', 0.6) +
        each(2, (k) =>
          box(x + 8.4, k ? 59.4 : 26.6, 19.4, 4, { fill: '#1A1C1E', r: 0.5, stroke: '#000000', sw: 0.2 }),
        ) +
        (slots > 1 ? label(x + 37.2, 29, String(i + 1), { size: 2.2, color: SOFT }) : '')
      )
    }) +
    each(portCount(model, 'rs232'), () => socket(13.4, 'RS-232C', ['SD', 'RD', 'RS', 'CS', 'SG', 'FG'])) +
    each(portCount(model, 'rs485'), () => socket(34.4, 'RS-485', ['A-', 'B+', 'FG'])) +
    plate(free, 41, Math.min(w - free - (slim ? 9 : 22), 46), model) +
    (slim
      ? ''
      : cover(w - 10, 27, 9.6, 36, '#313438') +
        label(w - 11, 29.6, 'EXP', { size: 1.9, color: SOFT, anchor: 'end' }) +
        (slots && w < 140
          ? ''
          : label(w - 14.4, 46, 'OPEN', { size: 1.9, color: SOFT, anchor: 'end' }) +
            path(`M${w - 13.4} 44.2v2.2l1.8 -1.1z`, { fill: SOFT })))
  )
}

/* ---------- Rack units: CJ, CS, NJ ---------- */

/** Yellow sliders that lock neighbouring units together, seen above and below the body. */
const sliders = (at: number[], h: number) =>
  at.map((x) => box(x, -1.8, 9, 3, { fill: SLIDER, r: 0.6 }) + box(x, h - 1.2, 9, 3, { fill: SLIDER, r: 0.6 })).join('')

/** Glossy strip on top of a CJ unit: type on the left, lamps on the right. */
function cjHead(w: number, column: number, name: string, leds: ReturnType<typeof lampRows>) {
  const [series = '', cpu = ''] = name.split('-')
  const left = column - 18
  return (
    box(1.6, 2.4, w - 3.2, 22, { fill: '#131416', r: 0.8, stroke: '#000000', sw: 0.2 }) +
    box(1.9, 2.7, w - 3.8, 0.5, { fill: '#FFFFFF', opacity: 0.2 }) +
    label(3.2, 6.6, 'SYSMAC', { size: 1.9, color: SOFT, max: left }) +
    label(3.2, 11.4, series, { size: 4.2, color: INK, weight: 700, max: left }) +
    label(3.2, 15.4, cpu, { size: 3, color: INK, max: left }) +
    label(3.2, 19.4, 'PROGRAMMABLE', { size: 1.4, color: SOFT, max: left }) +
    label(3.2, 21.4, 'CONTROLLER', { size: 1.4, color: SOFT, max: left }) +
    ledColumn(column - 13, 5.2, 3.3, leds, { size: 1.9, w: 2, h: 1.3, color: INK, max: 9 })
  )
}

/** Battery compartment with its OPEN mark. */
const battery = (x: number, y: number, w: number, h: number, fill = '#4A4E53') =>
  cover(x, y, w, h, fill, 0.8) +
  group(x + 3, y + h / 2 + 1.2, path('M0 0h3l-1.5 -2.4z', { fill: SOFT })) +
  label(x + 7.4, y + h / 2 + 1, 'OPEN', { size: 2.4, color: INK })

/** Upright CF card slot with the eject button below it. */
const cfSlot = (x: number, y: number, length: number) =>
  recess(x - 1, y - 1.4, 6, length + 10.8, '#17191B') +
  cardSlot(x, y, { w: length, h: 4, vertical: true }) +
  button(x, y + length + 2, 4, 6, '#5C6166')

/** MCPWR and BUSY belong to the memory card. They are not read. */
const cardLamps = (x: number, y: number, power = true) =>
  led(x, y, false, 'green', { w: 2, h: 1.3 }) +
  label(x + 2, y + 0.7, 'MCPWR', { size: 1.7, color: INK }) +
  led(x, y + 3.2, false, 'yellow', { w: 2, h: 1.3 }) +
  label(x + 2, y + 3.9, 'BUSY', { size: 1.7, color: INK }) +
  (power ? button(x + 10, y - 1.4, 5, 5.4, '#6A7076') : '')

/** Special connector for the programming cable, before Omron changed to USB. */
const peripheral = (x: number, y: number) =>
  part(
    'serial',
    recess(x, y, 14, 7.6, '#101214') +
      box(x + 2, y + 1.7, 10, 4.2, { fill: '#D4D6D3', r: 0.4 }) +
      each(5, (i) => box(x + 3 + i * 1.7, y + 2.7, 0.9, 2.2, { fill: '#6B5B2A' })),
  )

/** Upright 9-pin port, named along its side. */
const uprightPort = (x: number, y: number, length: number) =>
  dsub(x, y, 9, { vertical: true, length }) +
  label(x - 1.2, y + length / 2, 'PORT', { size: 1.9, color: INK, anchor: 'middle', rotate: -90 })

/** 40-pin flat cable connector of the CPUs with built-in inputs and outputs. */
const milConnector = (x: number, y: number, h: number) =>
  part(
    'terminals',
    recess(x, y, 13, h, '#0E1011') +
      each(2, (i) => box(x + 1.4, i ? y + h - 5.4 : y + 1, 10.2, 4.4, { fill: '#6A7076', r: 0.6 })) +
      box(x + 2.6, y + 6, 7.8, h - 12, { stroke: '#4A4E53', sw: 0.5, r: 0.3 }) +
      each(40, (i) =>
        contact(
          i,
          box(x + 4.2 + (i % 2) * 3.4, y + 7.4 + Math.floor(i / 2) * ((h - 14.4) / 20), 1.2, 1.2, { fill: '#C9A24A' }),
        ),
      ),
  )

const cj1: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io_connector', false)
  const wide = w > 55
  const cpu = io ? 31 : w
  const leds = lampRows(param('leds', []), lamps)
  return (
    sliders(wide ? [10, w - 19] : [w / 2 - 4.5], h) +
    housing(0, 0, w, h, CJ, 1) +
    cjHead(w, wide ? w : 31, model.name, leds) +
    (wide
      ? battery(3, 27, 34, 13) +
        cover(3, 43.4, 34, 43, '#474B50') +
        cfSlot(8, 47.6, 24) +
        label(18, 51, 'MEMORY', { size: 2, color: SOFT }) +
        label(18, 53.8, 'CARD', { size: 2, color: SOFT }) +
        vents(18, 60, 15, 20, 7) +
        cardLamps(42, 30.4) +
        peripheral(42, 41) +
        label(49, 51, 'PERIPHERAL', { size: 1.7, color: INK, anchor: 'middle' }) +
        uprightPort(43, 54.6, 31)
      : battery(2.4, 26.6, cpu - 4.8, 9.4) +
        cfSlot(4, 40, 34) +
        cardLamps(12.4, 40) +
        peripheral(12.6, 46.6) +
        label(19.6, 56.4, 'PERIPHERAL', { size: 1.7, color: INK, anchor: 'middle' }) +
        uprightPort(15, 58, 29)) +
    (io ? seam(cpu, 25, cpu, h - 2) + milConnector(33.6, 28, 57) : '')
  )
}

/** The slider seen from the front: a narrow end above and below the left edge. */
const sliderEnds = (h: number) =>
  each(2, (i) => box(0.4, i ? h - 1.1 : -1.9, 3.8, 3, { fill: SLIDER, r: 0.5, stroke: '#000000', sw: 0.15 }))

/** Ethernet socket on its side in an opening of 14 by 13.4 mm, with the latch on the left or on the right. */
const lying = (x: number, y: number, latch: 'left' | 'right', link: boolean, w = 14, h = 13.4) =>
  latch === 'left'
    ? group(x + w, y, rj45(0, 0, { w: h, h: w, link }), 90)
    : group(x, y + h, rj45(0, 0, { w: h, h: w, link }), -90)

/** EtherNet/IP part of a CJ2: display, lamps, and the switches for unit and node number. Measured from a CJ2M. */
const eipPart = (x: number, y: number, on: Lamps, names: string[]) => {
  const small = { size: 1.6, color: INK }
  const turned = [
    [x + 53, 19.1, 2.4, 0],
    [x + 40, 27.3, 2.4, 45],
    [x + 53, 27.3, 2.4, 90],
  ]
  return (
    each(2, (i) => digit(x + 37 + i * 6.8, y + 2.4, 7.2)) +
    ledColumn(x + 57.4, y + 1.7, 2.2, lampRows(names, on, true), { ...small, w: 1.4, h: 1, side: 'left' }) +
    turned.map(([cx = 0, cy = 0]) => disc(cx, cy, 3.5, { fill: '#1B1D20', stroke: '#6A7076', sw: 0.25 })).join('') +
    dials(
      turned,
      label(x + 56.9, 17.4, 'UNIT', { ...small, max: 3.6 }) +
        label(x + 56.9, 19.2, 'No.', small) +
        label(x + 56.9, 25.4, 'NODE', { ...small, max: 3.6 }) +
        label(x + 56.9, 27.2, 'No.', small) +
        label(x + 43.8, 30.8, 'x16¹', small) +
        label(x + 57, 30.8, 'x16⁰', small),
    )
  )
}

/**
 * CJ2. The door with the lamps hides the battery and the DIP switch. Below it stand the card slot on the
 * left and the ports beside it; only the CJ2M-CPU3 has an option board there instead of the serial port.
 */
const cj2: Template = ({ w, h, model, lamps, param }) => {
  const [series = '', ...type] = model.name.split('-')
  const net = portCount(model, 'ethernet') > 0
  const option = param('option_slots', 0) > 0
  const high = series === 'CJ2H'
  const door = high ? 30.6 : 25
  const [dark, wide, top] = high ? [17.4, 12.4, 2.1] : option ? [16, 8.9, 0.9] : [16, 14.2, 2.4]
  const leds = lampRows(param('leds', []), lamps)
  const small = { size: 1.8, color: INK }
  const field = (x: number, y: number, width: number) =>
    box(x, y, width, 12.2, { fill: '#0F1012', r: 0.3, stroke: '#000000', sw: 0.2 })
  const frame = (x: number, width: number) =>
    box(x, 1, width, 31.4, { fill: '#2A2D31', r: 0.4, stroke: '#000000', sw: 0.2 }) + field(x, 2.2, width)
  return (
    sliderEnds(h) +
    feet(high ? (net ? [16.8, 63.5] : [16.8]) : option ? [23.5] : [7.9], h, 14.6) +
    housing(0, 0, w, h, '#313439', 1) +
    cover(0.3, 0.3, door, 24.3, '#3A3D42', 0.5) +
    field(dark, top, wide) +
    ledColumn(high ? 27.8 : option ? 23.9 : 24.4, top + 1.3, 9.6 / (leds.length - 1), leds, {
      size: 1.6,
      w: 1.4,
      h: 1,
      color: INK,
      side: 'left',
      max: option ? 6.2 : 7,
    }) +
    label(2, 3.8, 'OMRON', { size: 2, color: INK, weight: 700 }) +
    label(2, 6.5, 'SYSMAC', { size: 2.3, color: INK, weight: 600 }) +
    label(2, 9, series, { size: 2.3, color: INK, weight: 600 }) +
    label(2, 11.5, type.join('-'), { size: 2.3, color: INK, weight: 600 }) +
    label(2, 13.8, 'PROGRAMMABLE', { size: 1.7, color: SOFT, max: dark - 2.8 }) +
    label(2, 15.7, 'CONTROLLER', { size: 1.7, color: SOFT }) +
    // Both are behind the door, so their names on it stand for them.
    part('switch', label(2, 20.9, 'SW SETTING', { size: 1.7, color: SOFT })) +
    part('battery', label(2, 22.8, 'BATTERY', { size: 1.7, color: SOFT })) +
    label(15.6, 20.2, 'OPEN', { size: 1.7, color: SOFT, anchor: 'middle' }) +
    path('M14.4 20.8h2.4l-1.2 2.2z', { fill: SOFT }) +
    box(10.2, 23.8, 10.4, 1.9, { fill: '#17191B', r: 0.4 }) +
    seam(9.4, 33.2, high ? 30.6 : w - 0.6, 33.2) +
    // Switch for the supply of the card, and below it the slot with its eject button.
    disc(4.6, 29.4, 3.1, { fill: '#17191B', stroke: '#000000', sw: 0.2 }) +
    disc(4.6, 29.4, 2, { fill: '#8C959B', stroke: '#000000', sw: 0.2 }) +
    disc(4.6, 29.4, 1, { fill: '#5C6166' }) +
    cardLamps(10.4, 27.4, false) +
    cfSlot(2.8, 35.6, 42) +
    (option
      ? usb(13, 36, 'b') +
        label(26.6, 38.2, 'USB', { ...small, color: SOFT }) +
        label(26.6, 40.6, 'PERIPHERAL', { ...small, max: 11.4 }) +
        label(39.4, 46.6, '100BASE-TX', { ...small, size: 1.6, anchor: 'end' }) +
        label(39.4, 48.6, '10BASE-T', { ...small, size: 1.6, anchor: 'end' }) +
        recess(40.4, 34.2, 19.2, 15, '#17191B') +
        lying(41.6, 35, 'left', lamps.link) +
        label(60, 51.9, 'EtherNet/IP', { size: 1.9, color: INK, anchor: 'end', weight: 600 }) +
        lid(14.3, 52.6)
      : label(25.4, 36.4, 'USB', { ...small, color: SOFT, anchor: 'end' }) +
        label(25.4, 38.9, 'PERIPHERAL', { ...small, anchor: 'end' }) +
        usb(12.9, 40, 'b') +
        label(25.4, 53.6, 'PORT', { ...small, anchor: 'end' }) +
        recess(11, 54.4, 14.5, 33.4, '#23262A') +
        uprightDsub(18.2, 71.1)) +
    (high ? seam(31, 0.6, 31, h - 0.6) : '') +
    (high && !net ? frame(32.5, 15) : '') +
    (option ? field(25.6, 0.9, 35.6) + eipPart(0, 0.9, lamps, param('net_leds', [])) : '') +
    (high && net
      ? frame(32.6, 46) +
        eipPart(17.7, 2.2, lamps, param('net_leds', [])) +
        label(77.6, 37.8, 'EtherNet/IP', { size: 2.4, color: INK, anchor: 'end', weight: 600 }) +
        label(61, 57.4, '100BASE-TX', { ...small, anchor: 'middle' }) +
        label(61, 59.6, '10BASE-T', { ...small, anchor: 'middle' }) +
        recess(52, 60.8, 18, 27.2, '#17191B') +
        lying(54, 67.7, 'right', lamps.link)
      : '')
  )
}

const cs1: Template = ({ w, h, model, lamps, param }) => {
  const [series = '', cpu = ''] = model.name.split('-')
  // The compartment of the inner board fills the left half, the CPU the right one.
  const x = 33.9
  const at: Record<string, [number, number]> = {
    RUN: [0, 0],
    'ERR/ALM': [0, 1],
    INH: [0, 2],
    PRPHL: [0, 3],
    BKUP: [1, 2],
    COMM: [1, 3],
  }
  const y = (row: number) => 6 + row * 4.2
  const small = { size: 1.9, color: INK }
  return (
    each(2, (i) => box(11.7, i ? h - 0.6 : -1.9, 7.4, 2.5, { fill: '#2A2C2F', r: 0.4 })) +
    housing(0, 0, w, h, '#4B4F54', 1) +
    line(0.4, 2.2, w - 0.4, 2.2, '#000000', 0.25, 0.5) +
    line(0.4, h - 2.3, 59.6, h - 2.3, '#000000', 0.25, 0.5) +
    (param('inner_board', true) ? cover(0.6, 22.2, x - 1, h - 25, '#575C61', 0.6) : '') +
    // Lamps in two columns, their names in the same order on both sides of a second line.
    box(x + 0.3, 2.6, w - x - 0.9, 19, { fill: '#1A1C1E', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    label(w - 1.8, 5.8, 'CS', { size: 3, color: INK, anchor: 'end', weight: 700 }) +
    each(2, (row) => box(42.5, y(row) - 0.9, 1.8, 1.8, { fill: '#33383C', r: 0.3 })) +
    each(2, (i) => line(i ? 60.8 : 41.7, 4.7, i ? 60.8 : 41.7, 20, INK, 0.4)) +
    lampRows(param('leds', []), lamps)
      .map(([name, lit, color]) => {
        const [column, row] = at[name] ?? [0, 0]
        return (
          led(column ? 43.4 : 40, y(row), lit, color, { w: 1.8, h: 1.8, name }) +
          label(column ? 61.8 : 59.8, y(row) + 0.7, name, { ...small, anchor: column ? 'start' : 'end' })
        )
      })
      .join('') +
    // Battery and DIP switch are under this cover.
    cover(x + 0.3, 22.2, w - x - 0.9, 25.4, '#575C61', 0.6) +
    label(34.9, 25.2, 'OMRON', { size: 2.3, color: INK, weight: 700 }) +
    label(34.9, 28.4, 'SYSMAC', { size: 3, color: INK }) +
    label(w - 1.8, 28.4, series, { size: 3.4, color: INK, weight: 700, anchor: 'end' }) +
    label(34.9, 31.2, 'PROGRAMMABLE CONTROLLER', { size: 1.9, color: SOFT, max: 34 }) +
    label(34.9, 34, cpu, { size: 2.4, color: INK }) +
    path('M51.2 44.8h2.6l-1.3 2z', { fill: SOFT }) +
    label(54.6, 46.6, 'OPEN', small) +
    label(53.8, 54.1, 'MCPWR', { ...small, anchor: 'end' }) +
    led(55.8, 53.4, false, 'green', { w: 1.8, h: 1.8 }) +
    led(59.2, 53.4, false, 'yellow', { w: 1.8, h: 1.8 }) +
    label(60.9, 54.1, 'BUSY', small) +
    // The port is drawn visible; on the device this cover is closed over it.
    box(39.2, 55.7, 11.2, 2.4, { fill: '#575C61', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    cover(39, 57.5, 15.5, 25.9, '#575C61', 0.6) +
    path('M40.2 61h2.6l-1.3 -2.2z', { fill: SOFT }) +
    label(43.4, 60.9, 'OPEN', small) +
    group(50.6, 63.8, peripheral(0, 0), 90) +
    label(46.7, 86.4, 'PERIPHERAL', { ...small, anchor: 'middle' }) +
    dsub(42.5, 90.8, 9, { vertical: true, length: 31.2 }) +
    label(48.8, 125.4, 'PORT', { ...small, anchor: 'middle' }) +
    // Memory card: power switch, eject button and the upright slot below them.
    line(59.6, 55.7, 59.6, h - 0.6, '#000000', 0.25, 0.7) +
    box(62.2, 57, 6.1, 1.7, { fill: '#33383C', r: 0.3 }) +
    disc(62.6, 63.7, 2.6, { fill: '#33383C', stroke: '#000000', sw: 0.2 }) +
    disc(62.6, 63.7, 2, { fill: '#6A7076', stroke: '#000000', sw: 0.2 }) +
    button(60.6, 70.2, 3.8, 3.6, '#6A7076') +
    recess(60.1, 75.2, 5.2, 48, '#17191B') +
    cardSlot(60.7, 77, { w: 44, h: 4, vertical: true }) +
    path('M68.6 112.6v2.4l-2.2 -1.2z', { fill: SOFT })
  )
}

/** The program talks to a controller over EtherNet/IP. It knows nothing about the EtherCAT side. */
const portLamps = (name: string, on: Lamps): Lamps => (name.includes('EtherCAT') ? { ...on, link: false } : on)

const portNames = (model: Model) => model.ports.filter((p) => p.kind === 'ethernet').map((p) => p.label)

/** Round push button in its collar. */
const pushButton = (x: number, y: number) =>
  disc(x, y, 2.9, { fill: '#0F1012', stroke: '#6A7076', sw: 0.25 }) +
  disc(x, y, 1.9, { fill: '#6A7076', stroke: '#000000', sw: 0.2 })

/**
 * NJ with the doors on both sides taken off: card slot, button, DIP switch and battery below each other on
 * the left, the USB port at the upper right. The lamps lie across the bevels of the middle part.
 */
const nj: Template = ({ w, h, model, lamps, param }) => {
  const net = param<string[]>('net_leds', [])
  const at: Record<string, number> = { RUN: 11.9, ERROR: 15.9, BUSY: 19.9, 'SD PWR': 34.8, 'SD BUSY': 38.8 }
  const small = { size: 1.7, color: INK }
  const lamp = (x: number, y: number, [name, lit, color]: ReturnType<typeof statusLed>) =>
    led(x, y, lit, color, { w: 4.2, h: 1.1, off: '#6A7076', name })
  const bevel = { fill: '#383C41', stroke: '#000000', sw: 0.2 }
  return (
    sliderEnds(h) +
    feet([11.5, 66.5], h, 12) +
    housing(0, 0, w, h, NJ, 1.2) +
    recess(0.6, 0.8, 20, 88.2, '#2B2E32') +
    box(5.9, 5, 6.4, 30, { fill: '#1A1C1E', r: 1, stroke: '#6A7076', sw: 0.25 }) +
    cardSlot(7.2, 7, { w: 26, h: 3.8, vertical: true }) +
    path('M2.4 18.6v2.8l2.2 -1.4z', { fill: SOFT }) +
    label(14, 9, 'SD', { size: 2.2, color: SOFT }) +
    pushButton(8.8, 38.8) +
    label(8.8, 44.2, 'SD PWR', { ...small, anchor: 'middle' }) +
    label(7.2, 47.4, 'ON', { ...small, anchor: 'middle' }) +
    path('M9.6 48.6H5.4M6.6 47.9L5.2 48.6L6.6 49.3', { stroke: INK, sw: 0.35 }) +
    // All levers off: ON is on the left here, and on the right on NX701.
    uprightDip(4.8, 50.2, 4, 2.7, 'left', 'right') +
    recess(1.6, 62.4, 18, 25.4, '#17191B') +
    part(
      'battery',
      analogPlug(8.2, 63.4) +
        path('M10.8 68.2C10.8 71 14.6 72 13.4 77', { stroke: '#B33A34', sw: 0.9 }) +
        coin(11.6, 78.4, 7.2),
    ) +
    seam(21.2, 0.6, 21.2, h - 0.6) +
    seam(68.6, 0.6, 68.6, h - 0.6) +
    // The middle part is raised, with a bevel on both sides above and below the joint of the doors.
    box(34, 0.6, 22, h - 1.6, { fill: '#26282C' }) +
    path(
      'M34 3.3L29.5 8.1V44.5H34ZM34 86.9L29.5 81.6V45.5H34ZM56 3.3L60.4 8.1V44.5H56ZM56 86.9L60.4 81.6V45.5H56Z',
      bevel,
    ) +
    seam(21.6, 45, 34, 45) +
    seam(56, 45, w - 0.6, 45) +
    lampRows(param('leds', []), lamps)
      .map((row) => {
        const y = at[row[0]]
        return y ? lamp(31.7, y, row) + label(28.8, y + 0.6, row[0], { ...small, anchor: 'end', max: 6.8 }) : ''
      })
      .join('') +
    label(35, 12.6, 'OMRON', { size: 2.7, color: INK, weight: 600 }) +
    label(35, 16.8, model.name, { size: 3.4, color: INK, weight: 700, max: 20 }) +
    recess(69.4, 0.8, 20, 43.4, '#2B2E32') +
    label(77.8, 6.6, 'USB', { size: 2.2, color: SOFT, anchor: 'middle' }) +
    usb(71.8, 8.6, 'b') +
    box(72.6, 22, 13.6, 20, { fill: '#D9DCDD', r: 0.8, stroke: '#000000', sw: 0.2 }) +
    label(79.4, 28, 'PORT 1', { size: 2.6, color: PRINT, anchor: 'middle', weight: 600 }) +
    portNames(model)
      .map((name, i) => {
        const y = 51.3 + i * 18.7
        const [port = '', bus = ''] = name.split(' ')
        const on = portLamps(name, lamps)
        return (
          path(`M55.3 ${y - 0.6}h-1.4v2.2M53.9 ${y + 6.4}v2.2h1.4`, { stroke: INK, sw: 0.25 }) +
          label(54.8, y + 3.5, port, { size: 2.1, color: INK, anchor: 'end', weight: 600 }) +
          label(54.8, y + 5.6, bus, { size: 2.1, color: INK, anchor: 'end', weight: 600 }) +
          lampRows(net, on, true)
            .map((row, k) => lamp(58.2, y + k * 4, row) + label(61.1, y + k * 4 + 0.6, row[0], { ...small, max: 6.9 }))
            .join('') +
          recess(70, y - 3.4, 16.8, 14.9, '#17191B') +
          lying(71.4, y - 2.6, 'right', on.link)
        )
      })
      .join('')
  )
}

/* ---------- NX and NY ---------- */

/** Removable screwless block: a round wire hole and a flat release slot for each terminal. */
function springBlock(x: number, y: number, w: number, h: number, columns: number, rows: number, counted = false) {
  const px = w / columns
  const py = h / rows
  const r = Math.min(px * 0.27, py * 0.2)
  return (
    box(x + 0.3, y + 0.5, w, h, { fill: '#000000', r: 0.6, opacity: 0.3 }) +
    box(x, y, w, h, { fill: '#44484D', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    each(rows * columns, (i) => {
      const cx = x + ((i % columns) + 0.5) * px
      const cy = y + Math.floor(i / columns) * py
      const art =
        disc(cx, cy + py * 0.68, r, { fill: '#0D0F10' }) +
        box(cx - r, cy + py * 0.16, r * 2, py * 0.2, { fill: '#8B9197', r: 0.3 })
      return counted ? contact(i, art) : art
    }) +
    each(rows - 1, (i) => line(x + 0.6, y + (i + 1) * py, x + w - 0.6, y + (i + 1) * py, '#000000', 0.25, 0.5))
  )
}

const END = 6
/** Bus end cover, a separate part on the right of an NX rack. */
const endCover = (x: number, h: number) =>
  housing(x, 0, END, h, '#34373B', 0.8) +
  path(`M${x + 1.6} 14l2.6 3.4v${h - 34.8}l-2.6 3.4z`, { stroke: '#000000', sw: 0.3, opacity: 0.4 }) +
  each(2, (i) => box(x + 1, i ? h - 4 : 1.8, END - 2, 2.2, { fill: '#17191B', r: 0.4 }))

/** Ethernet socket that stands on its side, with the latch on the left. */
const sideways = (x: number, y: number, link: boolean) => group(x + 13, y, rj45(0, 0, { w: 14.6, h: 13, link }), 90)

/** One lamp of a column; the printed text can be shorter than the name of the lamp. */
const lampAt = (
  x: number,
  y: number,
  [name, lit, color]: ReturnType<typeof statusLed>,
  s: { text?: string; size?: number; max?: number } = {},
) =>
  led(x, y, lit, color, { w: 2.4, h: 1.5, name }) +
  label(x + 1.9, y + 0.65, s.text ?? name, { size: s.size ?? 1.8, color: INK, max: s.max })

/** Bracket that ties the lamps of one port or of the card together. */
const bracket = (x: number, top: number, bottom: number) =>
  path(`M${x + 1} ${top}h-1V${bottom}h1`, { stroke: SOFT, sw: 0.2 })

/** What NX1P2 prints on its terminals. The outputs of the PNP types end in 1. */
const nx1pNames = (wide: boolean, pnp: boolean): { inputs: [string, string]; outputs: [string, string] } =>
  wide
    ? {
        inputs: ['LG + − COM 01 03 05 07 09 11 13 15 17 19 21', '+ − 00 02 04 06 08 10 12 14 16 18 20 22 23'],
        outputs: pnp
          ? ['NC C0 00 02 04 06 C1 08 10 12 14', '0V0 01 03 05 07 0V1 09 11 13 15 NC']
          : ['NC NC 00 02 04 06 NC 08 10 12 14', 'C0 01 03 05 07 C1 09 11 13 15 NC'],
      }
    : {
        inputs: ['LG + − COM 01 03 05 07 09 11 13', '+ − 00 02 04 06 08 10 12 NC NC'],
        outputs: [
          pnp ? 'NC C0 00 02 04 06 08 NC NC NC NC' : 'NC NC 00 02 04 06 08 NC NC NC NC',
          `${pnp ? '0V0' : 'C0'} 01 03 05 07 09 NC NC NC NC NC`,
        ],
      }

/** Removable block of NX1P2: two rows of push-in terminals and the screws that hold the block. */
function pushBlock(rows: [Row, Row], y: number, w: number, top: boolean) {
  let n = 0
  // The release slots lie on the side of the panel in the upper row, and between the rows below.
  const lines = top ? [3.4, 13.9] : [4.6, 15.1]
  return part(
    'terminals',
    box(28.2, y, w, 21.6, { fill: '#3C3F43', r: 0.6, stroke: '#000000', sw: 0.25 }) +
      line(28.6, y + 10.6, 27.8 + w, y + 10.6, '#000000', 0.3, 0.6) +
      rows
        .map((row, r) =>
          row.at
            .map((x) => {
              const cy = y + lines[r]!
              return contact(
                n++,
                disc(x, cy + (top ? 0 : 1), 2.1, { fill: '#0D0F10', stroke: '#6A7076', sw: 0.3 }) +
                  box(x - 1.5, cy + (top ? 2.9 : -3.9), 3, 1.9, { fill: '#8B9197', r: 0.3 }),
              )
            })
            .join(''),
        )
        .join('') +
      screw(28.2 + w - 4.4, y + 5.4, 2.1) +
      screw(33.8, y + 15.6, 2.1),
  )
}

const nx1p: Template = ({ w, h, model, lamps, param }) => {
  const cpu = w - END
  const slots = param('option_slots', 1)
  const wide = slots > 1
  const ports = portNames(model)
  const net = param<string[]>('net_leds', [])
  const names = nx1pNames(wide, model.name.endsWith('1'))
  const row = (first: number, text: string) => from(first, 6.03, text.split(' '))
  const inputs: [Row, Row] = [row(wide ? 36.4 : 37.4, names.inputs[0]), row(wide ? 42 : 43.4, names.inputs[1])]
  const outputs: [Row, Row] = [row(wide ? 36.4 : 37.4, names.outputs[0]), row(wide ? 42 : 43.4, names.outputs[1])]
  const block = wide ? 105.4 : 83.4
  const ink = { size: 1.9, color: SOFT }
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NX, 1) +
    // Left column: covers above and below, between them the two ports on their side.
    cover(0.4, 0.4, 24.2, 31, '#33363B', 0.8) +
    path('M0.4 13h3v14l-3 3z', { fill: '#1A1C1E' }) +
    label(6, 8.4, 'OMRON', { size: 2.6, color: INK, weight: 600 }) +
    label(6, 14.4, 'NX1P2', { size: 4.2, color: INK, weight: 700 }) +
    label(6, 18.4, model.name.split('-')[1] ?? '', { size: 2.2, color: SOFT }) +
    label(6, 28, 'SD', { size: 2.2, color: SOFT }) +
    recess(4, 32.4, 20.4, 40, '#1D1F21') +
    ports
      .map(
        (name, i) =>
          sideways(8, 35.4 + i * 19.4, portLamps(name, lamps).link) +
          label(6.6, 42.7 + i * 19.4, name.split(' ')[0] ?? '', {
            size: 1.8,
            color: INK,
            anchor: 'middle',
            rotate: -90,
          }),
      )
      .join('') +
    cover(0.4, 73.4, 24.2, 26, '#33363B', 0.8) +
    label(12.6, 88, 'BATTERY', { size: 1.9, color: SOFT, anchor: 'middle' }) +
    seam(26.4, 0.6, 26.4, h - 0.6) +
    each(wide ? 3 : 2, (i) => seam(cpu - 9 + i * 2.4, 0.6, cpu - 9 + i * 2.4, h - 0.6)) +
    pushBlock(inputs, 0.6, block, true) +
    pushBlock(outputs, 77.8, wide ? 83.4 : block, false) +
    (wide ? cover(112.4, 77.8, 21.2, 21.6, '#33363B', 0.6) + seam(112.8, 88.4, 133.2, 88.4) : '') +
    box(28.2, 23.2, block, 53.6, { fill: '#202225', r: 0.6, stroke: '#000000', sw: 0.25 }) +
    each(2, (i) =>
      path(`M${i ? 28 + block : 28.4} 31l${i ? -3.6 : 3.6} 4v30l${i ? 3.6 : -3.6} 4z`, { fill: '#17191B' }),
    ) +
    tag(28.8, 26.6, 'IN') +
    nameRows(inputs, 26.6, 2.9, { ...ink, lamp: 'in' }) +
    tag(28.8, 75.6, 'OUT') +
    nameRows(outputs, 72.2, 2.9, { ...ink, lamp: 'out' }) +
    lampRows(param('leds', []), lamps)
      .map((one, i) => lampAt(36, 32.2 + i * 2.9, one))
      .join('') +
    ports
      .map((name, i) => {
        const top = 49.4 + i * 10.3
        const [port = '', bus = ''] = name.split(' ')
        return (
          label(32.8, top - 0.4, port, { size: 1.4, color: SOFT }) +
          label(38, top - 0.4, bus, { size: 1.6, color: INK, max: 8.4 }) +
          bracket(33.4, top + 0.8, top + 7.6) +
          lampRows(net, portLamps(name, lamps), true)
            .map((one, k) => lampAt(36, top + 1.6 + k * 2.6, one, { size: 1.7 }))
            .join('')
        )
      })
      .join('') +
    each(slots, (i) => {
      const x = (wide ? 47.4 : 48) + i * 38.6
      return (
        cover(x, 31.8, 35.4, 36.4, '#3A3D42', 0.6) +
        each(2, (k) =>
          box(x + 8, k ? 64.6 : 31.2, 19.4, 4.2, { fill: '#1A1C1E', r: 0.5, stroke: '#000000', sw: 0.2 }),
        ) +
        (wide ? label(x + 3, 38, String(i + 1), { size: 2.6, color: SOFT }) : '')
      )
    })
  )
}

/** Lamp column of NX102 and NX502. POWER is not in it: it stands on the terminal block. */
const nxLamps = (x: number, h: number, s: Scene) => {
  const place: Record<string, number> = { RUN: 16.6, ERROR: 20.4, BUSY: 24.3, 'SD PWR': 34.7, 'SD BUSY': 38.6 }
  const net = s.param<string[]>('net_leds', [])
  return (
    box(x - 1, 0.4, 2, 4.8, { fill: '#060708' }) +
    box(x - 1, 14.2, 2, h - 14.8, { fill: '#060708' }) +
    lampRows(s.param('leds', []), s.lamps)
      .map((one) => (place[one[0]] ? lampAt(x, place[one[0]]!, one, { text: one[0].replace('SD ', '') }) : ''))
      .join('') +
    label(x - 3, 37.4, 'SD', { size: 1.9, color: INK, anchor: 'end' }) +
    bracket(x - 2.6, 34.7, 38.6) +
    portNames(s.model)
      .map((name, i) => {
        const y = 52.9 + i * 18.15
        return (
          label(x - 3, y + 4.4, name.split(' ')[0] ?? '', { size: 1.8, color: INK, anchor: 'end', max: 6.4 }) +
          bracket(x - 2.6, y, y + 7.7) +
          lampRows(net, portLamps(name, s.lamps), true)
            .map((one, k) => lampAt(x, y + k * 3.85, one, { max: 7.4 }))
            .join('')
        )
      })
      .join('')
  )
}

/** Terminal block for the supply: POWER lamp on top, then wire holes and release holes in turns. */
function nxSupply(x: number, on: Lamps) {
  const block =
    box(x, 0.6, 11.6, 98.8, { fill: '#3C3F43', r: 0.5, stroke: '#000000', sw: 0.25 }) +
    box(x + 1.8, 1, 8, 3.6, { fill: '#5C6166', r: 0.4 }) +
    box(x + 0.4, 4.8, 10.8, 14.6, { fill: '#0C0D0E' }) +
    box(x + 1.8, 20.4, 8, 8.4, { fill: '#5C6166', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    box(x + 2.8, 21.6, 6, 6, { fill: '#33363B', r: 0.4 }) +
    each(16, (i) => {
      const [row, column] = [Math.floor(i / 2), i % 2]
      const [cx, cy] = [x + 3.4 + column * 4.9, 36.8 + row * 7.6]
      // Rows 2, 4, 6 and 8 open the spring for a tool. Only the others take a wire.
      if (row % 2) return disc(cx, cy, 1.9, { fill: '#8B9197', stroke: '#000000', sw: 0.2 })
      const hole = disc(cx, cy, 2.1, { fill: '#0D0F10', stroke: '#8B9197', sw: 0.35 })
      return contact(row + column, hole)
    }) +
    // The number of a row is printed at both edges, above the hole; the letters of the columns on top.
    each(16, (i) =>
      label(x + (i % 2 ? 10.8 : 0.8), 35.3 + Math.floor(i / 2) * 7.6, String(Math.floor(i / 2) + 1), {
        size: 1.4,
        color: INK,
        anchor: 'middle',
      }),
    ) +
    each(2, (i) => label(x + 3.4 + i * 4.9, 32.4, i ? 'B' : 'A', { size: 1.7, color: INK, anchor: 'middle' }))
  return (
    part('terminals', block) +
    led(x + 9.6, 13.2, on.power, 'green', { w: 1.9, h: 1.9, name: 'POWER' }) +
    label(x + 8.2, 13.9, 'POWER', { size: 1.7, color: INK, anchor: 'end', max: 6.8 })
  )
}

/** Cover beside the ports with a finger recess on both sides. */
const nxFront = (x: number, w: number, h: number) =>
  box(x, 0.4, w, h - 0.8, { fill: '#2B2E32', r: 0.6, stroke: '#000000', sw: 0.25 }) +
  each(2, (i) => path(`M${i ? x + w : x} 30.4l${i ? -1.8 : 1.8} 2.2v48l${i ? 1.8 : -1.8} 2.2z`, { fill: '#0C0D0E' }))

const nx102: Template = (s) => {
  const { w, h, model, lamps } = s
  const cpu = w - END
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NJ, 1) +
    // The battery is under the cover on top, the card and the switches are behind the lamps.
    cover(0.4, 0.4, 24.8, 27.6, '#33363A', 0.6) +
    seam(5.3, 1, 5.3, 27.6) +
    label(15, 16.4, 'BATTERY', { size: 1.9, color: SOFT, anchor: 'middle' }) +
    portNames(model)
      .map((name, i) => {
        const y = 28.6 + i * 24
        return (
          box(0.8, y, 24.4, i < 2 ? 23.4 : 22.4, { fill: '#25282B', r: 0.5, stroke: '#000000', sw: 0.25 }) +
          recess(7, y + 3, 17.4, 17, '#121415') +
          sideways(9.4, y + 4.2, portLamps(name, lamps).link) +
          label(4.8, y + 11.5, name.split(' ')[0] ?? '', { size: 1.9, color: SOFT, anchor: 'middle', rotate: -90 })
        )
      })
      .join('') +
    nxFront(26.4, 21.8, h) +
    label(37, 8.6, 'OMRON', { size: 2.8, color: INK, weight: 700, anchor: 'middle' }) +
    label(37, 12.8, 'NX1', { size: 3.8, color: INK, weight: 700, anchor: 'middle' }) +
    nxLamps(37, h, s) +
    path(`M48.6 0.6H54V${h - 0.6}H48.6Z`, { fill: '#1A1C1E' }) +
    label(51.9, 60, model.name, { size: 2.3, color: SOFT, anchor: 'middle', rotate: -90 }) +
    nxSupply(54.2, lamps)
  )
}

const nx502: Template = (s) => {
  const { w, h, model, lamps } = s
  const cpu = w - END
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NJ, 1) +
    // The door hides the card, the switches and the battery.
    cover(0.4, 0.4, 28.6, h - 0.8, '#2F3236', 0.8) +
    path('M0.4 13l3.4 4.4v60l-3.4 4.4z', { fill: '#17191B' }) +
    label(15, 9.6, 'NX5', { size: 5, color: INK, weight: 700, anchor: 'middle' }) +
    label(15, 14, model.name, { size: 2.2, color: SOFT, anchor: 'middle' }) +
    label(8, 27, 'SD', { size: 2.4, color: SOFT }) +
    nxFront(30.6, 12.4, h) +
    box(43.4, 0.4, 26.4, h - 0.8, { fill: '#17191B', r: 0.5, stroke: '#000000', sw: 0.25 }) +
    label(54.4, 9.4, 'OMRON', { size: 2.6, color: INK, weight: 700, anchor: 'middle' }) +
    nxLamps(54.4, h, s) +
    nxFront(70.4, 13.2, h) +
    cover(85, 0.6, 31, 27.6, '#33363A', 0.6) +
    portNames(model)
      .map((name, i) => {
        const y = 28.8 + i * 23.7
        const [port = '', bus = ''] = name.split(' ')
        return (
          box(85, y, 31, 23, { fill: '#25282B', r: 0.5, stroke: '#000000', sw: 0.25 }) +
          recess(91.4, y + 2.6, 18.4, 17.6, '#121415') +
          sideways(94, y + 4.1, portLamps(name, lamps).link) +
          label(89.2, y + 11.4, port, { size: 2, color: INK, anchor: 'middle', rotate: -90 }) +
          label(113.6, y + 11.4, bus, { size: 1.8, color: SOFT, anchor: 'middle', rotate: -90 })
        )
      })
      .join('') +
    nxSupply(cpu - 12, lamps)
  )
}

/** Block with a socket in a frame with cut corners; the latch points to the middle of the device. */
const nx7Port = (x: number, y: number, name: string, latch: 'left' | 'right', link: boolean) => {
  const [first, corner] = latch === 'right' ? [6.8, 1] : [27.3, -1]
  const edge = x + first
  return (
    box(x, y, 30.4, 20.6, { fill: '#25282B', r: 0.4, stroke: '#000000', sw: 0.25 }) +
    label(x + 16, y + 3.9, name, { size: 2.3, color: INK, anchor: 'middle' }) +
    line(x + 0.6, y + 4.9, x + 29.8, y + 4.9, '#000000', 0.3, 0.7) +
    each(2, (i) => {
      const at = i ? x + 29.8 : x + 0.6
      const to = i ? -1 : 1
      return path(`M${at} ${y + 4}h${2.6 * to}l${to} 0.9l${-to} 0.9h${-2.6 * to}z`, { fill: '#3A3D41' })
    }) +
    path(
      `M${edge + 1.4 * corner} ${y + 5.6}h${17 * corner}l${3.2 * corner} 3.4v6.6l${-3.2 * corner} 3.6h${-17 * corner}l${-1.4 * corner} -1.4v-10.8z`,
      { fill: '#121415', stroke: '#6A7076', sw: 0.3 },
    ) +
    lying(latch === 'right' ? edge + 1.3 : edge - 16.7, y + 6.4, latch, link, 15.4, 12)
  )
}

/**
 * NX701 with the doors on both sides taken off: push switch and DIP switch on the left, card switch,
 * battery and card slot on the right. Ports 1 and 2 are below each other on the left, port 3 on the right.
 */
const nx701: Template = ({ w, h, model, lamps, param }) => {
  const net = param<string[]>('net_leds', [])
  const small = { size: 1.9, color: INK }
  const lamp = (x: number, y: number, [name, lit, color]: ReturnType<typeof statusLed>, side: 'left' | 'right') =>
    ledColumn(x, y, 1, [[name, lit, color]], { ...small, w: 1.9, h: 1.4, side, max: 7.2 })
  const at: Record<string, [number, number, 'left' | 'right']> = {
    RUN: [66, 14.5, 'right'],
    ERROR: [66, 17.9, 'right'],
    BUSY: [66, 21.3, 'right'],
    'SD PWR': [79, 30.3, 'left'],
    'SD BUSY': [79, 33.7, 'left'],
  }
  // Heading of the lamps of each port, and the socket itself.
  const groups: [number, number, 'left' | 'right'][] = [
    [53, 46.5, 'right'],
    [53, 62.7, 'right'],
    [79, 62.7, 'left'],
  ]
  const sockets: [number, number, 'left' | 'right'][] = [
    [0.4, 53, 'right'],
    [0.4, 78.9, 'right'],
    [101.2, 78.9, 'left'],
  ]
  const ports = portNames(model)
  return (
    each(2, (i) => box(i ? 109 : 15, -1.9, 8, 3, { fill: METAL, r: 0.6, stroke: '#000000', sw: 0.2 })) +
    housing(0, 0, w, h, NJ, 1) +
    recess(0.4, 0.8, 30.4, 51.8, '#2B2E32') +
    pushButton(10.6, 7.6) +
    label(19, 9.4, 'ON', { ...small, anchor: 'middle' }) +
    path('M17 10.8H21M19.8 10.1L21.2 10.8L19.8 11.5', { stroke: INK, sw: 0.35 }) +
    uprightDip(9.4, 12.6, 8, 2.9, 'right', 'left') +
    label(3, 45, model.name, { size: 3.2, color: INK, weight: 700 }) +
    recess(101.2, 0.8, 30.4, 51.8, '#2B2E32') +
    label(120.4, 4.6, 'SD PWR', { ...small, anchor: 'middle' }) +
    pushButton(123.1, 9.1) +
    // Battery pack with its plug below it, and the card slot upright at the right edge.
    part(
      'battery',
      path('M118.6 43C118.6 46.6 119.6 48.2 121.8 48.2', { stroke: '#B33A34', sw: 0.8 }) +
        analogPlug(121.4, 45.6) +
        box(107, 12.8, 16, 31, { fill: '#C9CCCE', r: 2.4, stroke: '#000000', sw: 0.3 }) +
        box(108.8, 13.4, 2.6, 29.8, { fill: '#FFFFFF', r: 1.2, opacity: 0.35 }) +
        label(116, 28.3, 'BATTERY', { size: 2.4, color: PRINT, anchor: 'middle', rotate: -90 }),
    ) +
    cardSlot(125.6, 15.4, { w: 24, h: 3.6, vertical: true }) +
    path('M131.2 26.1v2.6l-1.5 -1.3z', { fill: SOFT }) +
    label(127.4, 43, 'SD', { size: 2.2, color: SOFT, anchor: 'middle' }) +
    // Dark gaps above the lower sockets, and the empty place above port 3.
    each(2, (i) => recess(i ? 101.2 : 0.4, 73.8, 30.4, 4.9, '#121415')) +
    box(112.6, 74.8, 1.2, 2.8, { stroke: '#6A7076', sw: 0.25 }) +
    box(101.2, 53, 30.4, 20.6, { fill: '#25282B', r: 0.4, stroke: '#000000', sw: 0.25 }) +
    line(101.8, 57.9, 131, 57.9, '#000000', 0.3, 0.7) +
    // Two covers with a hollow for the fingers, and between them the panel with the lamps.
    each(2, (i) => {
      const [left, side] = [i ? 81.2 : 31, i ? 1 : -1]
      return (
        box(left, 0.4, 20, h - 0.8, { fill: '#2B2E32', r: 0.4, stroke: '#000000', sw: 0.25 }) +
        path(`M${i ? 98.8 : 33.2} 26l${-4.2 * side} 5v38l${4.2 * side} 5.5z`, { fill: '#121415' }) +
        seam(i ? 98.8 : 33.2, 0.8, i ? 98.8 : 33.2, h - 0.8)
      )
    }) +
    box(51.1, 0.4, 29.9, h - 0.8, { fill: '#17191B', stroke: '#000000', sw: 0.25 }) +
    path(`M51.2 0.6h1v24.8l2.3 2.3v44.5l-2.3 2.3V${h - 0.6}h-1z`, { fill: '#2B2E32' }) +
    path(`M80.9 0.6h-1v24.8l-2.3 2.3v44.5l2.3 2.3V${h - 0.6}h1z`, { fill: '#2B2E32' }) +
    box(64.5, 0.6, 3, 4, { fill: '#3A3D41' }) +
    box(64.5, 12.6, 3, 71.4, { fill: '#3A3D41' }) +
    box(64.5, 95.2, 3, 4.2, { fill: '#3A3D41' }) +
    label(66, 8, 'OMRON', { size: 2.9, color: INK, weight: 700, anchor: 'middle' }) +
    label(66, 11.6, 'NX7', { size: 3.4, color: INK, weight: 700, anchor: 'middle' }) +
    lampRows(param('leds', []), lamps)
      .map((row) => {
        const place = at[row[0]]
        return place ? lamp(place[0], place[1], row, place[2]) : ''
      })
      .join('') +
    ['OPC UA', 'EtherNet/IP', 'EtherCAT']
      .map((text, i) => label(66, 87 + i * 3, text, { size: 2.1, color: SOFT, anchor: 'middle' }))
      .join('') +
    ports
      .map((name, i) => {
        const [x, y, side] = groups[i] ?? groups[0]!
        const [port = '', bus = ''] = name.split(' ')
        const anchor = side === 'right' ? 'start' : 'end'
        const [text, inner, to] = side === 'right' ? [55, 63.6, -1] : [77, 68.4, 1]
        return (
          label(text, y - 4, port, { ...small, size: 1.7, anchor }) +
          label(text, y - 2.1, bus, { ...small, size: 1.7, anchor, max: 8.6 }) +
          lampRows(net, portLamps(name, lamps), true)
            .map((row, k) => lamp(x, y + k * 3.4, row, side))
            .join('') +
          path(`M${inner + to * 0.9} ${y}h${-to * 0.9}v6.8h${to * 0.9}`, { stroke: SOFT, sw: 0.2 })
        )
      })
      .join('') +
    ports
      .map((name, i) => {
        const [x, y, latch] = sockets[i] ?? sockets[0]!
        return nx7Port(x, y, name, latch, portLamps(name, lamps).link)
      })
      .join('')
  )
}

/** DVI-I socket: 24 pins and the analog cross, with its two screws outside. */
const dvi = (x: number, y: number) =>
  part(
    'connector',
    each(2, (i) => disc(i ? x + 34 : x - 3, y + 4.6, 1.7, { fill: '#8C959B', stroke: '#000000', sw: 0.2 })) +
      box(x, y, 31, 9.4, { fill: '#AEB6BB', r: 1, stroke: '#000000', sw: 0.25 }) +
      box(x + 1.4, y + 1.2, 28.2, 7, { fill: '#E9EAE6', r: 0.7, stroke: '#4A4E53', sw: 0.4 }) +
      each(24, (i) => box(x + 3.2 + (i % 8) * 2, y + 2.2 + Math.floor(i / 8) * 2, 1, 1, { fill: '#2B2B2B' })) +
      path(`M${x + 21.2} ${y + 4.7}h6M${x + 24.2} ${y + 2.1}v5.2`, { stroke: '#2B2B2B', sw: 0.5 }),
    'DVI-I',
  )

/**
 * Plug of the box PC; the contacts are counted along the upper row first. The one with two rows is held by
 * screws, the other by latches.
 */
const boxPlug = (x: number, y: number, w: number, h: number, columns: number, rows: number) => {
  const step = (w - 7) / columns
  const size = Math.min(step, h / rows) * 0.62
  return part(
    'terminals',
    box(x, y, w, h, { fill: '#2B2D30', r: 0.8, stroke: '#000000', sw: 0.25 }) +
      each(rows > 1 ? 2 : 0, (i) => screw(i ? x + w - 1.9 : x + 1.9, y + h * 0.75, 1.3)) +
      each(rows * columns, (i) => {
        const cx = x + 3.5 + ((i % columns) + 0.5) * step
        const cy = y + ((Math.floor(i / columns) + 0.5) * h) / rows
        return contact(
          i,
          box(cx - size / 2, cy - size / 2, size, size, { fill: '#0A0C0D', r: 0.3, stroke: '#6A7076', sw: 0.25 }) +
            box(cx - size * 0.15, cy - size * 0.15, size * 0.3, size * 0.3, { fill: '#C9A24A' }),
        )
      }),
  )
}

const ny: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (param('kind', 'panel') === 'panel') {
    const a = picture(s, 50, 50)
    return (
      housing(0, 0, w, h, '#8D9296', 2.4) +
      box(3, 3, w - 6, h - 6, { fill: '#3A3D40', r: 1.6 }) +
      box(4.4, 4.4, w - 8.8, h - 8.8, { fill: '#121416', r: 1 }) +
      view(s, a) +
      label(w - 9, h - 8.6, 'OMRON', { size: 5, color: '#8D9296', anchor: 'end', weight: 600 })
    )
  }
  const steel = '#A9ADB0'
  const text = { size: 2.2, color: PRINT, anchor: 'middle' as const }
  // Three layers on top of each other: cooling, computer and space for a card.
  return (
    housing(0, 0, w, 22, steel, 0.8) +
    recess(29, 0.4, 73, 7.2, '#8D9296') +
    vents(31, 1.6, 69, 4.8, 24, { vertical: true }) +
    vents(110, 3, 160, 3.4, 40, { vertical: true }) +
    label(w - 12, 15.4, model.name, { size: 4.4, color: PRINT, anchor: 'end', weight: 600 }) +
    housing(0, 22.6, w, 33.8, steel, 0.8) +
    box(6, 24.2, 270, 29.6, { fill: '#D3D5D6', r: 0.8, stroke: '#5E6468', sw: 0.3 }) +
    housing(0, 57, w, h - 57, steel, 0.8) +
    each(6, (i) => screw(i % 2 ? w - 6 : 6.4, [11.5, 39.4, 73.4][Math.floor(i / 2)]!, 2)) +
    label(11.6, 28.4, 'OMRON', { size: 2.8, color: PRINT, weight: 700 }) +
    label(23.4, 28.4, 'NY-series', { size: 2.4, color: PRINT }) +
    boxPlug(20, 31, 20.8, 12.6, 2, 1) +
    label(26.9, 46.8, '+', { ...text, size: 2.8 }) +
    label(33.9, 46.6, '−', { ...text, size: 2.8 }) +
    label(30.4, 50.6, 'DC24V', text) +
    lampRows(param('leds', []), lamps)
      .map(([name, lit, color], i) => {
        const x = 46 + i * 10
        return led(x, 25.6, lit, color, { w: 7, h: 1.6, name }) + label(x, 29.8, name, { ...text, size: 2 })
      })
      .join('') +
    part(
      'button',
      disc(49.2, 41.7, 5, { fill: '#8D9296', stroke: '#2B2B2B', sw: 0.3 }) +
        path('M49.2 38.6v3M46.9 40a3.1 3.1 0 1 0 4.6 0', { stroke: '#2B2B2B', sw: 0.6 }),
    ) +
    label(49.2, 50.6, 'ON/OFF', { ...text, max: 9 }) +
    boxPlug(57.8, 32.6, 19.2, 11.2, 3, 2) +
    label(67.4, 50.6, 'I/O', text) +
    // The left pair is USB 3.0 with its blue inside, the right pair USB 2.0.
    each(portCount(model, 'usb_a'), (i) => {
      const [x, y] = [84.4 + Math.floor(i / 2) * 19.8, 28.8 + (i % 2) * 8]
      return usb(x, y, 'a') + (i < 2 ? box(x + 2.1, y + 3, 8.8, 1.4, { fill: '#2F62B5' }) : '')
    }) +
    label(90.9, 50.6, 'USB SS', text) +
    label(110.7, 50.6, 'USB', text) +
    each(
      portCount(model, 'ethernet'),
      (i) =>
        // The latch and the lamps are on top.
        group(139.4 + i * 17.6, 44.2, rj45(0, 0, { link: lamps.link, w: 16.4, h: 13.4 }), 180) +
        label(131.2 + i * 17.6, 47.4, String(portCount(model, 'ethernet') - i), text),
    ) +
    label(148.8, 51.4, 'ETHERNET', text) +
    each(param('dvi', 0), () => dvi(184.8, 30.8) + label(200.3, 44.6, 'DVI-I', text)) +
    each(
      portCount(model, 'sd'),
      () => cardSlot(183, 48.6, { w: 27, h: 3.4 }) + label(212.6, 51.4, 'SD', { ...text, anchor: 'start' }),
    ) +
    each(portCount(model, 'rs232'), () => dsub(228.6, 31, 9, { male: true }) + label(244, 50.6, 'RS-232C', text)) +
    // Covers over the places for a drive and a card.
    each(
      2,
      (i) =>
        cover(i ? 152 : 40, 63, 94, 21, '#BCC0C2', 0.6) +
        cover(i ? 146.6 : 134.6, 65, 5, 17, '#8D9296', 0.6) +
        vents((i ? 152 : 40) + 6, 67, 82, 13, 3, { color: '#5E6468' }),
    )
  )
}

/* ---------- Panels ---------- */

interface Area {
  x: number
  y: number
  w: number
  h: number
}

interface Frame {
  fill: string
  ink: string
  /** Colour of the step along the edge. */
  step: string
}
const IVORY: Frame = { fill: '#DAD6C8', ink: '#4A473F', step: '#A9A493' }
const SILVER: Frame = { fill: '#B9BCBE', ink: '#33373A', step: '#80858A' }
const BLACK: Frame = { fill: '#2C2E32', ink: '#C5C9CC', step: '#5A5F64' }

/** The last letter of an order code is the frame colour: B black, S silver, none ivory. */
const frameOf = (m: Model): Frame =>
  ({ B: BLACK, S: SILVER })[/\d([BS])(?:-V\d)?$/.exec(m.order_code ?? '')?.[1] ?? ''] ?? IVORY

/** Visible picture in its true size, with its centre given in percent of the front. */
function picture({ w, h, model, param }: Scene, cx: number, cy: number): Area {
  const ratio = (model.screen?.px_width ?? 4) / (model.screen?.px_height ?? 3)
  const high = ((model.screen?.inches ?? 5.7) * 25.4) / Math.hypot(ratio, 1)
  const [pw = 100, ph = 75] = param<number[]>('display_mm', [high * ratio, high])
  const k = Math.min(1, (w * 0.94) / pw, (h * 0.9) / ph)
  return { x: (w * cx) / 100 - (pw * k) / 2, y: (h * cy) / 100 - (ph * k) / 2, w: pw * k, h: ph * k }
}

const around = (a: Area, by: number, fill: string, r = 1) =>
  box(a.x - by, a.y - by, a.w + 2 * by, a.h + 2 * by, { fill, r })

const view = ({ lamps }: Scene, a: Area, mono = false) => screen(a.x, a.y, a.w, a.h, lamps.power, { mono })

/** Flat frame with the thin step along its edge. */
const front = (w: number, h: number, f: Frame, inset: number, r = 3) =>
  housing(0, 0, w, h, f.fill, r) +
  box(inset, inset, w - 2 * inset, h - 2 * inset, { stroke: f.step, sw: 0.5, r: Math.max(r - 1, 0.5) })

/** RUN lamp of a panel: green while it works, red after an error. */
const runColor = (on: Lamps) => (on.error ? 'red' : on.run ? 'green' : undefined)

const maker = (x: number, y: number, size: number, color: string) =>
  label(x, y, 'OMRON', { size, color, anchor: 'end', weight: 600 })

const nt: Template = (s) => {
  const { w, h, lamps, model, param } = s
  const f = frameOf(model)
  const keys = param<string>('keys', 'none') !== 'none'
  const mono = w < 194 || keys
  const a = keys ? picture(s, 32, 40) : picture(s, 50, 51)
  const by = keys ? 6 : Math.min(a.x, a.y) * 0.42
  // The older NT fronts slope down to the glass on all four sides.
  const corners = [
    [2.4, 2.4, a.x - by, a.y - by],
    [w - 2.4, 2.4, a.x + a.w + by, a.y - by],
    [2.4, h - 2.4, a.x - by, a.y + a.h + by],
    [w - 2.4, h - 2.4, a.x + a.w + by, a.y + a.h + by],
  ]
  const k = Math.max(1, w / 190)
  const status = (x: number, y: number) =>
    lampRows(['POWER', 'RUN'], lamps)
      .map(
        ([name, lit, color], i) =>
          led(x + (1.2 + i * 18) * k, y, lit, color, { r: 1.2 * k }) +
          label(x + (4 + i * 18) * k, y + 0.95 * k, name, { size: 2.6 * k, color: f.ink }),
      )
      .join('')
  if (!keys) {
    return (
      front(w, h, f, 2.4, 2.4) +
      corners.map(([x1, y1, x2, y2]) => line(x1!, y1!, x2!, y2!, f.step, 0.4, 0.8)).join('') +
      box(2.6, h - (h - a.y - a.h) + by, w - 5.2, h - a.y - a.h - by - 2.6, { fill: '#000000', opacity: 0.05 }) +
      around(a, by, '#6D6F6B', 1.4) +
      around(a, by * 0.55, '#1B1D1F', 1) +
      view(s, a, mono) +
      status(a.x, (a.y - by) / 2 + 1) +
      maker(a.x + a.w, h - (h - a.y - a.h - by) / 2 + 1, Math.min(5, w / 48), f.ink)
    )
  }
  const pad = ['7', '8', '9', '▴', '4', '5', '6', '▾', '1', '2', '3', 'CLR', '0', '.', '±', 'ENT']
  const px = w * 0.635
  const step = Math.min((w * 0.33) / 4, (h * 0.76) / 4)
  return (
    front(w, h, f, 2.4, 2.4) +
    around(a, by, '#6D6F6B', 1.4) +
    around(a, by * 0.5, '#101213', 1) +
    view(s, a, true) +
    status(a.x, 8) +
    each(4, (i) =>
      button(a.x + 3 + i * ((a.w - 18) / 3), a.y + a.h + by + 9, 12, 9, '#CFD3D5', `F${i + 1}`, '#2B2B2B'),
    ) +
    box(px - 4, h / 2 - step * 2 - 4, step * 4 + 6, step * 4 + 7, { fill: '#000000', r: 2, opacity: 0.28 }) +
    pad
      .map((key, i) => {
        const system = i % 4 === 3
        return button(
          px + (i % 4) * step,
          h / 2 - step * 2 + Math.floor(i / 4) * step,
          step - 2.6,
          step - 2.6,
          system ? '#7E98AB' : '#CFD3D5',
          key,
          '#1D2022',
        )
      })
      .join('') +
    maker(a.x + a.w, h - 5.4, 4.2, f.ink)
  )
}

/** The RUN window of the NS panels: a small triangle with its name below. */
const nsRun = (x: number, y: number, on: Lamps, ink: string) => {
  const color = LED[runColor(on) ?? 'green']
  const lit = Boolean(runColor(on))
  return (
    group(
      x,
      y,
      (lit ? path('M-4.2 -5L5 0L-4.2 5Z', { fill: color, opacity: 0.32 }) : '') +
        path('M-2.2 -2.6L2.6 0L-2.2 2.6Z', { fill: lit ? color : '#5E6266', stroke: '#000000', sw: 0.2 }),
    ) + label(x, y + 6.6, 'RUN', { size: 2.7, color: ink, anchor: 'middle' })
  )
}

const ns: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const f = frameOf(model)
  if (param('handheld', false)) return handheld(s)
  const a = picture(s, 50, 50)
  const at = { left: [6, 33], right: [95, 46], top_left: [4, 13] }[param<string>('run_led', 'top_left')] ?? [4, 13]
  const inner = Math.min(8, a.x * 0.42, a.y * 0.42)
  return (
    front(w, h, f, w * 0.018, 4) +
    around(a, inner, '#8E9190', 2) +
    around(a, inner - 0.8, '#7C807F', 1.4) +
    around(a, 1.6, '#17191B', 0.8) +
    view(s, a) +
    nsRun((w * at[0]!) / 100, (h * at[1]!) / 100, lamps, f.ink) +
    (param('function_keys', false)
      ? each(8, (i) => button(i < 4 ? 14 : w - 32, a.y + 26 + (i % 4) * 50, 18, 14, '#E2E4E4', `F${i + 1}`, '#33373A'))
      : '') +
    maker(a.x + a.w, a.y / 2 - inner / 2 + 1.4, Math.max(3.6, Math.min(7, w / 52)), f.ink)
  )
}

/** NSH5: rubber edge, strap on the left, emergency stop at the top right. */
const handheld: Template = (s) => {
  const { w, h, model } = s
  s.shadow = { top: 0, r: 20 }
  const a = picture(s, 47, 48)
  const red = /SQR/.test(model.order_code ?? '')
  const stop = { x: w - 29, y: 31 }
  const key = (x: number, y: number, n: number) => button(x, y, 15, 12, '#C9CDD0', `F${n}`, '#24272A')
  return (
    box(0, 0, w, h, { fill: '#1A1C1E', r: 20 }) +
    box(0.6, 0.6, w - 1.2, h - 1.2, { stroke: '#FFFFFF', sw: 0.5, r: 19.4, opacity: 0.16 }) +
    each(9, (i) => box(1.2, 50 + i * 9, 3, 5, { fill: '#34373B', r: 1 })) +
    box(6.4, 6.4, w - 12.8, h - 12.8, { fill: '#3A3D42', r: 15, stroke: '#000000', sw: 0.4 }) +
    box(7.2, 7.2, w - 14.4, h - 14.4, { stroke: '#FFFFFF', sw: 0.4, r: 14.2, opacity: 0.14 }) +
    around(a, 7, '#26282B', 3) +
    around(a, 1.8, '#0E1011', 1) +
    view(s, a) +
    disc(stop.x + 0.6, stop.y + 1, 17.4, { fill: '#000000', opacity: 0.3 }) +
    disc(stop.x, stop.y, 17, { fill: red ? '#E8B800' : '#6A6F74', stroke: '#000000', sw: 0.3 }) +
    disc(stop.x, stop.y, 14, { fill: red ? '#C9201A' : '#9A9FA3', stroke: '#000000', sw: 0.3 }) +
    disc(stop.x, stop.y, 10.4, { stroke: '#FFFFFF', sw: 0.6, opacity: 0.25 }) +
    each(4, (i) => key(21, a.y + 2 + i * 22.6, i + 1)) +
    each(3, (i) => key(w - 36, a.y + 24.6 + i * 22.6, i + 5)) +
    each(3, (i) => key(w * 0.47 - 7.5 + (i - 1) * 24, a.y + a.h + 14, i + 8)) +
    maker(a.x + a.w, a.y - 12, 4.6, '#C5C9CC')
  )
}

const nb: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const f = frameOf(model)
  const a = picture(s, 50, 50)
  const rim = Math.min(6, a.x * 0.4, a.y * 0.4)
  const top = (a.y - rim) / 2
  return (
    front(w, h, f, w * 0.022, 3) +
    around(a, rim + 0.6, '#4A4F54', 1.4) +
    around(a, rim, '#0C0E10', 1.2) +
    view(s, a) +
    (param('front_led', true)
      ? box(a.x - 0.6, top - 2.9, 7.2, 4, { fill: '#0C0E10', r: 0.5 }) +
        led(a.x + 3, top - 0.9, lamps.power, 'green', { w: 5, h: 2, off: '#4A4F54' }) +
        label(a.x + 3, top + 4, 'POWER', { size: 2.2, color: f.ink, anchor: 'middle' })
      : '') +
    maker(w - Math.max(w * 0.05, 7), h - top + 1.4, Math.max(3.2, Math.min(5.4, w / 44)), f.ink)
  )
}

const na: Template = (s) => {
  const { w, h, model, lamps } = s
  const f = frameOf(model)
  const [, dh = 91] = s.param<number[]>('display_mm', [152, 91])
  const a = picture(s, 50, ((h - dh) * 0.4 + dh / 2) / (h / 100))
  const cut = Math.round(h * 0.02)
  const mid = Math.round(h * 0.52)
  // The four corners are cut off, and below the middle the sides step in a little.
  const outline = (d: number) => {
    const low = d + 1.4
    return (
      `M${cut + d} ${d}H${w - cut - d}l${cut} ${cut}V${mid}l-1.4 2V${h - cut - d}l${-cut} ${cut}` +
      `H${cut + low}l${-cut} ${-cut}V${mid + 2}l-1.4 -2V${cut + d}Z`
    )
  }
  const below = a.y + a.h + (h - a.y - a.h) * 0.5
  const k = w / 260
  const lampY = a.y / 2 - a.x * 0.08
  return (
    path(outline(0), { fill: f.fill, stroke: '#0B0F12', sw: 0.5 }) +
    path(outline(0.7), { stroke: '#FFFFFF', sw: 0.5, opacity: 0.2 }) +
    each(2, (i) => line(i ? w - 1.4 : 1.4, mid, i ? w - a.x * 0.42 : a.x * 0.42, mid, f.step, 0.7)) +
    // Brushed metal.
    each(Math.floor(h / 6), (i) => line(4, 4 + i * 6, w - 4, 4 + i * 6, '#FFFFFF', 0.25, 0.05)) +
    around(a, a.x * 0.2, '#0E1011', 1.4) +
    view(s, a) +
    each(3, (i) => {
      const x = w / 2 + (i - 1) * 25 * k
      return (
        disc(x, below, 5 * k, { fill: '#17191B', stroke: f.step, sw: 0.5 }) +
        box(x - 2.4 * k, below + 1.7 * k, 4.8 * k, 0.8 * k, { fill: '#35506B', r: 0.4 }) +
        label(x, below + 0.7 * k, `F${i + 1}`, { size: 3.6 * k, color: INK, anchor: 'middle' })
      )
    }) +
    led(w * 0.92, lampY, Boolean(runColor(lamps)), runColor(lamps) ?? 'green', {
      w: 7 * k,
      h: 1.8 * k,
      off: '#4A4F54',
    }) +
    label(w * 0.92 - 5 * k, lampY + k, 'RUN', { size: 2.8 * k, color: f.ink, anchor: 'end' }) +
    maker(w - a.x * 0.42, h * 0.92 + 2, Math.min(7, w / 50), f.ink)
  )
}

const nv: Template = (s) => {
  const { w, h, model } = s
  const f: Frame = { fill: '#C9CBCA', ink: '#4A4E52', step: '#8E9293' }
  const a = picture(s, 50, w > 140 ? 47 : 48)
  return (
    front(w, h, f, 2.2, 2) +
    around(a, Math.min(5, a.y * 0.5) + 0.7, '#A5A8A8', 1.6) +
    around(a, Math.min(5, a.y * 0.5), '#121416', 1.2) +
    // M in the type means a monochrome picture, S a colour one.
    view(s, a, model.name.includes('-M')) +
    maker(w - 6, h - 4.2, 3.4, f.ink)
  )
}

export const omron: Record<string, Template> = {
  'omron-cpm1a': cpm1a,
  'omron-cpm2a': cpm2a,
  'omron-cp1e': cp1e,
  'omron-cp1l': cp1l,
  'omron-cp1h': cp1h,
  'omron-cp2e': cp2e,
  'omron-cj1': cj1,
  'omron-cj2': cj2,
  'omron-cs1': cs1,
  'omron-nj': nj,
  'omron-nx1p': nx1p,
  'omron-nx102': nx102,
  'omron-nx502': nx502,
  'omron-nx701': nx701,
  'omron-ny': ny,
  'omron-nt': nt,
  'omron-ns': ns,
  'omron-nb': nb,
  'omron-na': na,
  'omron-nv': nv,
}
