import type { Model } from '../api/types.ts'
import {
  box,
  button,
  cardSlot,
  cover,
  dial,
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
  if (/^(ENET|DH)/.test(name)) return [name, on.link, 'green']
  if (name.startsWith('BAT')) return [name, false, 'yellow']
  return statusLed(name, on)
}

/** Named lamps, filled row by row. */
const lampGrid = (
  x: number,
  y: number,
  cols: number,
  dx: number,
  dy: number,
  names: string[],
  on: Lamps,
  s: { size?: number; color?: string } = {},
) =>
  names
    .map((text, i) => {
      const [name, lit, color] = lamp(text, on)
      const cx = x + (i % cols) * dx
      const cy = y + Math.floor(i / cols) * dy
      const size = s.size ?? 2
      return (
        led(cx, cy, lit, color, { w: 2.2, h: 1.4 }) +
        label(cx + 2, cy + size * 0.36, name, { size, color: s.color ?? INK, max: dx - 4 })
      )
    })
    .join('')

/** Lamps of inputs or outputs with their numbers. */
const pointLamps = (x: number, y: number, pitch: number, count: number, side?: 'in' | 'out', first = 0) =>
  each(
    count,
    (i) =>
      led(x + i * pitch, y, false, 'yellow', {
        w: Math.min(1.9, pitch * 0.55),
        h: 1.2,
        io: side && [side, first + i],
      }) +
      label(x + i * pitch, y + 2.9, String(first + i), {
        size: Math.min(1.7, pitch * 0.5),
        color: DIM,
        anchor: 'middle',
      }),
  )

/**
 * Key switch of the processors. The program does not read the position of the
 * key, so it always stands in the middle.
 */
const keySwitch = (cx: number, cy: number, r = 4.2, size = 2) =>
  disc(cx, cy, r + 1.1, { fill: '#0D0F11' }) +
  disc(cx, cy, r, { fill: '#B7BDC1', stroke: '#000000', sw: 0.25 }) +
  disc(cx, cy, r * 0.66, { fill: '#8D959A', stroke: '#000000', sw: 0.15 }) +
  box(cx - r * 0.11, cy - r * 0.5, r * 0.22, r, { fill: '#15181A', r: 0.2 }) +
  label(cx, cy - r - 2, 'REM', { size, color: INK, anchor: 'middle' }) +
  label(cx - r - 1.8, cy - r * 0.35, 'RUN', { size, color: INK, anchor: 'end' }) +
  label(cx + r + 1.8, cy - r * 0.35, 'PROG', { size, color: INK })

/** Three-position mode slide of the CompactLogix. */
const modeSlide = (x: number, y: number, h = 11, size = 2) =>
  slider(x, y, 3.8, h, 0.5) +
  ['RUN', 'REM', 'PROG'].map((t, i) => label(x + 5.2, y + h * (0.2 + i * 0.3) + 0.7, t, { size, color: INK })).join('')

/** Round 8-pin socket of the small controllers. */
const miniDin = (cx: number, cy: number, r = 5.4) =>
  disc(cx, cy, r + 1, { fill: '#101214' }) +
  disc(cx, cy, r, { fill: '#2B2F32', stroke: '#9AA2A7', sw: r * 0.14 }) +
  box(cx - r * 0.2, cy + r * 0.3, r * 0.4, r * 0.36, { fill: '#0B0D0E' }) +
  (
    [
      [-0.42, -0.42],
      [0, -0.5],
      [0.42, -0.42],
      [-0.52, 0],
      [0, -0.06],
      [0.52, 0],
      [-0.44, 0.42],
      [0.44, 0.42],
    ] as const
  )
    .map(([x, y]) => disc(cx + x * r, cy + y * r, r * 0.1, { fill: '#C9B26A' }))
    .join('')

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
  // Channel 1A sits lowest, just above the memory module and channel 0.
  const channels = [...param<string[]>('dh_channels', ['1A', '1B'])].reverse()
  const face = w - 5
  const top = 82
  const block = 24
  const dhTop = net || channels.length < 3 ? top + 48 : top
  const channel = (name: string, i: number) => {
    const y = dhTop + i * block
    return (
      label(3, y + 2.6, `CH ${name}`, { size: 2.2, color: INK, weight: 600 }) +
      led(face - 5, y + 1.8, false, 'green', { r: 0.9 }) +
      miniDin(9.2, y + 12.6, 4.8) +
      group(face - 1.6, y + 4.8, terminals(0, 0, 3, { pitch: 5, height: 8, color: PLUG_GREEN }), 90)
    )
  }
  return (
    housing(0, 0, w, h, '#2B2D30', 0.6) +
    box(face, 1, w - face - 0.9, h - 2.4, { fill: '#2F4E7E' }) +
    grip(4, 1.4, w - 13, 8, '#3A3E42') +
    grip(4, h - 9.8, w - 13, 8, '#3A3E42') +
    box(1.6, 12, face - 2.6, 12.5, { fill: '#2F4E7E', r: 0.5 }) +
    label(face / 2 + 0.4, 18.4, model.name, {
      size: 4,
      color: '#FFFFFF',
      anchor: 'middle',
      weight: 700,
      max: face - 5,
    }) +
    label(face / 2 + 0.4, 22.6, model.order_code ?? '', {
      size: 2.2,
      color: '#D5DEEA',
      anchor: 'middle',
      max: face - 5,
    }) +
    recess(1.6, 27, face - 2.6, 25, PIT, 0.5) +
    lampGrid(5.4, 31.4, 1, 20, 5.4, param<string[]>('leds', []), lamps, { size: 2.5 }) +
    keySwitch(face / 2 - 0.4, 66, 4.8, 1.9) +
    seam(1.6, 77.5, face - 1, 77.5) +
    (net
      ? label(3, top + 1.6, 'CH 2', { size: 2.2, color: INK, weight: 600 }) +
        led(face - 5, top + 0.8, lamps.link, 'green', { r: 0.9 }) +
        dsub(8, top + 4, 15, { vertical: true, length: 39 })
      : channels.length < 3
        ? cover(3, top - 1, face - 5.4, 45, '#35383C', 0.6) +
          label(face / 2, top + 22, 'CH 2', { size: 2.2, color: '#7C848A', anchor: 'middle' })
        : '') +
    channels.map(channel).join('') +
    cover(3, 181, face - 5.4, 27, '#35383C', 0.6) +
    label(face / 2, 193.6, 'MEMORY', { size: 2.2, color: DIM, anchor: 'middle' }) +
    label(face / 2, 197, 'MODULE', { size: 2.2, color: DIM, anchor: 'middle' }) +
    label(3, 217, 'CH 0', { size: 2.2, color: INK, weight: 600 }) +
    dsub(8, 220, 25, { vertical: true, length: 53 }) +
    label(face / 2, 280, 'RS-232 / 422 / 423', { size: 2, color: DIM, anchor: 'middle', max: face - 4 })
  )
}

/* -------------------------------------------------------------- SLC 500 */

/** Eight-pole socket without lamps, for DH-485. */
const jack = (x: number, y: number) =>
  box(x, y, 14, 12, { fill: '#0B0D0E', r: 0.5, stroke: '#8D959A', sw: 0.4 }) +
  path(`M${x + 2} ${y + 1.6}h10v6.4h-2.6v2.4h-4.8v-2.4h-2.6z`, { fill: '#25292C' }) +
  each(8, (i) => box(x + 3 + i * 1.06, y + 1.6, 0.5, 2.4, { fill: '#C9A24A' }))

const slc500: Template = ({ w, h, model, lamps, param }) => {
  const kind = param<string>('channel1', 'dh485')
  const [run, flt, batt, force, comm, serial] = param<string[]>('leds', [])
  const leds = [run, force, flt, comm, batt, serial].filter((x) => x !== undefined)
  // The 5/01 and 5/02 have neither key switch nor channel 0, only DH-485 and the battery door.
  const early = !portCount(model, 'rs232')
  const bay = 62
  const side = (y: number, text: string) => label(6.8, y, text, { size: 2, color: INK, anchor: 'middle', rotate: -90 })
  return (
    grip(w / 2 - 8, -1.8, 16, 4.6, '#6A6F73') +
    grip(w / 2 - 8, h - 2.8, 16, 4.6, '#6A6F73') +
    housing(0, 0, w, h, '#5C6165', 1) +
    box(1.8, 5, w - 3.6, h - 10, { fill: '#33373A', r: 0.8 }) +
    box(1.8, 5, w - 3.6, 8, { fill: '#C8CCCE', r: 0.8 }) +
    label(w / 2, 10.4, `${model.name} CPU`, {
      size: 3.3,
      color: '#1F2427',
      anchor: 'middle',
      weight: 700,
      max: w - 7,
    }) +
    recess(3.4, 15.4, w - 6.8, 19, PIT, 0.5) +
    lampGrid(6.4, 19.2, 2, 14, 5.6, leds, lamps, { size: 2.2 }) +
    (early
      ? cover(3.4, 38, w - 6.8, 58, '#3E4347', 0.8) +
        box(w / 2 - 6, 41, 12, 2, { fill: '#1C1F21', r: 0.8 }) +
        label(w / 2, 66, 'BATTERY', { size: 2.2, color: DIM, anchor: 'middle' }) +
        label(w / 2, 70, 'MEMORY MODULE', { size: 1.9, color: DIM, anchor: 'middle', max: w - 10 }) +
        recess(3.4, 100, w - 6.8, h - 107.5, '#24282B', 0.6) +
        label(w / 2, 107, 'DH-485', { size: 2.2, color: INK, anchor: 'middle', weight: 600 }) +
        jack(w / 2 - 7, 111)
      : keySwitch(w / 2, 50, 4.4, 2) + channels())
  )
  function channels() {
    return (
      recess(3.4, bay, w - 6.8, h - bay - 7.5, '#24282B', 0.6) +
      side(bay + 15, kind === 'ethernet' ? 'CH 1  ENET' : kind === 'dh_plus' ? 'CH 1  DH+' : 'CH 1  DH485') +
      (kind === 'ethernet'
        ? rj45(11.5, bay + 9, { link: lamps.link, w: 15, h: 13 })
        : kind === 'dh_plus'
          ? miniDin(19.5, bay + 8.4, 5) +
            terminals(12, bay + 17.4, 3, { pitch: 5, height: 9, color: PLUG_GREEN, type: 'plug' })
          : jack(12, bay + 9.5)) +
      line(4.6, bay + 31, w - 4.6, bay + 31, '#FFFFFF', 0.25, 0.25) +
      side(bay + 52, 'CH 0  RS232') +
      dsub(13, bay + 37, 9, { vertical: true, male: true, length: 31 })
    )
  }
}

/* ----------------------------------------------------------- MicroLogix */

/**
 * Terminal names from a short text: `I4-7` stands for four inputs, `O3` for one output, `V2` for the
 * supply of an output group and `?` for a terminal whose name was not found.
 */
const strip = (text: string, input: string, output: string, digits = 1) =>
  text.split(' ').flatMap((t) => {
    const [, kind, from, to] = /^([IO])(\d+)(?:-(\d+))?$/.exec(t) ?? []
    if (!kind) return [t === '?' ? '' : t.replace(/^V(?=\d?$)/, 'VAC/DC')]
    const first = Number(from)
    return Array.from(
      { length: Number(to ?? from) - first + 1 },
      (_, i) => (kind === 'I' ? input : output) + String(first + i).padStart(digits, '0'),
    )
  })

/** Upper and lower terminals of a MicroLogix, in the order of the maker's terminal layouts. */
function micrologixTerminals(series: string, code: string, points: number) {
  const dc = /B[WBX]B|DWD/.test(code)
  const fet = /B[BX]B/.test(code)
  const [plus, minus] = code.endsWith('DWD') ? ['+12/24V', '-'] : dc ? ['+24V', '24V-'] : ['L1', 'L2/N']
  // Only BWA types feed the sensors.
  const feed = /BWA/.test(code)
  const free = feed ? '+24V 24V-' : 'NU NU'
  const big = points > 24
  const each1 = 'V O0 V O1 V O2 V O3'
  if (series === '1000') {
    if (points === 20)
      return [
        strip(`${'? '.repeat(14)}I10-11 SHD IA/0 IA/1 IA- SHD IA/2 IA/3 IA-`, 'I/', 'O/'),
        strip(`${plus} ${minus} ⏚ ${'? '.repeat(7)}V O4-7 NU SHD OA/0V OA/0I OA-`, 'I/', 'O/'),
      ]
    const out = fet
      ? `V O0 V O1 24V+ O2-${big ? 11 : 5} 24V- NU`
      : big
        ? 'V O0 V O1 V O2-3 V O4-7 V O8-11'
        : `${each1} ${points === 10 ? 'NU NU NU' : 'V O4-5'}`
    return [
      strip(`${free} COM I0-3 COM ${big ? 'I4-19' : points === 10 ? 'I4-5 NU NU NU NU' : 'I4-9'}`, 'I/', 'O/'),
      strip(`${plus} ${minus} ⏚ ${out}`, 'I/', 'O/'),
    ]
  }
  if (series === '1100')
    return [
      strip(`${free} COM I0-3 COM I4-9 COM IV1(+) IV2(+)`, 'I/', 'O/'),
      strip(`${plus} ${minus} ⏚ NU ${fet ? 'V O0 V O1 NU NU 24V+ O2-5 24V-' : `${each1} V O4 V O5`} NU`, 'I/', 'O/'),
    ]
  if (series === '1200') {
    const out = fet
      ? big
        ? 'V0 O0 V1 O1 VDC2 O2-9 COM2 V3 O10-11 V4 O12-15'
        : 'V0 O0 V1 O1 VDC2 O2-6 COM2 V3 O7-9'
      : `V0 O0 V1 O1 V2 O2-3 V3 ${big ? 'O4-7 V4 O8-11 V5 O12-15' : 'O4-5 V4 O6-9'}`
    return [
      strip(`${feed ? '24COM +24V' : 'NC NC'} COM0 I0-3 COM1 I4-7 ${big ? 'COM2 I8-23' : 'I8-13'}`, 'IN', 'OUT'),
      strip(`${plus} ⏚ NEUT ${out}`, 'IN', 'OUT'),
    ]
  }
  if (series === '1400') {
    const out = fet
      ? 'V0 O0 V1 O1 VDC2 O2-7 COM2 V3 O8 V4 O9 V5 O10-11'
      : 'V0 O0 V1 O1 V2 O2 V3 O3 V4 O4-5 V5 O6-7 V6 O8-11'
    return [
      strip('COM0 I0-3 COM1 I4-7 COM2 I8-11 COM3 I12-19 ANA IV0(+) IV1(+) IV2(+) IV3(+)', 'IN', 'OUT'),
      strip(`${plus} ⏚ ${dc ? 'NEUT' : minus} ${out} ANA OV0 OV1`, 'IN', 'OUT'),
    ]
  }
  return [
    strip(`${feed ? '+24V COM' : 'NU NU'} COM0 I0-3 COM1 I4-7 COM2 I8-${fet ? 15 : 11}`, 'I/', 'O/'),
    strip(
      fet
        ? '+24V COM ⏚ V0 O0 V1 O1 VDC2 O2-7 COM2 V3 O8-9 V4 O10-11'
        : 'L1 L2 ⏚ V0 O0 V1 O1 V2 O2 V3 O3 V4 O4-7 V5 O8-11',
      'I/',
      'O/',
    ),
  ]
}

const LIGHT = '#D3D7D8'
const PALE = '#E3E6E6'
const PRINT = '#3B4348'
const FAINT = '#6C757A'

/** Terminal row under a clear cover: screws in two staggered lines, from line `first` on, and the names inside. */
function clearCover(
  x: number,
  y: number,
  w: number,
  h: number,
  names: string[],
  up: boolean,
  first: 0 | 1,
  dark = false,
) {
  const pitch = (w - 6) / names.length
  const rows = up ? [y + 2.8, y + h - 5] : [y + 5, y + h - 2.8]
  const r = Math.min(1.7, pitch * 0.42)
  return (
    box(x, y, w, h, { fill: dark ? '#23282B' : '#AEB9BF', r: 0.8, stroke: '#7F8A90', sw: 0.3 }) +
    names
      .map((t, i) => {
        const cx = x + 3 + (i + 0.5) * pitch
        const cy = rows[(i + first) % 2]!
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
      })
      .join('') +
    box(x + 0.6, y + 0.6, w - 1.2, h * 0.3, { fill: '#FFFFFF', r: 0.5, opacity: 0.16 })
  )
}

/** Finger-safe terminal band: wire openings and names on the light body. */
function slotBand(y: number, w: number, names: string[], up: boolean) {
  const pitch = (w - 12) / names.length
  const cx = (i: number) => 6 + (i + 0.5) * pitch
  return names
    .map(
      (t, i) =>
        each(2, (k) =>
          box(cx(i) - pitch * 0.3, y + (up ? 0 : 3.6) + k * 4, pitch * 0.6, 2.6, { fill: '#33393D', r: 0.5 }),
        ) +
        label(cx(i), up ? y + 10 : y + 2, t, {
          size: Math.min(1.7, pitch * 0.4),
          color: PRINT,
          anchor: 'middle',
          max: pitch * 0.94,
        }),
    )
    .join('')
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

/** Trim potentiometers of the MicroLogix 1200 and 1500. */
const trims = (x: number, y: number) =>
  each(
    2,
    (i) =>
      dial(x + i * 8, y, 2.4, i ? 50 : -30, '#C9CED1') +
      label(x + i * 8, y + 5.2, String(i), { size: 1.8, color: FAINT, anchor: 'middle' }),
  )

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

function micrologix1500(s: Scene, di: number, dq: number, upper: string[], lower: string[]) {
  const { w, h, model, lamps, param } = s
  const px = w * 0.67
  const names = param<string[]>('leds', [])
  return (
    housing(0, 0, w, h, LIGHT, 2) +
    box(1, h - 9, w - 2, 8, { fill: '#23282B', r: 1 }) +
    clearCover(10, 3, w * 0.72, 17, upper, true, 0) +
    clearCover(10, h - 31, w * 0.72, 19, lower, false, 1, true) +
    cover(3, 23, px - 6, h - 57, PALE, 1.4) +
    label(px - 7, 31, 'MicroLogix 1500', { size: 4.2, color: PRINT, anchor: 'end', weight: 600 }) +
    label(px - 7, 35.6, model.order_code ?? '', { size: 2.4, color: FAINT, anchor: 'end' }) +
    // Shown with the lower door open: mode switch, potentiometers and channel 0 of the processor.
    recess(7, 42, px - 14, h - 80, '#5B6468', 1) +
    label(11, 48, 'MODE', { size: 1.9, color: INK }) +
    modeSlide(11, 50, 13, 2.1) +
    trims(36, 53) +
    miniDin(60, 58, 5.6) +
    label(60, 70, 'CH 0', { size: 2, color: INK, anchor: 'middle' }) +
    cover(74, 46, px - 85, h - 88, '#7C868B', 0.8) +
    label(74 + (px - 85) / 2, 62, 'MEMORY', { size: 1.9, color: INK, anchor: 'middle', max: px - 88 }) +
    label(11, h - 44, 'DATA ACCESS', { size: 1.9, color: INK }) +
    box(px, 23, w - px - 4, h - 57, { fill: PALE, r: 1, stroke: '#9AA3A8', sw: 0.3 }) +
    box(px + 2, 26, w - px - 8, 3, { fill: '#5CB5C9', r: 0.4 }) +
    label(px + 4, 28.3, 'IN', { size: 2, color: '#FFFFFF', weight: 600 }) +
    each(
      di,
      (i) =>
        led(px + 7 + (i % 4) * 10, 34 + Math.floor(i / 4) * 4.4, false, 'yellow', {
          w: 2,
          h: 1.3,
          off: '#4A5257',
          io: ['in', i],
        }) + label(px + 9.2 + (i % 4) * 10, 34.8 + Math.floor(i / 4) * 4.4, String(i), { size: 1.8, color: PRINT }),
    ) +
    box(px + 2, 51, w - px - 8, 3, { fill: '#D0566A', r: 0.4 }) +
    label(px + 4, 53.3, 'OUT', { size: 2, color: '#FFFFFF', weight: 600 }) +
    each(
      dq,
      (i) =>
        led(px + 7 + (i % 4) * 10, 59 + Math.floor(i / 4) * 4.4, false, 'yellow', {
          w: 2,
          h: 1.3,
          off: '#4A5257',
          io: ['out', i],
        }) + label(px + 9.2 + (i % 4) * 10, 59.8 + Math.floor(i / 4) * 4.4, String(i), { size: 1.8, color: PRINT }),
    ) +
    lampGrid(px + 7, 78, 2, 22, 6.4, names, lamps, { size: 2.2, color: PRINT })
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
  const [upper = [], lower = []] = micrologixTerminals(series, code, points)
  if (series === '1500') return micrologix1500(s, di, dq, upper, lower)

  const leds = param<string[]>('leds', [])
  const status = (x: number, y: number, dy: number, size = 2) =>
    lampGrid(x, y, 1, 19, dy, leds, lamps, { size, color: PRINT })
  const base = railClip(w * 0.2, -1.4) + railClip(w * 0.75, -1.4) + housing(0, 0, w, h, LIGHT, 1.8)
  const port = (cx: number, cy: number, name: string, r = 5) =>
    miniDin(cx, cy, r) + label(cx, cy + r + 3.4, name, { size: 1.8, color: PRINT, anchor: 'middle' })

  if (series === '1000') {
    const end = 24 + Math.min(10, di) * 3.2 + 6
    return (
      base +
      slotBand(2.4, w, upper, true) +
      slotBand(h - 13.4, w, lower, false) +
      box(4, 15.6, w - 8, h - 31.2, { fill: PALE, r: 1.2, stroke: '#A4ACB0', sw: 0.35 }) +
      cover(5.6, 17.4, 14.6, h - 34.8, LIGHT, 0.8) +
      port(12.9, 37, 'COMM') +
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
    const cols = di > 14 ? 12 : 7
    const ix = w * 0.32
    const second = portCount(model, 'rs232') > 1
    return (
      base +
      clearCover(6, 2, cw, 16, upper, true, 1) +
      clearCover(6, h - 19, cw, 17, lower, false, 0) +
      box(3, 20, w - 6, h - 41, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
      label(5, 25.4, code, { size: 2.3, color: FAINT }) +
      label(ix - 2, 26, 'MicroLogix 1200', { size: 3.4, color: PRINT, weight: 600, max: w * 0.38 }) +
      cover(4.6, 29, second ? 29 : 16, 38, LIGHT, 0.8) +
      port(12.4, 44, 'CH 0') +
      (second ? port(26, 44, 'PROG/HMI', 4.6) : '') +
      each(2, (g) => {
        const side = g ? 'out' : 'in'
        const count = g ? dq : di
        const y = 32 + g * 17
        return (
          label(ix + (second ? 4 : 0), y + 0.4, side.toUpperCase(), { size: 1.8, color: PRINT, weight: 600 }) +
          each(count, (i) => {
            const x = ix + (second ? 6 : 2) + (i % cols) * 4
            const row = y + 3.4 + Math.floor(i / cols) * 5.6
            return (
              led(x, row, false, 'yellow', { w: 1.8, h: 1.2, off: '#4A5257', io: [side, i] }) +
              label(x, row + 2.9, String(i), { size: 1.6, color: PRINT, anchor: 'middle' })
            )
          })
        )
      }) +
      status(w * 0.72, 24, 4.6, 1.9) +
      // Door of the memory and clock module, with the two potentiometers below.
      cover(w * 0.72, 52, w * 0.28 - 6, 14, LIGHT, 0.8) +
      label(w * 0.86 - 3, 59.8, 'MEMORY / RTC', { size: 1.7, color: FAINT, anchor: 'middle', max: w * 0.28 - 8 }) +
      trims(w * 0.86 - 3, 10)
    )
  }

  // 1100 and 1400 carry a display with a pad; the states of the inputs and outputs stand on it.
  const big = series === '1400'
  const [dx, dy, dw, dh] = big ? [73, 28.6, 34, 25] : [43, 25, 34, 21]
  const face = big ? 40 : 24
  const picture = (side: 'in' | 'out', count: number, y: number) =>
    each(count, (i) =>
      led(dx + 3.4 + (i % 10) * 3, y + Math.floor(i / 10) * 2.7, false, 'yellow', {
        w: 1.8,
        h: 1.6,
        off: lamps.power ? '#2F5A2A' : '#55605C',
        io: [side, i],
      }),
    )
  const key = (x: number, y: number, name: string) => button(x, y, 8.4, 5.6, '#5E676C', name, INK)
  return (
    base +
    (big
      ? clearCover(38, 2, w - 44, 19, upper, true, 1) + clearCover(66, h - 22, w - 72, 20, lower, false, 0)
      : slotBand(2.4, w, upper, true) + slotBand(h - 13.4, w, lower, false)) +
    box(face, big ? 23 : 15.4, w - face - 4, big ? 43 : 58, { fill: PALE, r: 1, stroke: '#A4ACB0', sw: 0.35 }) +
    box(face + 1.6, big ? 25 : 18, big ? 27 : 17, big ? 38 : 32, {
      fill: '#F1F3F2',
      r: 0.8,
      stroke: '#B8BFC2',
      sw: 0.25,
    }) +
    status(face + 5, big ? 33 : 23, 4.6, big ? 2.1 : 1.8) +
    label(face + 3, big ? 57 : 44, 'MicroLogix', {
      size: big ? 3.4 : 2.6,
      color: PRINT,
      weight: 600,
      max: big ? 24 : 14,
    }) +
    label(face + (big ? 27 : 17), big ? 61 : 47.6, series, { size: 2.6, color: PRINT, anchor: 'end' }) +
    lcd(dx, dy, dw, dh, [mode(lamps), '', ''], lamps.power, { back: '#8FCB6E', ink: '#17301A' }) +
    picture('in', di, dy + dh * 0.5) +
    picture('out', dq, dy + dh * 0.77) +
    label(w - 7, big ? 63 : 70.6, code, { size: 2.2, color: FAINT, anchor: 'end' }) +
    (big
      ? recess(3, 23, 17, 34, '#AEB7BB', 0.8) +
        dsub(5.6, 25.4, 9, { male: true, vertical: true, length: 29 }) +
        label(11.5, 21.4, 'CH 2', { size: 1.9, color: PRINT, anchor: 'middle' }) +
        cover(22, 23, 16, 34, LIGHT, 0.8) +
        port(11.5, 67, 'CH 0') +
        rj45(24, 61, { link: lamps.link }) +
        label(31, 76.4, 'CH 1  ENET', { size: 1.8, color: PRINT, anchor: 'middle', max: 16 }) +
        diamondPad(122, 41, 8.6) +
        key(133, 28.6, 'ESC') +
        key(133, 47.8, 'OK')
      : port(12, 27, 'CH 0') +
        rj45(5, 55, { link: lamps.link }) +
        label(12, 52.6, 'CH 1  ENET', { size: 1.8, color: PRINT, anchor: 'middle', max: 17 }) +
        diamondPad(60, 60, 7.6) +
        key(42, 57.2, 'ESC') +
        key(69.6, 57.2, 'OK') +
        cover(86, 18, 17, 47, LIGHT, 0.8))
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

const micro800: Template = ({ w, h, model, lamps, param }) => {
  const points = param<number>('points', 24)
  const plugins = param('plugins', 0)
  const di = model.digital_inputs ?? Math.round(points * (points === 12 ? 0.667 : 0.583))
  const dq = model.digital_outputs ?? points - di
  const code = model.order_code ?? ''
  // No terminal layout was found for Micro810 and L20E: their terminals have no names.
  const known = code.includes('L20E') ? undefined : MICRO800[points === 20 && code.includes('QBB') ? 21 : points]
  const blank = (count: number) => Array(count).fill('?').join(' ')
  const [top, bottom] = known ?? (points === 20 ? [blank(16), blank(16)] : [blank(di), blank(5)])
  const [upper, lower] = [strip(top, 'I-', 'O-', 2), strip(bottom, 'I-', 'O-', 2)]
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
    })
  }
  const shell =
    railClip(w * 0.18, -1.4) + railClip(w * 0.76, -1.4) + housing(0, 0, w, h, LIGHT, 2) + vents(w - 3, 30, 1.4, 30, 9)
  const name = model.name.split(' ')[0] ?? ''

  if (param('lcd', false)) {
    // The Micro810 has a plug-in display in place of plug-in modules.
    return (
      shell +
      row(upper, 3, 'bottom', 5, w - 5) +
      row(lower, h - 11.6, 'top', 5, w - 5) +
      led(8, 19.4, lamps.power, 'green', { r: 1, name: 'PWR' }) +
      label(10.4, 20.1, 'PWR', { size: 1.7, color: PRINT }) +
      box(5, 22.6, w - 10, h - 47, { fill: PALE, r: 1.4, stroke: '#7F8A90', sw: 0.5 }) +
      box(w * 0.4, 20.8, w * 0.2, 3, { fill: LIGHT, r: 1.2, stroke: '#7F8A90', sw: 0.3 }) +
      box(8, 27.4, 41, 34, { fill: '#2C3236', r: 2 }) +
      lcd(11, 30.4, 35, 28, [name, '', mode(lamps)], lamps.power, { back: '#A9B7B4', ink: '#16232E' }) +
      button(54, 26.4, 10, 5.4, '#7D878C', 'ESC', INK) +
      cursorPad(59, 44.4, 5, '#7D878C') +
      button(54, 57, 10, 5.4, '#7D878C', 'OK', INK) +
      label(7, h - 19.4, name, { size: 2.6, color: PRINT, weight: 600 }) +
      label(w - 7, h - 19.4, code || '2080-LC10', { size: 2, color: FAINT, anchor: 'end' })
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
    // Micro820: serial port on a six-pole block, card slot and Ethernet.
    const x0 = 38
    const pw = (w - x0 - 3) / Math.max(plugins, 1)
    return (
      shell +
      row(upper, 2.6, 'bottom', 5, w - 5) +
      row(lower, h - 11.2, 'top', 5, w - 5) +
      box(3, 16.4, 15, h - 32.6, { fill: PALE, r: 0.8, stroke: '#A4ACB0', sw: 0.3 }) +
      numbers(5, 19.4, 4, 3.6, di, 'in') +
      lampGrid(5.2, 33.6, 1, 13, 4.1, leds, lamps, { size: 1.7, color: PRINT }) +
      numbers(5, 56, 4, 3.6, dq, 'out') +
      label(4.6, 70, name, { size: 2.5, color: PRINT, weight: 600, max: 13 }) +
      terminals(20, 17, 6, { pitch: 2.8, height: 6.6, type: 'plug', color: GREEN_BLOCK }) +
      label(28.4, 26.4, 'RS232/485', { size: 1.6, color: PRINT, anchor: 'middle', max: 15 }) +
      cover(20.4, 28.6, 16, 8.4, LIGHT, 0.6) +
      cardSlot(22.4, 33, { w: 12, h: 2.2 }) +
      label(28.4, 31.6, 'microSD', { size: 1.5, color: PRINT, anchor: 'middle' }) +
      (net
        ? rj45(21.4, 40, { link: lamps.link }) +
          label(28.4, 55.4, 'ENET', { size: 1.7, color: PRINT, anchor: 'middle' })
        : '') +
      (portCount(model, 'usb_c')
        ? usb(24, 59, 'c') + label(28.4, 66.4, 'USB', { size: 1.7, color: PRINT, anchor: 'middle' })
        : '') +
      each(plugins, (i) => plug(x0 + i * pw, 17, pw, h - 38, i)) +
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
    miniDin(10.4, 38.4, 5) +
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

/** Controller part of the 1769 series, the same on all sizes. */
function face1769(s: Scene, w: number, tag: string) {
  const { h, model, lamps, param } = s
  const low = h < 125
  const ledH = low ? 19 : 22
  const y1 = 12 + ledH
  const rj = h - (low ? 38 : 40)
  const nets = model.ports.filter((p) => p.kind === 'ethernet')
  return (
    box(1.6, 3, w - 3.2, h - 6, { fill: '#33373A', r: 1 }) +
    label(4, 8.2, 'CompactLogix', { size: 3, color: INK, weight: 600 }) +
    label(w - 4, 8.2, tag, { size: 2.4, color: DIM, anchor: 'end', max: w * 0.4 }) +
    recess(3.6, 10, w - 7.2, ledH, PIT) +
    lampGrid(7, 13.4, 2, (w - 8) / 2, (ledH - 6.4) / 3, param<string[]>('leds', []), lamps, { size: 2.2 }) +
    // Mode switch, card and USB lie side by side below the lamps.
    modeSlide(6, y1 + 5, 12) +
    usb(w - 18, y1 + 4.6, 'b') +
    label(w - 12, y1 + 18.6, 'USB', { size: 1.8, color: DIM, anchor: 'middle' }) +
    cover(3.6, y1 + 21, w - 7.2, 9.6, '#474C50', 0.7) +
    cardSlot(8, y1 + 25.6, { w: 26, h: 2.8 }) +
    label(8, y1 + 24.4, 'SD', { size: 1.8, color: INK }) +
    (low ? '' : vents(8, y1 + 36, w - 16, rj - y1 - 41, 5)) +
    nets
      .map((p, i) => {
        const y = rj + i * 16.6
        return (
          rj45(6, y, { link: lamps.link, w: 15.4, h: 13.4 }) +
          label(23.4, y + 2.6, p.label, { size: 2.2, color: INK, weight: 600 }) +
          (i ? '' : sticker(23.4, y + 4.4, w - 28, 9.4, model.order_code))
        )
      })
      .join('')
  )
}

/** Column of built-in terminals with its removable block. */
function ioColumn(x: number, y: number, w: number, h: number, name: string, points = 16) {
  const wide = w > 24
  const cols = wide ? 8 : 4
  const dx = (w - 6) / cols
  const dy = wide ? 6.6 : 4.5
  const window = wide ? 16 : 19.4
  const start = window + 9.2
  const count = Math.floor((h - start - 7) / 5)
  const side = name.endsWith('IN') ? 'in' : name.endsWith('OUT') ? 'out' : undefined
  return (
    cover(x, y, w, h, '#44494D', 1) +
    label(x + w / 2, y + 4.4, name, { size: 2.3, color: INK, anchor: 'middle', weight: 600, max: w - 3 }) +
    recess(x + 1.6, y + 6.4, w - 3.2, window, PIT) +
    each(Math.ceil(points / cols), (r) =>
      pointLamps(x + 3 + dx / 2, y + (wide ? 10 : 8.8) + r * dy, dx, Math.min(cols, points - r * cols), side, r * cols),
    ) +
    group(
      x + w / 2 + 8,
      y + start,
      terminals(0, 0, count, { pitch: 5, height: 16, color: '#1D2022', type: 'push' }),
      90,
    ) +
    screw(x + w / 2, y + h - 3.6, 1.6)
  )
}

const compactLogix5370: Template = (s) => {
  const { w, h, model, param } = s
  const layout = param<string>('layout', 'l3')
  const tag = (model.order_code ?? '').split('-')[1] ?? ''
  const cpu = layout === 'l3' ? w : 50
  const columns =
    layout === 'l3'
      ? []
      : layout === 'l1'
        ? ['IN', 'OUT']
        : ['DC IN', 'DC OUT', ...(layout === 'l2-analog' ? ['AI / AO / HSC'] : [])]
  // The L1 ends in a dark cap where POINT I/O modules are added.
  const cap = layout === 'l1' ? 7 : 0
  const cw = (w - cpu - cap - 1) / Math.max(columns.length, 1)
  return (
    grip(w * 0.5 - 6, -1.8, 12, 4, '#74797D') +
    grip(w * 0.5 - 6, h - 2.2, 12, 4, '#74797D') +
    housing(0, 0, w, h, LOGIX_1769, 1.4) +
    face1769(s, cpu, tag) +
    columns
      .map((name, i) => ioColumn(cpu + i * cw, 3, cw - 1.2, h - 6, name, name.startsWith('AI') ? 4 : 16))
      .join('') +
    (cap
      ? box(w - cap, 3, cap - 1.8, h - 6, { fill: '#24282B', r: 0.6 }) +
        vents(w - cap + 1.2, 12, cap - 4.2, h - 24, 14, { color: '#8D959A' })
      : '')
  )
}

/* ------------------------------------------- CompactLogix 5380 and 5480 */

const LOGIX_5069 = '#2C2F32'

/** Controller part of the 5069 series: display, lamps, door and two ports. */
function face5069(s: Scene, w: number, title: string, red: boolean) {
  const { h, model, lamps, param } = s
  const leds = param<string[]>('leds', [])
  const nets = model.ports.filter((p) => p.kind === 'ethernet' && p.label.startsWith('A'))
  const door = 24 + 9 + Math.ceil(leds.length / 2) * 4.4
  const rj = h - 9 - nets.length * 16.4
  const doorH = Math.min(rj - door - 6, 50)
  return (
    vents(5, 2.4, w - 10, 3.6, 16, { vertical: true }) +
    box(2, 7.4, w - 4, 8.6, { fill: red ? RED : '#4B5156', r: 0.6 }) +
    label(5, 13.2, title, { size: 3, color: '#FFFFFF', weight: 600, max: w * 0.52 }) +
    label(w - 5, 13.2, param('text', ''), { size: 3, color: '#FFFFFF', anchor: 'end', max: w * 0.36 }) +
    recess(4, 18, w - 26, door - 20, '#0D0F10', 0.8) +
    charDisplay(7, 20.8, w - 32, 7.6, lamps) +
    lampGrid(8, 33, 2, (w - 28) / 2, 4.4, leds, lamps, { size: 2 }) +
    modeSlide(w - 18, 20.6, 13, 2) +
    cover(4, door, w - 8, doorH, '#3C4145', 1) +
    box(w - 6.2, door + doorH / 2 - 4, 2.2, 8, { fill: '#17191B', r: 0.6 }) +
    (rj - door - doorH > 16 ? vents(8, door + doorH + 6, w - 16, rj - door - doorH - 11, 5) : '') +
    cardSlot(9, door + 8, { w: 26, h: 3, name: 'SD' }) +
    (portCount(model, 'usb_b')
      ? usb(w - 22, door + 5, 'b') + label(w - 24, door + 11.6, 'USB', { size: 2, color: INK, anchor: 'end' })
      : '') +
    disc(10.4, door + 17.4, 1.2, { fill: '#0B0D0E', stroke: '#8D959A', sw: 0.3 }) +
    label(13, door + 18.2, 'RESET', { size: 1.9, color: DIM }) +
    nets
      .map((p, i) => {
        const y = rj + i * 16.4
        return (
          label(8.4, y + 8, p.label, { size: 2.8, color: INK, anchor: 'middle', weight: 600 }) +
          rj45(12.6, y, { link: lamps.link, w: 16, h: 14 }) +
          (i ? '' : sticker(32, y + 1, w - 38, 14, model.order_code))
        )
      })
      .join('') +
    vents(5, h - 5.6, w - 10, 3.6, 16, { vertical: true })
  )
}

/** Plug of the module power (MP) and of the sensor and actuator power (SA). */
const powerPlug = (x: number, y: number, w: number, names: string[], title: string) =>
  label(x + w / 2, y - 2, title, { size: 2, color: INK, anchor: 'middle', max: w }) +
  box(x, y, w, names.length * 6.6 + 3, { fill: '#15181A', r: 0.8, stroke: '#5E666B', sw: 0.3 }) +
  names
    .map((n, i) => {
      const cy = y + 4.8 + i * 6.6
      return (
        label(x + 1.6, cy + 0.8, n, { size: 2, color: INK }) +
        disc(x + w - 11, cy, 1.9, { fill: '#050607', stroke: '#6F777C', sw: 0.3 }) +
        box(x + w - 7, cy - 1.6, 4, 3.2, { fill: '#D98A2B', r: 0.3, stroke: '#000000', sw: 0.15 })
      )
    })
    .join('')

function compactLogix5380(s: Scene, red = false) {
  const { w, h } = s
  const cpu = w * 0.655
  return (
    housing(0, 0, w, h, LOGIX_5069, 1.4) +
    face5069(s, cpu, red ? 'Compact GuardLogix' : 'CompactLogix 5380', red) +
    seam(cpu, 1, cpu, h - 1) +
    vents(cpu + 5, 2.4, w - cpu - 10, 3.6, 9, { vertical: true }) +
    box(cpu + 1.6, 7.4, w - cpu - 3.6, 8.6, { fill: red ? RED : '#4B5156', r: 0.6 }) +
    box(cpu + 1.6, 18, w - cpu - 3.6, h - 26, { fill: '#373B3F', r: 0.8 }) +
    powerPlug(cpu + 4.4, 25, w - cpu - 9.4, ['V+', 'V+', 'V-', 'V-'], 'MOD POWER') +
    powerPlug(cpu + 4.4, 78, w - cpu - 9.4, ['V+', 'V+', 'V-', 'V-', 'NC', 'NC'], 'SA POWER') +
    vents(cpu + 5, h - 5.6, w - cpu - 10, 3.6, 9, { vertical: true })
  )
}

const compactLogix5480: Template = (s) => {
  const { w, h, model, lamps } = s
  const cpu = w * 0.5
  const fins = w * 0.27
  const px = cpu + fins
  const usbs = portCount(model, 'usb_a')
  const windows = model.ports.filter((p) => p.kind === 'ethernet' && !p.label.startsWith('A'))
  return (
    housing(0, 0, w, h, LOGIX_5069, 1.4) +
    face5069(s, cpu, 'CompactLogix 5480', false) +
    seam(cpu, 1, cpu, h - 1) +
    // Heat sink of the Windows side.
    box(cpu + 2, 4, fins - 3, h - 8, { fill: '#1B1D1F', r: 0.8 }) +
    each(8, (i) => {
      const fw = (fins - 5) / 8
      return (
        box(cpu + 3 + i * fw, 5, fw * 0.58, h - 10, { fill: '#5B6166', r: 0.4 }) +
        box(cpu + 3 + i * fw, 5, fw * 0.18, h - 10, { fill: '#9AA2A7', opacity: 0.55 })
      )
    }) +
    box(px + 1, 4, w - px - 3, h - 8, { fill: '#373B3F', r: 0.8 }) +
    label(px + (w - px) / 2 - 0.6, 11, 'WINDOWS', {
      size: 2.4,
      color: INK,
      anchor: 'middle',
      weight: 600,
      max: w - px - 6,
    }) +
    windows
      .map(
        (p, i) =>
          label(px + 5, 27 + i * 18, p.label, { size: 2.6, color: INK, anchor: 'middle', weight: 600 }) +
          rj45(px + 9, 19 + i * 18, { link: lamps.link, w: 15, h: 13.4 }),
      )
      .join('') +
    each(usbs, (i) => usb(px + 9, 44 + i * 9.6, 'a')) +
    label(px + 15.4, 42, 'USB', { size: 2, color: INK, anchor: 'middle' }) +
    label(px + 15.4, 71, 'DP', { size: 2, color: INK, anchor: 'middle' }) +
    path(`M${px + 8} 73h15v3.6l-2 2.4h-13z`, { fill: '#0B0D0E', stroke: '#AEB6BB', sw: 0.6 }) +
    powerPlug(px + 4, 92, w - px - 9, ['V+', 'V+', 'V-', 'V-'], 'MOD POWER') +
    vents(px + 6, h - 30, w - px - 13, 18, 6)
  )
}

/* ------------------------------------------ ControlLogix and GuardLogix */

/** A module of the 1756 chassis. GuardLogix adds red to the same body. */
function module1756(s: Scene, red = false) {
  const { w, h, model, lamps, param } = s
  const pairs = param<string[][]>('net_leds', [])
  const leds = [
    ...pairs.flatMap((pair, i) => pair.map((n) => (pairs.length > 1 ? `${n} ${i + 1}` : n))),
    ...param<string[]>('leds', []),
  ]
  const display = param('display', true)
  const eth = portCount(model, 'ethernet')
  const usbKind = portCount(model, 'usb_c') ? 'c' : 'b'
  const top = 11
  const ledTop = top + (display ? 13 : 3.6)
  const pitch = leds.length > 6 ? 3.8 : 4.4
  const panelH = ledTop - top + (Math.ceil(leds.length / 2) - 1) * pitch + 2.8
  const keyY = top + panelH + 9.6
  const partner = !model.ports.length
  const doorTop = partner ? top + panelH + 3 : keyY + 7
  const serial = portCount(model, 'rs232') > 0
  const doorEnd = serial ? doorTop + 51 : h - 6 - eth * 15.6
  const doorH = doorEnd - doorTop
  const inner = doorTop + 2.2

  const door =
    cover(2, doorTop, w - 4, doorH, '#4A4F54', 0.8) +
    (red ? box(2, doorTop, 1.7, doorH, { fill: RED, r: 0.4 }) : '') +
    box(w - 3.9, doorTop + doorH / 2 - 5, 1.9, 10, { fill: '#1B1E20', r: 0.6 })

  const bay =
    recess(4.6, inner, w - 9.8, doorH - 4.4, '#1B1E20', 0.6) +
    (portCount(model, 'cf')
      ? // Older type: CompactFlash card and battery behind the door, RS-232 below it.
        cardSlot(7, inner + 3, { w: 40, h: 3.4, vertical: true }) +
        cover(14, inner + 3, 12.6, 40, '#373B3F', 0.6) +
        label(20.3, inner + 24, 'BATTERY', { size: 2, color: DIM, anchor: 'middle', max: 11 })
      : cardSlot(7, inner + 5.4, { w: 26, h: 3.2, vertical: true }) +
        label(8.6, inner + 4, 'SD', { size: 1.9, color: INK, anchor: 'middle' }) +
        usb(usbKind === 'c' ? w - 16.4 : w - 18.4, inner + (usbKind === 'c' ? 9 : 5.6), usbKind) +
        label(w - 12, inner + 19.6, 'USB', { size: 1.9, color: INK, anchor: 'middle' }) +
        // Only the types with their own Ethernet port have a reset button; the older ones have an energy module.
        (eth
          ? disc(w - 12, inner + 25, 1.1, { fill: '#050607', stroke: '#8D959A', sw: 0.3 }) +
            label(w - 12, inner + 29, 'RESET', { size: 1.7, color: DIM, anchor: 'middle' })
          : '') +
        (eth
          ? doorH > 58
            ? sticker(7, inner + 36, w - 14.6, 14, model.order_code ?? model.name)
            : ''
          : cover(7, inner + 37, w - 14.6, doorH - 46, '#3A3F43', 0.8) +
            label(w / 2 - 0.4, inner + 46, 'ESM', { size: 3, color: INK, anchor: 'middle', weight: 600 }) +
            each(4, (i) => line(10, doorEnd - 14 + i * 1.8, w - 10.8, doorEnd - 14 + i * 1.8, '#FFFFFF', 0.3, 0.3))))

  return (
    grip(w / 2 - 6, -1.6, 12, 4, '#54595D') +
    grip(w / 2 - 6, h - 2.4, 12, 4, '#54595D') +
    housing(0, 0, w, h, '#3B3E42', 1) +
    box(1.2, 3, w - 2.4, 6.6, { fill: red ? RED : '#24272A', r: 0.6 }) +
    label(w / 2, 7.4, param('text', ''), { size: 3, color: '#FFFFFF', anchor: 'middle', weight: 600, max: w - 7 }) +
    recess(2, top, w - 4, panelH, '#101213', 0.7) +
    (display ? charDisplay(4.6, top + 2.2, w - 9.2, 7.6, lamps) : '') +
    lampGrid(5.2, ledTop, 2, (w - 6) / 2, pitch, leds, lamps, { size: 2.1 }) +
    door +
    (partner ? '' : keySwitch(w / 2, keyY, 4.2, 2) + bay) +
    (serial
      ? label(w / 2, doorEnd + 5, 'RS-232', { size: 2, color: INK, anchor: 'middle' }) +
        dsub((w - 12.5) / 2, doorEnd + 7, 9, { vertical: true, male: true, length: 31 })
      : '') +
    (partner
      ? box(7, doorTop + 8, w - 14, 9, { fill: STICKER, r: 0.4 }) +
        label(w / 2, doorTop + 13.4, 'SIL 3', { size: 2.8, color: RED, anchor: 'middle', weight: 700 }) +
        vents(8, doorEnd - 46, w - 16, 36, 9)
      : '') +
    each(eth, (i) => {
      const y = doorEnd + 1.8 + i * 15.6
      return (
        rj45((w - 16) / 2, y, { link: lamps.link, w: 16, h: 13.4 }) +
        (eth > 1
          ? label((w - 16) / 2 - 2.6, y + 7.6, String(i + 1), { size: 2.6, color: INK, anchor: 'middle', weight: 600 })
          : '')
      )
    })
  )
}

const compactGuardLogix: Template = (s) => {
  if (s.param('layout', '5069') === '5069') return compactLogix5380(s, true)
  const { w, h, model } = s
  const cpu = Math.min(55, w)
  const mid = (cpu + w) / 2 - 0.6
  return (
    grip(cpu * 0.5 - 6, -1.8, 12, 4, '#74797D') +
    grip(cpu * 0.5 - 6, h - 2.2, 12, 4, '#74797D') +
    housing(0, 0, w, h, LOGIX_1769, 1.4) +
    face1769(s, cpu, (model.order_code ?? '').split('-')[1] ?? '') +
    // The safety part takes the extra width of this controller.
    cover(cpu, 3, w - cpu - 2.4, h - 6, RED, 1) +
    label(mid, 12, 'Compact', { size: 3.4, color: '#FFFFFF', anchor: 'middle', weight: 600 }) +
    label(mid, 16.6, 'GuardLogix', { size: 3.4, color: '#FFFFFF', anchor: 'middle', weight: 600, max: w - cpu - 6 }) +
    box(cpu + 4, 22, w - cpu - 10.4, h - 60, { fill: '#33373A', r: 0.8 }) +
    label(mid, h / 2 - 6, 'SAFETY', { size: 3.2, color: INK, anchor: 'middle', weight: 600, spacing: 0.3 }) +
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

/** Number keys with ESC, ENTER and the arrows below; returns the height as well. */
function keypad(x: number, y: number, w: number, maxH: number, o: { fill: string; low: string; ink: string }) {
  const rows = [
    ['7', '8', '9'],
    ['4', '5', '6'],
    ['1', '2', '3'],
    ['−', '0', '.'],
    ['ESC', '▴', 'ENTER'],
    ['◂', '▾', '▸'],
  ]
  const dx = w / 3
  const dy = Math.min(maxH / 6.3, dx * 0.92)
  const kw = dx * 0.8
  const kh = dy * 0.74
  const art = rows
    .map((row, r) =>
      row
        .map((t, i) =>
          panelKey(
            x + i * dx + (dx - kw) / 2,
            y + r * dy + (r > 3 ? dy * 0.3 : 0),
            kw,
            kh,
            r > 3 ? o.low : o.fill,
            t,
            o.ink,
          ),
        )
        .join(''),
    )
    .join('')
  return { art, height: dy * 6.3 - (dy - kh) }
}

/** Function keys F1 and up, spread over the width of the picture. */
const functionKeys = (
  x: number,
  y: number,
  w: number,
  count: number,
  cols: number,
  o: { k: number; dy: number; fill: string; ink: string },
) =>
  each(count, (i) => {
    const step = w / cols
    const kw = Math.min(o.k * 1.35, step * 0.86)
    return panelKey(
      x + (i % cols) * step + (step - kw) / 2,
      y + Math.floor(i / cols) * o.dy,
      kw,
      o.k,
      o.fill,
      `F${i + 1}`,
      o.ink,
    )
  })

const panelViewStandard: Template = ({ w, h, model, lamps, param }) => {
  const keys = param<string>('keys', 'none')
  const count = param('function_keys', 0)
  const mono = (model.screen?.inches ?? 6) < 8
  const small = keys === 'function-row'
  const frame = '#4A4D50'
  const pad = Math.min(w, h) * 0.055
  const title = model.name.replace(/ (Keypad|Touch)$/, '')
  const size = Math.min(7, Math.max(small ? 3.4 : 4.2, w * 0.018))
  const shell =
    housing(0, 0, w, h, frame, 4) +
    box(pad * 0.55, pad * 0.55, w - pad * 1.1, h - pad * 1.1, { stroke: '#A9AFB3', sw: 0.45, r: 3, opacity: 0.8 })
  const picture = (x: number, y: number, sw: number, sh: number, rim: number) =>
    recess(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, '#101315', 1.4) + screen(x, y, sw, sh, lamps.power, { mono })

  if (small) {
    const [sw, sh] = pictureSize(model, w * 0.62, h * 0.36, 2)
    const x = (w - sw) / 2
    return (
      shell +
      label(w / 2, 11, title, { size, color: INK, anchor: 'middle', weight: 600 }) +
      picture(x, 17, sw, sh, 3) +
      functionKeys(10, 57.4, w - 20, count, count || 1, { k: 8.6, dy: 10, fill: '#DDE0E1', ink: KEY_INK }) +
      each(10, (i) =>
        panelKey(11 + (i % 5) * 14, 73 + Math.floor(i / 5) * 12, 11, 8.6, KEY, String((i + 1) % 10), KEY_INK),
      ) +
      cursorPad(95.4, 83, 8.4, '#AEB5BA', KEY_INK) +
      panelKey(110.6, 85, 12, 8.6, '#AEB5BA', '↵', KEY_INK)
    )
  }

  if (keys !== 'full') {
    const [sw, sh] = pictureSize(model, w * 0.84, h * 0.72)
    const y = (h - sh) / 2 + pad * 0.3
    const x = (w - sw) / 2
    return (
      shell +
      label(x - pad * 0.45, y - pad * 0.45 - size, title, { size, color: INK, weight: 600, max: w * 0.6 }) +
      picture(x, y, sw, sh, pad * 0.45)
    )
  }

  const [sw, sh] = pictureSize(model, w * 0.57, h * 0.56)
  const x = pad * 2.1
  const y = pad * 2.6
  const cols = Math.ceil(count / (count > 16 ? 3 : 2)) || 1
  const rows = Math.ceil(count / cols)
  const under = y + sh + pad * 1.2
  const dy = Math.min((h - under - pad) / rows, sw / cols)
  const k = Math.min(dy * 0.72, (sw / cols) * 0.6)
  const kx = x + sw + pad * 1.6
  const pads = keypad(kx + pad * 0.3, y + pad * 0.15, w - pad * 1.9 - kx, h - y - pad * 1.9, {
    fill: KEY,
    low: '#AEB5BA',
    ink: KEY_INK,
  })
  return (
    shell +
    label(x - pad * 0.45, y - pad * 1.05, title, { size, color: INK, weight: 600 }) +
    picture(x, y, sw, sh, pad * 0.45) +
    functionKeys(x, under, sw, count, cols, { k, dy, fill: '#DDE0E1', ink: KEY_INK }) +
    box(kx, y - pad * 0.45, w - pad * 1.3 - kx, pads.height + pad * 1.2, { fill: '#36393C', r: 2 }) +
    pads.art
  )
}

const panelView800: Template = ({ w, h, model, lamps }) => {
  const [sw, sh] = pictureSize(model, w * 0.84, h * 0.76)
  const x = (w - sw) / 2
  const y = (h - sh) / 2
  const rim = Math.min(4, x * 0.3)
  return (
    housing(0, 0, w, h, '#33373B', 5) +
    box(2.6, 2.6, w - 5.2, h - 5.2, { fill: '#3D4246', r: 3.6 }) +
    box(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, { fill: '#121517', r: 1.6, stroke: '#0B0D0E', sw: 0.4 }) +
    screen(x, y, sw, sh, lamps.power) +
    label(x - rim, (y - rim) * 0.72, 'PanelView 800', { size: Math.min(4.6, y * 0.2), color: INK, weight: 600 }) +
    led(x + sw + rim - 1.6, h - (y - rim) * 0.42, lamps.power, 'green', { r: 1.1 })
  )
}

const panelViewPlus6: Template = ({ w, h, model, lamps, param }) => {
  const full = param<string>('keys', 'none') === 'full'
  const count = param('function_keys', 0)
  const [sw, sh] = pictureSize(model, w * (full ? 0.56 : 0.84), h * 0.7)
  const x = full ? w * 0.085 : (w - sw) / 2
  const y = (h - sh) * (full ? 0.36 : 0.42)
  const rim = 4
  const base = h - (h - y - sh - rim) * 0.42
  const tag = model.name.replace('PanelView Plus 6', '').replace('Keypad', '').trim()
  const kx = x + sw + rim + 9
  const kw = w - 13 - kx
  const keys = { fill: '#8A9298', low: '#6F777D', ink: '#0F1214' }
  return (
    housing(0, 0, w, h, '#3F4448', 6) +
    // Raised ridge along the edge.
    box(3.4, 3.4, w - 6.8, h - 6.8, { stroke: '#1C1F21', sw: 0.9, r: 4.6, opacity: 0.75 }) +
    box(4.3, 4.3, w - 8.6, h - 8.6, { fill: '#33373B', r: 4 }) +
    box(4.3, 4.3, w - 8.6, h - 8.6, { stroke: '#FFFFFF', sw: 0.35, r: 4, opacity: 0.2 }) +
    label(x - rim, (y - rim) * 0.76, 'PanelView Plus', { size: Math.min(5, y * 0.2), color: INK, weight: 600 }) +
    label(x + sw + rim, (y - rim) * 0.76, tag, { size: Math.min(5, y * 0.2), color: INK, anchor: 'end' }) +
    recess(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, '#101315', 1.4) +
    screen(x, y, sw, sh, lamps.power) +
    (full
      ? functionKeys(x - rim, y + sh + rim + 6, sw + 2 * rim, count, Math.ceil(count / 2) || 1, {
          ...keys,
          k: 9.6,
          dy: 14,
        }) + keypad(kx, y - rim, kw, h - y - 24, keys).art
      : '') +
    (full
      ? led(kx + 4, h - 13, lamps.link, 'green', { r: 1.3 }) +
        label(kx + 7, h - 12, 'COMM', { size: 2.8, color: INK }) +
        led(kx + kw * 0.6, h - 13, lamps.error, 'red', { r: 1.3 }) +
        label(kx + kw * 0.6 + 3, h - 12, 'FAULT', { size: 2.8, color: INK })
      : led(x - rim + 1.4, base, lamps.link, 'green', { r: 1.3 }) +
        label(x - rim + 4.4, base + 1.1, 'COMM', { size: 3, color: INK }) +
        led(x + sw + rim - 1.4, base, lamps.error, 'red', { r: 1.3 }) +
        label(x + sw + rim - 4.4, base + 1.1, 'FAULT', { size: 3, color: INK, anchor: 'end' }))
  )
}

/** Black front with a thin silver edge, shared by the Plus 7 and the 5000. */
function darkPanel(
  { w, h, model, lamps }: Scene,
  o: { name: string; home?: boolean; slim?: boolean; status?: boolean },
) {
  const [sw, sh] = pictureSize(model, w * 0.84, h * 0.74)
  const x = (w - sw) / 2
  const y = (h - sh) * 0.44
  const foot = y + sh + (h - y - sh) * 0.5
  const k = Math.min(Math.max(9, w * 0.027), (h - y - sh) * 0.42)
  const tone = lamps.error ? 'red' : lamps.stop || lamps.warning ? 'yellow' : 'green'
  const edge = o.slim ? 0.9 : 1.8
  return (
    housing(0, 0, w, h, '#9EA3A6', 6) +
    box(edge, edge, w - 2 * edge, h - 2 * edge, { fill: '#1F2225', r: 5 }) +
    path(`M${w * 0.6} ${edge}H${w - edge - 5}L${w * 0.36} ${h - edge}H${w * 0.14}Z`, {
      fill: '#FFFFFF',
      opacity: 0.025,
    }) +
    box(x - 1.4, y - 1.4, sw + 2.8, sh + 2.8, { fill: '#0C0E10', r: 0.8 }) +
    screen(x, y, sw, sh, lamps.power) +
    label(x, y * 0.62, o.name, {
      size: Math.min(Math.max(4.8, w * 0.014), y * 0.24),
      color: '#C9CED1',
      weight: 600,
      max: sw * 0.7,
    }) +
    (o.home
      ? box(w / 2 - k * 0.85, foot - k / 2, k * 1.7, k, { fill: '#2C3034', stroke: '#8D959A', sw: 0.35, r: k * 0.24 }) +
        path(
          `M${w / 2 - k * 0.3} ${foot + k * 0.02}L${w / 2} ${foot - k * 0.28}L${w / 2 + k * 0.3} ${foot + k * 0.02}M${w / 2 - k * 0.2} ${foot - k * 0.04}V${foot + k * 0.27}H${w / 2 + k * 0.2}V${foot - k * 0.04}`,
          { stroke: '#E9ECEE', sw: k * 0.08 },
        )
      : '') +
    (o.status ? led(o.home ? x + sw - 2 : w / 2, foot, lamps.power, tone, { w: 5, h: 1.6, off: '#3B4145' }) : '')
  )
}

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
  'rockwell-panelview-plus-7': (s) =>
    darkPanel(s, { name: 'PanelView Plus 7', slim: s.param<string>('edition', '') === 'standard', status: true }),
  'rockwell-panelview-5000': (s) =>
    darkPanel(s, {
      name: `PanelView ${s.param('series', '5000')}`,
      home: true,
      status: s.param<string>('series', '') === '5510',
    }),
}
