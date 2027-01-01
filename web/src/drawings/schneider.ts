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
  knob,
  type Lamps,
  LED,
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
  slide,
  slider,
  statusLed,
  type Template,
  type Terminal,
  type TextStyle,
  terminalLamp,
  terminalLit,
  terminals,
  usb,
  vents,
} from './kit.ts'

const MODICON = '#3C3F42'
const BLOCK = '#26292B'
const PIT = '#1F2224'
const INK = '#E6E8E9'
const DIM = '#A9AEB1'
const DARK_INK = '#2B2D2F'
/** Fields that mark the Ethernet sockets, and the clips for the rail. */
const NET_FIELD = '#1F9A43'
const SAFETY = '#C2202B'
const LENS = '#6B7074'
/** Shell of a socket for a serial line; it has no link lamps. */
const SERIAL = '#4C5155'
/** These controllers flash RUN in stop; a half-lit lens stands for that. */
const FLASHING = '#2F9A58'

const lamp = (name: string, on: Lamps): ReturnType<typeof statusLed> => {
  // Shows the network speed, which is not read.
  if (name === 'ETH 100') return [name, false, 'red']
  if (name === 'Ready') return [name, on.power && !on.error, 'green']
  // The Quantum lamps for the network are yellow.
  if (name === 'COM') return [name, on.link, 'yellow']
  return statusLed(name, on)
}

/** One square status lamp without its print; the name is that on the device. */
function mark(x: number, y: number, name: string, on: Lamps, w = 1.7, h = 1.7) {
  const [text, lit, tint] = lamp(name, on)
  return led(x, y, lit, tint, { w, h, name: text, off: name === 'RUN' && on.stop ? FLASHING : LENS })
}

interface GridStyle {
  cols: number
  dx: number
  dy: number
  size?: number
  color?: string
}

/** Square status lamps with their names, row by row. */
const lampGrid = (x: number, y: number, names: string[], on: Lamps, o: GridStyle) =>
  names
    .map((name, i) => {
      const { size = 1.9, color = INK } = o
      const cx = x + (i % o.cols) * o.dx
      const cy = y + Math.floor(i / o.cols) * o.dy
      return mark(cx, cy, name, on) + label(cx + 1.7, cy + size * 0.35, name, { size, color, max: o.dx - 3.6 })
    })
    .join('')

/** Status lamps of a Modicon controller: one column of small bars with the names on the right. */
const lampColumn = (x: number, y: number, names: string[], on: Lamps, pitch = 3.2) =>
  names
    .map(
      (name, i) =>
        mark(x, y + i * pitch, name, on, 2, 1) +
        label(x + 1.8, y + i * pitch + 0.7, name, { size: 1.7, color: INK, max: 7.6 }),
    )
    .join('')

/** Real split of the Modicon and Twido types when the library does not give it. */
const inputsOf = (m: Model, io: number) =>
  m.digital_inputs ??
  new Map([
    [10, 6],
    [16, 9],
    [20, 12],
    [24, 14],
    [32, 20],
    [40, 24],
  ]).get(io) ??
  Math.ceil(io * 0.6)

/** Contacts on one plug: left edge, width, number, and the screws behind them that carry nothing. */
type Run = [x: number, w: number, count: number, blind?: number]

/** `run('I', 0, 2)` is "I0 I1 I2". */
const run = (name: string, from: number, to: number) =>
  Array.from({ length: to - from + 1 }, (_, i) => `${name}${from + i}`).join(' ')

/**
 * Screw terminals of one connection, on one plug or on several side by side. The contacts are
 * counted through all of them; `down` has the wires at the lower edge, `bare` shows the screws
 * only, as they lie in the housing itself.
 */
function strip(y: number, h: number, runs: Run[], o: { down?: boolean; color?: string; bare?: boolean } = {}) {
  const { down = false, color = BLOCK, bare = false } = o
  const wire = down ? y + h * 0.82 : y + h * 0.18
  const head = bare ? y + h / 2 : down ? y + h * 0.38 : y + h * 0.62
  let first = 0
  return part(
    'terminals',
    runs
      .map(([x, w, count, blind = 0]) => {
        const from = first
        first += count
        const pitch = w / (count + blind)
        const r = bare ? h / 2 : Math.min(pitch * 0.36, h * 0.2)
        const one = (i: number, dark: boolean) => {
          const cx = x + (i + 0.5) * pitch
          return (
            (bare ? '' : box(cx - pitch * 0.3, wire - h * 0.09, pitch * 0.6, h * 0.18, { fill: '#0A0D0E', r: 0.3 })) +
            disc(cx, head, r, { fill: dark ? '#4A5054' : '#AEB6BB', stroke: '#000000', sw: 0.2 }) +
            line(cx - r * 0.62, head + r * 0.4, cx + r * 0.62, head - r * 0.4, dark ? '#1A1D1F' : '#3C454B', 0.45)
          )
        }
        return (
          (bare ? '' : box(x, y, w, h, { fill: color, r: 0.5, stroke: '#000000', sw: 0.25 })) +
          each(count, (i) => contact(from + i, one(i, false))) +
          each(blind, (i) => one(count + i, true))
        )
      })
      .join(''),
  )
}

/** Names at the contacts of a strip, in the order of the contacts. */
function names(y: number, runs: Run[], text: string, o: TextStyle = {}) {
  const list = text.split(' ')
  let first = 0
  return runs
    .map(([x, w, count, blind = 0]) => {
      const from = first
      first += count
      const pitch = w / (count + blind)
      return each(count, (i) =>
        label(x + (i + 0.5) * pitch, y, list[from + i] ?? '', {
          size: 1.7,
          color: INK,
          anchor: 'middle',
          max: pitch - 0.5,
          ...o,
        }),
      )
    })
    .join('')
}

/** Socket that lies on its side: `w` by `h` mm on the front, the latch on the left or right. */
const sideways = (
  x: number,
  y: number,
  w: number,
  h: number,
  latch: 'left' | 'right',
  s: { link?: boolean; shell?: string } = {},
) =>
  latch === 'left'
    ? group(x + w, y, rj45(0, 0, { ...s, w: h, h: w }), 90)
    : group(x, y + h, rj45(0, 0, { ...s, w: h, h: w }), -90)

/** Text that is read from the bottom to the top; `y` is its middle. */
const upright = (x: number, y: number, text: string, o: TextStyle = {}) =>
  label(x, y, text, { size: 1.9, color: INK, anchor: 'middle', rotate: -90, ...o })

/** Green spring clips at the lower edge, where they hold the rail; the notch takes a screwdriver. */
const clips = (y: number, w: number, ...xs: number[]) => {
  const side = (w / 2 - 3.4).toFixed(2)
  return xs
    .map((x) =>
      path(`M${x} ${y}h${w}v2.4l-1.6 1.6h-${side}a1.8 1.8 0 0 0 -3.6 0h-${side}l-1.6 -1.6Z`, {
        fill: NET_FIELD,
        stroke: '#000000',
        sw: 0.25,
      }),
    )
    .join('')
}

/** Small white field with a square code. */
const codeLabel = (x: number, y: number, size: number) => {
  const cell = size / 9
  return (
    box(x, y, size, size, { fill: '#EDEFF0', r: 0.5 }) +
    each(49, (i) => {
      const c = i % 7
      const r = Math.floor(i / 7)
      const corner = (c < 2 && r < 2) || (c > 4 && r < 2) || (c < 2 && r > 4)
      return corner || (i * 11 + r * 5) % 7 < 3
        ? box(x + (c + 1) * cell, y + (r + 1) * cell, cell, cell, { fill: '#1A1D1F' })
        : ''
    })
  )
}

/** Panel whose corners are round on the right (or on both sides) only. */
const roundRight = (x: number, y: number, w: number, h: number, r: number, fill = PIT) =>
  path(`M${x} ${y}h${w - r}q${r} 0 ${r} ${r}v${h - 2 * r}q0 ${r} ${-r} ${r}h${r - w}Z`, {
    fill,
    stroke: '#0B0F12',
    sw: 0.3,
  })

/** Arrow of a key; `turn` is in degrees from pointing up. */
const arrow = (cx: number, cy: number, r: number, turn: number, fill = '#15181A') =>
  group(cx, cy, path(`M0 ${-r}L${r} ${r * 0.7}H${-r}Z`, { fill }), turn)

/** Round 8-pin socket of the Telemecanique terminal port. */
const miniDin = (cx: number, cy: number, r = 5) =>
  disc(cx, cy, r, { fill: '#8D9498', stroke: '#000000', sw: 0.25 }) +
  disc(cx, cy, r * 0.8, { fill: '#101315' }) +
  each(3, (i) => disc(cx + (i - 1) * r * 0.42, cy - r * 0.38, r * 0.1, { fill: '#C9A24A' })) +
  each(3, (i) => disc(cx + (i - 1) * r * 0.46, cy + r * 0.04, r * 0.1, { fill: '#C9A24A' })) +
  each(2, (i) => disc(cx + (i - 0.5) * r * 0.46, cy + r * 0.42, r * 0.1, { fill: '#C9A24A' })) +
  box(cx - r * 0.16, cy + r * 0.58, r * 0.32, r * 0.26, { fill: '#8D9498' })

/** Slot of a PCMCIA card, standing upright. */
const pcmcia = (x: number, y: number, w: number, h: number) =>
  box(x, y, w, h, { fill: '#0C0F11', r: 0.6, stroke: '#7E858A', sw: 0.4 }) +
  box(x + w * 0.24, y + 2, w * 0.52, h - 4, { fill: '#4C5155', r: 0.4 }) +
  box(x + w * 0.24, y + h * 0.42, w * 0.52, h * 0.16, { fill: '#6D7378' })

/** Optical socket with two fibres. */
const fiber = (x: number, y: number, w = 14, h = 12) =>
  box(x, y, w, h, { fill: '#8D9498', r: 0.6, stroke: '#000000', sw: 0.25 }) +
  box(x + 1.2, y + 1.6, w - 2.4, h - 3.2, { fill: '#15181A', r: 0.4 }) +
  each(2, (i) => disc(x + w * (0.32 + i * 0.36), y + h / 2, h * 0.17, { fill: '#0B0E10', stroke: '#6FB7E8', sw: 0.7 }))

/** Zelio Logic, measured on the size drawing of the instruction sheets. */
const zelio: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io', 10)
  const di = inputsOf(model, io)
  const wide = w > 100
  const modular = param<string>('body', 'compact') === 'modular'
  // The small types with 24 V DC inputs that also read analog values name those IB to IE.
  const analog = !wide && !/^SR2A/.test(model.order_code ?? '')
  const inputs = [...(analog ? `${'1234'.slice(0, di - 4)}BCDE` : '123456789ABCDEFG'.slice(0, di))].map((c) => `I${c}`)
  const supply = model.supply?.includes('AC') ? ['L', 'N'] : ['+', '−']
  const rest = [...inputs, ...(wide && modular ? ['−'] : [])]
  // Screws without a contact fill up the row of the compact types.
  const blind = modular ? 0 : (wide ? 14 : 8) - rest.length
  const pitch = 5.07
  // The two screws of the supply stand a little apart.
  const upper: Run[] = [
    [9.7, 2 * pitch, 2],
    [25, (rest.length + blind) * pitch, rest.length, blind],
  ]
  const dq = Math.min(io - di, 10)
  const pairs = dq > 8 ? 7 : dq
  const outs = each(pairs, (i) => {
    const x = (wide ? 6.2 : 8.4) + i * (dq > 8 ? 14.35 : 15)
    return (
      strip(80.4, 4, [[x - 2.3, 9.2, 2]], { bare: true }) +
      // Make contact of the relay between the two screws.
      path(`M${x} 84.6v1.1h1.4l1.9 -1M${x + 3.2} 85.7h1.4v-1.1`, { stroke: DARK_INK, sw: 0.25 }) +
      names(h - 1.6, [[x - 2.6, 9.8, 3]], `1 Q${i + 1} 2`, { color: DARK_INK, size: 1.9 })
    )
  })
  // Q8, Q9 and QA share one contact.
  const last: Run[] = [[102.1, 4 * pitch, 4]]
  const state = lamps.error ? 'ERROR' : lamps.run ? 'RUN' : lamps.stop ? 'STOP' : ''
  const edge = wide ? 71 : w
  const keys = ['#56646E', '#56646E', '#56646E', '#56646E', '#12966F', '#F6F7F6']
  const step = (y: number) =>
    line(0.6, y, w - 0.6, y, '#8E918D', 0.3) + line(0.6, y + 0.35, w - 0.6, y + 0.35, '#F2F3F1', 0.3)
  return (
    // Spring for the rail; the feet for screws are pushed in.
    box(27, h - 1, 15.2, 4, { fill: '#BFC2BE', r: 1, stroke: '#4C5155', sw: 0.3 }) +
    box(31.4, h + 0.9, 6.4, 1.1, { fill: '#5A5F63', r: 0.3 }) +
    housing(0, 0, w, h, '#D0D2CF', 1.2) +
    names(4, upper, [...supply, ...rest].join(' '), { color: DARK_INK, size: 2 }) +
    strip(5.2, 4, upper, { bare: true }) +
    [10.8, 22.4, 67.2, 78.8].map(step).join('') +
    label(9.8, 17.4, model.supply ?? '', { size: 2, color: DARK_INK, max: 14 }) +
    label(26, 17.4, 'Inputs', { size: 2, color: DARK_INK }) +
    label(w - 4, 17.4, model.order_code ?? '', { size: 2.3, color: DARK_INK, anchor: 'end', weight: 600, max: 24 }) +
    label(8, 74, 'Outputs', { size: 2, color: DARK_INK }) +
    box(0.7, 23.6, 58.3, 33.8, { fill: '#ECEEEC' }) +
    box(7.2, 24.2, 45.6, 2.9, { fill: '#2B3A9E' }) +
    label(8.4, 26.4, 'Zelio Logic', { size: 2.1, color: '#FFFFFF', weight: 600 }) +
    lcd(
      8,
      28.4,
      44,
      25.2,
      [inputs.map((n) => n.slice(1)).join(''), state, '', '123456789A'.slice(0, dq)],
      lamps.power,
      { back: '#B4C78C' },
    ) +
    // Slot of the backup memory and of the programming cable.
    box(59.1, 28.8, edge - 59.1, 24, { fill: '#C3C6C2', stroke: '#4C5155', sw: 0.3 }) +
    box(59.5, 29.4, 9.4, 21.8, { fill: '#D9DBD8', stroke: '#4C5155', sw: 0.3 }) +
    box(62.7, 51.2, 3, 1.2, { fill: '#3A3F43' }) +
    path(`M${edge} 36.9a7 7 0 0 0 0 8`, { stroke: '#4C5155', sw: 0.3 }) +
    // Four grey keys, Menu/OK and, below the slot, Shift.
    each(4, (i) => arrow(9.9 + i * 10.1, 55.4, 0.9, [-90, 180, 0, 90][i]!, '#2B3A9E')) +
    label(50.6, 56.2, 'Menu/OK', { size: 1.9, color: '#2B3A9E', anchor: 'middle', weight: 600 }) +
    keys
      .map((fill, i) => {
        const x = i < 5 ? 9.4 + i * 10.15 : 64.5
        return (
          disc(x, 61.6, 3.5, { fill: '#A4A8A5', stroke: '#4C5155', sw: 0.25 }) +
          disc(x, 61.6, 2.7, { fill, stroke: '#2B2D2F', sw: 0.25 })
        )
      })
      .join('') +
    (wide
      ? line(71, 22.7, 71, 67.2, '#4C5155', 0.35) +
        each(16, (i) => disc(82.9 + (i % 4) * 10, 29.8 + Math.floor(i / 4) * 10, 0.9, { fill: '#5A5F63' }))
      : '') +
    outs +
    (dq > 8
      ? strip(80.4, 4, last, { bare: true }) + names(h - 1.6, last, 'C Q8 Q9 QA', { color: DARK_INK, size: 1.9 })
      : '')
  )
}

const CREAM = '#D6D5CC'

/** Lid of a Twido base, opened: potentiometers and the round serial ports behind it. */
const twidoPort = (cx: number, cy: number, name: string, r = 5.2) =>
  part('serial', miniDin(cx, cy, r), name) + label(cx, cy + r + 2.6, name, { size: 1.8, anchor: 'middle', color: INK })

function twidoModular({ w, h, lamps, param }: Scene) {
  const io = param('io', 20)
  const di = Math.round(io * 0.6)
  const he10 = param<string>('terminals', 'he10') === 'he10'
  const blocks = param('blocks', 1)
  const left = w > 40 ? 20 : 18.4
  const rx = left + 1
  const rw = w - rx - 2.4
  const per = w > 40 ? 12 : 8
  const pitch = (rw - 3.6) / Math.max(per - 1, 1)
  const lampRow = (y: number, side: 'in' | 'out', count: number) =>
    each(count, (i) =>
      led(rx + 1.8 + (i % per) * pitch, y + Math.floor(i / per) * 2.3, false, 'green', {
        w: 0.9,
        h: 1.2,
        off: LENS,
        io: [side, i],
      }),
    )
  const top = 27
  const long = h - top - 4
  // Both blocks have the same pitch and end level; the outputs have three contacts more.
  const step = long / 16
  const slot = rw / blocks
  return (
    housing(0, 0, w, h, CREAM, 1.5) +
    label(2.6, 6, 'Twido', { size: 3.6, weight: 700, color: DARK_INK, max: left - 4 }) +
    recess(1.8, 8.4, left - 2, h - 11, '#4B5054', 0.8) +
    dial(6, 13.4, 2.1, -50, '#F2F1EA') +
    part('connector', box(10.4, 11.4, 6, 4, { fill: '#E3E2DA', r: 0.4, stroke: '#000000', sw: 0.2 }), 'AI') +
    label(13.4, 18.4, 'AI', { size: 1.7, color: INK, anchor: 'middle' }) +
    twidoPort(left / 2 + 0.8, 26.6, 'PORT 1') +
    each(2, (i) => cover(3, 38 + i * 15.4, left - 4.4, 14, '#E3E2DA', 0.8)) +
    label(left / 2 + 0.8, 71.8, '24 V DC', { size: 1.7, color: INK, anchor: 'middle' }) +
    terminals(left / 2 + 0.8 - 6.6, 73, 3, { pitch: 4.4, height: 9, color: '#3A3E41' }) +
    box(rx, 2.6, rw, 21, { fill: '#5B6166', r: 0.8 }) +
    lampGrid(rx + 1.8, 5, ['PWR', 'RUN', 'ERR', 'STAT'], lamps, { cols: 2, dx: rw / 2 - 0.4, dy: 3.2, size: 1.7 }) +
    label(rx + 1.2, 12, 'IN', { size: 1.5, color: INK }) +
    lampRow(13.6, 'in', di) +
    label(rx + 1.2, 19, 'OUT', { size: 1.5, color: INK }) +
    lampRow(20.4, 'out', io - di) +
    each(blocks, (b) => {
      const x = rx + b * slot
      if (!he10)
        return group(
          x + slot - 0.6,
          top + (b ? 0 : 3 * step),
          terminals(0, 0, b ? 16 : 13, { pitch: step, height: slot - 1.2, color: '#3A3E41' }),
          90,
        )
      const cx = x + slot / 2
      // The even contacts stand in the right column, the highest above.
      return part(
        'connector',
        box(cx - 4.4, top, 8.8, long, { fill: '#B9BCBE', r: 0.6, stroke: '#000000', sw: 0.25 }) +
          box(cx - 3.2, top + 5, 6.4, long - 10, { fill: '#1A1D1F', r: 0.3 }) +
          each(26, (i) =>
            contact(
              (i % 2 ? 0 : 13) + Math.floor(i / 2),
              box(cx - 1.9 + (i % 2) * 2.7, top + 7 + Math.floor(i / 2) * ((long - 15) / 12), 1.1, 1.1, {
                fill: '#C9A24A',
              }),
            ),
          ) +
          each(2, (i) => box(cx - 2.6, top + 0.8 + i * (long - 4.2), 5.2, 2.6, { fill: '#5A5F63', r: 0.5 })),
      )
    }) +
    box(w - 1.4, 32, 1.4, 20, { fill: '#B4B3A9', stroke: '#000000', sw: 0.2 })
  )
}

/** Output side of the compact bases by number of points; the 40-point types start with two transistor outputs. */
const TWIDO_OUTPUTS: Record<number, string> = {
  10: 'COM0 0 1 2 COM1 3',
  16: 'COM0 0 1 2 3 COM1 4 5 COM2 6',
  24: 'COM0 0 1 2 3 COM1 4 5 6 7 COM2 8 COM3 9',
  40: 'V0+ V0- 0 V1+ V1- 1 COM2 2 3 4 5 COM3 6 7 8 9 COM4 10 11 12 13 COM5 14 COM6 15',
}

const twido: Template = (s) => {
  if (s.param<string>('body', 'compact') === 'modular') return twidoModular(s)
  const { w, h, model, lamps, param } = s
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const dq = io - di
  const eth = portCount(model, 'ethernet') > 0
  const flap = h * 0.185
  const perRow = io > 24 ? 12 : Math.max(di, 8)
  const pitch = 2.6
  const pw = Math.max(perRow * pitch + 9, 33)
  const px = w - pw - 4
  const lid = 23
  const py = flap + 6
  const rows = Math.ceil(di / perRow)
  // The order is that of the wiring diagrams in the hardware guide.
  const inputs = Array.from({ length: di }, (_, i) => String(i))
  const upper = [
    '+24V',
    '0V',
    ...(io > 24 ? ['COM0', ...inputs.slice(0, 12), 'COM1', ...inputs.slice(12)] : ['COM', ...inputs]),
  ]
  const lower = [
    ...(model.supply?.includes('AC') === false ? ['+24V', '0V', '⏚'] : ['L', 'N', '⏚']),
    ...(TWIDO_OUTPUTS[io]?.split(' ') ?? []),
  ]
  const names = (up: boolean, i: number) => (up ? upper : lower)[i] ?? ''
  const terminalFlap = (y: number, up: boolean) => {
    const count = Math.floor((w - 10) / 5)
    const x0 = (w - count * 5) / 2
    return (
      each(count, (i) => box(x0 + i * 5 + 0.8, up ? y : y + flap - 4, 3.4, 4, { fill: '#33373A', r: 0.4 })) +
      cover(1.6, up ? y + 3.2 : y, w - 3.2, flap - 3.2, '#E3E2DA', 0.8) +
      each(count, (i) =>
        label(x0 + (i + 0.5) * 5, up ? y + flap - 2 : y + 3.4, names(up, i), {
          size: 1.9,
          color: '#5C5B54',
          anchor: 'middle',
          max: 4.5,
        }),
      ) +
      box(w / 2 - 5, up ? y + 4.6 : y + flap - 5.6, 10, 1.1, { fill: '#8A897F', r: 0.5, opacity: 0.6 })
    )
  }
  const status = ['PWR', 'RUN', 'ERR', 'STAT', ...(io > 24 ? ['BAT'] : []), ...(eth ? ['LAN ACT', 'LAN ST'] : [])]
  const first = py + (io > 24 ? 12.4 : 8.4)
  const dots = (count: number, y: number, side: 'in' | 'out') =>
    each(count, (i) =>
      led(px + 8 + (i % perRow) * pitch, y + Math.floor(i / perRow) * 2.8, false, 'green', {
        w: 1.4,
        h: 1.4,
        off: LENS,
        io: [side, i],
      }),
    )
  return (
    railClip(w * 0.3, h - 0.6, 7) +
    housing(0, 0, w, h, CREAM, 2) +
    terminalFlap(1, true) +
    terminalFlap(h - flap - 1, false) +
    box(1.6, flap + 1.4, w - 3.2, 3.2, { fill: '#3A3E41', r: 0.4 }) +
    label(w - 4, flap + 3.8, 'Twido', { size: 2.5, weight: 700, color: INK, anchor: 'end' }) +
    recess(3, py, lid, h - 2 * flap - 8, '#4B5054', 0.8) +
    twidoPort(3 + lid / 2, py + 7, 'PORT 1') +
    part(
      'switch',
      each(io > 16 ? 2 : 1, (i) =>
        knob(3 + lid / 2 + (io > 16 ? i * 8 - 4 : 0), py + 20.4, 2.4, i ? 40 : -50, '#F2F1EA'),
      ),
    ) +
    (io > 10
      ? disc(3 + lid / 2, py + 33, 6.6, { fill: '#8D9498', stroke: '#000000', sw: 0.25 }) +
        disc(3 + lid / 2, py + 33, 5.4, { fill: '#E3E2DA', stroke: '#8A897F', sw: 0.3 }) +
        label(3 + lid / 2, py + 33.8, 'PORT 2', { size: 1.8, anchor: 'middle', color: DARK_INK })
      : '') +
    cover(4.4 + lid, py, px - lid - 6.4, h - 2 * flap - 8, '#E3E2DA', 0.8) +
    box(px, py, pw, first - py + 6 + (rows + Math.ceil(dq / perRow)) * 2.8, {
      fill: '#33383C',
      r: 1,
      stroke: '#0B0F12',
      sw: 0.25,
    }) +
    lampGrid(px + 3, py + 3, status, lamps, { cols: 4, dx: (pw - 3) / 4, dy: 4, size: 1.7 }) +
    label(px + 1.6, first + 0.7, 'IN', { size: 1.7, color: INK }) +
    dots(di, first, 'in') +
    label(px + 1.6, first + rows * 2.8 + 4, 'OUT', { size: 1.7, color: INK, max: 4.4 }) +
    dots(dq, first + rows * 2.8 + 3.3, 'out') +
    label(px, h - flap - 5, model.order_code ?? '', { size: 2.3, color: '#5C5B54', max: pw })
  )
}

/** Terminal blocks of the M200 by number of points: names of the contacts, block by block. */
const M200_PLUGS: Record<number, { up: string[]; down: string[] }> = {
  16: { up: [`24V 0V COM0 ${run('I', 0, 8)}`], down: [`COM0 ${run('Q', 0, 3)} COM1 ${run('Q', 4, 6)}`] },
  24: {
    up: [`24V 0V COM0 ${run('I', 0, 7)}`, `COM1 ${run('I', 8, 13)}`],
    down: [`COM0 ${run('Q', 0, 3)} COM1 ${run('Q', 4, 6)} COM2 ${run('Q', 7, 9)} NC`],
  },
  32: {
    up: [`24V 0V COM0 ${run('I', 0, 7)}`, `COM1 ${run('I', 8, 19)}`],
    down: [`NC COM0 ${run('Q', 0, 3)} NC COM1 ${run('Q', 4, 7)}`, `COM2 ${run('Q', 8, 11)}`],
  },
  40: {
    up: [`24V 0V COM0 ${run('I', 0, 7)}`, `COM1 ${run('I', 8, 23)}`],
    down: [`NC COM0 ${run('Q', 0, 3)} NC COM1 ${run('Q', 4, 7)}`, `COM2 ${run('Q', 8, 11)} COM3 ${run('Q', 12, 15)}`],
  },
}

const m200: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const eth = portCount(model, 'ethernet') > 0
  const { up, down } = M200_PLUGS[io] ?? M200_PLUGS[24]!
  const block = (x: number, text: string, lower: boolean): [number, string] => {
    const count = text.split(' ').length
    const width = count * 5.08
    const runs: Run[] = [[x, width, count]]
    return [
      x + width + 2.3,
      strip(lower ? h - 12.7 : 0, 12.4, runs, { down: lower, color: '#B6BABB' }) +
        names(lower ? h - 14.3 : 15.4, runs, text, { size: 1.8 }),
    ]
  }
  const blocks = (from: number, texts: string[], lower: boolean) => {
    let x = from
    return texts
      .map((text) => {
        const [next, art] = block(x, text, lower)
        x = next
        return art
      })
      .join('')
  }
  const dc = model.supply?.includes('AC') === false
  // The type with 16 points has a smaller middle part, its lamps stand in rows of four.
  const narrow = w < 120
  const px = narrow ? 20.7 : 33.5
  const pw = w - px - 2.7
  const bays = w > 160 ? 2 : 1
  const cx = w - 25 - bays * 35.3
  const inner = px + (narrow ? 4.7 : 3)
  const field = inner + 1.5
  const lampX = field + (narrow ? 5.7 : 7.4)
  const perRow = narrow ? 4 : 8
  const row = (y: number, count: number, side: 'in' | 'out') =>
    label(field, y + 1.6, side === 'in' ? 'IN' : 'OUT', { size: 1.6, color: INK }) +
    each(count, (i) => {
      const x = lampX + (i % perRow) * 2.8
      const cy = y + Math.floor(i / perRow) * 3.6
      return (
        led(x, cy, false, 'green', { w: 1.8, h: 1, off: LENS, io: [side, i] }) +
        label(x, cy + 2.1, String(i), { size: 1.4, color: INK, anchor: 'middle' })
      )
    })
  const status = ['PWR', 'RUN', 'ERR', 'SD', 'SL', 'BAT']
  return (
    clips(h - 1.4, 16, ...(narrow ? [47] : [22.6, w - 38.6])) +
    box(w - 20.3, -1.1, 17.8, 2, { fill: '#2E3133', r: 0.4 }) +
    housing(0, 0, w, h, '#4A4E51', 1.6) +
    box(w - 20.3, 6.2, 17.8, 6.6, { stroke: INK, sw: 0.3, r: 1 }) +
    label(w - 15.6, 10.4, 'µSD', { size: 2.2, color: INK, anchor: 'middle' }) +
    label(w - 7, 10.4, 'BAT', { size: 2.2, color: INK, anchor: 'middle' }) +
    path(`M${w - 12.8} 4.4l1.4 -2l1.4 2`, { stroke: INK, sw: 0.4 }) +
    blocks(3.9, [dc ? '24V 0V ⏚' : 'L N ⏚'], true) +
    label(11.5, h - 17, dc ? '24VDC' : '220VAC', { size: 1.7, color: INK, anchor: 'middle' }) +
    blocks(24.3, ['D1 D0 Shield COM'], true) +
    label(34.5, h - 17, 'SL', { size: 1.7, color: INK, anchor: 'middle' }) +
    blocks(3.9, up, false) +
    blocks(47, down, true) +
    label(80, h - 17, 'Relay Output', { size: 1.7, color: INK, anchor: 'middle' }) +
    (eth
      ? box(2.5, 19, 23.5, 26.6, { fill: NET_FIELD, r: 2.2 }) +
        rj45(5.6, 23.2, { w: 17.8, h: 16, link: lamps.link }) +
        label(14.3, 43.6, 'ETHERNET', { size: 2.1, color: '#FFFFFF', anchor: 'middle' }) +
        label(14.3, 48.4, 'MAC@: 00-80-F4', { size: 1.7, color: INK, anchor: 'middle' })
      : '') +
    codeLabel(narrow ? 2.9 : 6.9, 53.4, 14.6) +
    box(px, 19.2, pw, 50.2, { fill: '#3A3E41', r: 5, stroke: '#000000', sw: 0.3 }) +
    box(px + 1.8, 21.2, pw - 3.6, 46.2, { fill: '#4A4E51', r: 4, stroke: '#000000', sw: 0.3 }) +
    recess(inner, 23.6, w - 7.3 - inner, 40.6, PIT, 2) +
    label(field, 27.2, model.order_code ?? model.name, { size: 2.5, color: INK, max: cx - field - 2 }) +
    label(field, 30.2, 'Relay OUT', { size: 2.2, color: INK }) +
    row(32.8, di, 'in') +
    label(field, 46.4, 'SYS', { size: 1.6, color: INK }) +
    status
      .map(
        (name, i) =>
          mark(lampX + i * 2.8, 45.2, name, lamps, 1.8, 1) +
          label(lampX + i * 2.8, 47.4, name, { size: 1.15, color: INK, anchor: 'middle', max: 2.4 }),
      )
      .join('') +
    row(50.6, io - di, 'out') +
    each(bays, (i) => cover(cx + i * 35.3, 23.6, 34.8, 40.6, '#4B4F53', 0.6)) +
    each(bays, (i) => path(`M${cx + i * 35.3 + 15.6} 27.4l1.8 -2.6l1.8 2.6`, { stroke: INK, sw: 0.5 })) +
    cover(w - 24.6, 24.4, 17, 39.4, '#3A3E41', 1) +
    label(w - 16, 31.2, 'STOP  RUN', { size: 2, color: INK, anchor: 'middle', max: 14 }) +
    slider(w - 19.8, 33.4, 7.8, 5, lamps.run ? 1 : 0) +
    usb(w - 19.9, 45.8, 'mini') +
    seam(w - 24, 53.6, w - 8, 53.6) +
    label(w - 16, 59.4, 'USB', { size: 2, color: INK, anchor: 'middle' })
  )
}

/** Shadow of a body that is lower than the picture. A path, because the largest rectangle gives the other faces their colour. */
const shade = (w: number, h: number) => path(`M0.8 1.4h${w}v${h}h-${w}z`, { fill: '#000000', opacity: 0.18 })

/** Light grey plug of the supply, below the body of most Modicon controllers. */
const PLUG = '#A9AEB0'

/** Block M221 of 70 mm: sockets on the left, two upright terminal blocks on the right. */
function m221Book({ w, h, model, lamps, param }: Scene) {
  const body = h - 12
  const half = param('io', 16) / 2
  const he10 = param<string>('terminals', 'screw') === 'he10'
  const eth = portCount(model, 'ethernet') > 0
  const status = ['PWR', 'RUN', 'ERR', 'SD', 'BAT', ...(eth ? ['SL'] : ['SL1', 'SL2'])]
  const pitch = 1.88
  const supply: Run[] = [[4, 20, 3]]
  const power =
    box(4, body - 0.4, 20, h - body + 0.4, { fill: PLUG, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    strip(body, 8.6, supply, { color: PLUG, down: true }) +
    names(h - 1, supply, '24V 0V ⏚', { size: 2.2, color: DARK_INK })
  const block = (x: number, y: number, tall: number, side: string, below: string, list: string[]) =>
    group(x + 10.8, y, terminals(0, 0, list.length, { pitch: tall / list.length, height: 10.8, type: 'plug' }), 90) +
    list
      .map((name, i) =>
        label(x - 0.4, y + (i + 0.5) * (tall / list.length) + 0.6, name, {
          size: 1.5,
          color: INK,
          anchor: 'end',
          max: 2.9,
        }),
      )
      .join('') +
    label(x + 5.8, y - 1, side, { size: 1.8, color: INK, anchor: 'middle' }) +
    label(x + 5.8, y + tall + 2.2, below, { size: 1.7, color: INK, anchor: 'middle' })
  // Black frame of a flat cable with a latch at each end, the pins 2.54 mm apart; the even ones on the right, 20 above.
  const ribbon = (x: number, below: string) =>
    part(
      'connector',
      box(x, 38.8, 11.2, 48.2, { fill: '#17191B', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        box(x + 1.8, 48, 7.6, 30, { fill: '#2B2E30', r: 0.3 }) +
        each(20, (i) =>
          contact(
            (i % 2 ? 0 : 10) + Math.floor(i / 2),
            box(x + 3.8 + (i % 2) * 2.54, 50.9 + Math.floor(i / 2) * 2.54, 1, 1, { fill: '#C9A24A' }),
          ),
        ) +
        each(2, (i) =>
          box(x + 2.4, 40.4 + i * 39.2, 6.4, 5.8, { fill: '#3A3E41', r: 0.6, stroke: '#000000', sw: 0.2 }),
        ),
      below,
    ) + label(x + 5.6, 89.2, below, { size: 1.7, color: INK, anchor: 'middle' })
  const numbers = (x: number, side: 'in' | 'out') =>
    each(
      half,
      (i) =>
        led(x, 5.2 + i * pitch, false, 'green', { w: 1.6, h: 0.9, off: LENS, io: [side, i] }) +
        label(x + (side === 'in' ? 1.5 : -1.5), 5.8 + i * pitch, String(i), {
          size: 1.6,
          color: INK,
          anchor: side === 'in' ? 'start' : 'end',
        }),
    )
  return (
    clips(body, 15.6, 27) +
    (he10 ? power : '') +
    shade(w, body) +
    housing(0, 0, w, body, MODICON, 1.6) +
    // Bay of the two analog inputs, with its plug standing upright.
    recess(1.4, 0.8, 22.6, 30.4, PIT, 1.4) +
    box(9, 14, 8, 13, { fill: '#C9CCCD', r: 0.5, stroke: '#000000', sw: 0.25 }) +
    each(4, (i) => box(11.6, 15.4 + i * 2.9, 2.8, 1.7, { fill: '#0A0D0E', r: 0.2 })) +
    upright(6.6, 20.4, 'Analog IN') +
    upright(5, 50.8, 'Serial') +
    sideways(7.7, 41.5, 13.6, 18.5, 'right', { shell: SERIAL }) +
    (eth ? box(1.4, 66, 22.4, 22, { fill: NET_FIELD, r: 1.4 }) : '') +
    upright(5, 77.2, eth ? 'Ethernet' : 'Serial') +
    sideways(7.7, 68, 13.6, 18.4, 'right', eth ? { link: lamps.link } : { shell: SERIAL }) +
    recess(26.7, 2.6, 13.3, 84.4, PIT, 1.4) +
    cardSlot(31.8, 10, { w: 25, h: 3.6, vertical: true }) +
    upright(30.2, 22.5, 'SD') +
    slider(34.2, 38.8, 3.6, 6.2, lamps.run ? 0 : 1) +
    label(33.4, 41, 'Run', { size: 1.6, color: INK, anchor: 'end' }) +
    label(33.4, 44.6, 'Stop', { size: 1.6, color: INK, anchor: 'end' }) +
    seam(27.4, 50, 39.4, 50) +
    usb(32, 69.4, 'mini', true) +
    upright(30.2, 73.4, 'USB') +
    recess(41.7, 1.6, 26.8, 35, PIT, 1.4) +
    label(50.2, 3.8, 'IN', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(61.4, 3.8, 'OUT', { size: 1.5, color: INK, anchor: 'middle' }) +
    status
      .map(
        (name, i) =>
          label(46.2, 5.8 + i * pitch, name, { size: 1.6, color: INK, anchor: 'end', max: 4 }) +
          mark(47.4, 5.2 + i * pitch, name, lamps, 1.6, 0.9),
      )
      .join('') +
    numbers(50.2, 'in') +
    numbers(61.4, 'out') +
    line(64, 4, 64, 34.4, INK, 0.3) +
    upright(66.6, 19.2, `M221  ${model.order_code ?? ''}`, { size: 1.8 }) +
    (he10
      ? ribbon(43.9, 'CN1') + ribbon(56.8, 'CN2')
      : block(44, 50.4, 36.4, 'DC IN', 'TB1', [...'01234567', 'COM0', 'COM0']) +
        block(58.2, 47, 39.8, 'Ry OUT', 'TB2', [...'0123', 'COM1', 'NC', ...'4567', 'COM2']) +
        power)
  )
}

/** Plugs and cartridge bays of the compact M221 by number of points, read off the figures of the guide. */
const M221_FRONT: Record<number, { up: Run[]; down: Run[]; relay: string; source: string; bays: Run[]; clip: number }> =
  {
    16: {
      up: [[30, 63, 12]],
      down: [[45, 48, 9]],
      relay: `COM0 ${run('Q', 0, 3)} COM1 ${run('Q', 4, 6)}`,
      source: `${run('Q', 0, 6)} V+ V-`,
      bays: [[39, 36, 1]],
      clip: 41.5,
    },
    24: {
      up: [
        [17, 42.8, 8],
        [59.8, 48.2, 9],
      ],
      down: [[44, 64, 13]],
      relay: `COM0 ${run('Q', 0, 3)} COM1 ${run('Q', 4, 7)} COM2 Q8 Q9`,
      source: `${run('Q', 0, 9)} V+ V+ V-`,
      bays: [[38.6, 35, 1]],
      clip: 52,
    },
    40: {
      up: [
        [17.7, 47.6, 9],
        [65.3, 47.6, 9],
        [112.9, 47.6, 9],
      ],
      down: [
        [55, 52.4, 10],
        [107.6, 52.4, 10],
      ],
      relay: `COM0 ${run('Q', 0, 3)} COM1 ${run('Q', 4, 7)} COM2 ${run('Q', 8, 11)} COM3 ${run('Q', 12, 15)}`,
      source: `${run('Q', 0, 7)} V0+ V0- ${run('Q', 8, 15)} V1+ V1-`,
      bays: [
        [38.7, 34.6, 1],
        [76.6, 34.6, 1],
      ],
      clip: 76,
    },
  }

const m221: Template = (s) => {
  // The plug of the supply hangs below the body and counts in the height of the guide.
  s.shadow = { top: s.h, r: 0 }
  if (s.param<string>('body', 'compact') === 'book') return m221Book(s)
  const { w, h, model, lamps, param } = s
  const body = 90
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const dq = io - di
  const eth = portCount(model, 'ethernet') > 0
  const relay = /R$/.test(model.order_code ?? '')
  const { up, down, bays, clip, ...text } = M221_FRONT[io] ?? M221_FRONT[24]!
  const supply: Run[] = [[2, 18, 3]]
  const status = ['PWR', 'RUN', 'ERR', 'SD', 'BAT', 'SL']
  const [lastX, lastW] = bays.at(-1)!
  const fx = lastX + lastW + 1.4
  const end = w - 3.2
  const pitch = Math.min(2, (end - fx - 1.6) / di)
  // The rows of lamps end at the right edge; the numbers of the inputs stand above, those of the outputs below.
  const row = (y: number, count: number, side: 'in' | 'out') =>
    each(count, (i) => {
      const x = end - 1 - (count - 1 - i) * pitch
      return (
        led(x, y, false, 'green', { w: pitch * 0.55, h: 1.8, off: LENS, io: [side, i] }) +
        label(x, side === 'in' ? y - 1.4 : y + 2.4, String(i), {
          size: 1.3,
          color: INK,
          anchor: 'middle',
          max: pitch - 0.2,
        })
      )
    })
  return (
    clips(body + 2.2, 11.4, clip) +
    shade(w, body) +
    housing(0, 0, w, body, MODICON, 1.4) +
    codeLabel(2, 2.6, 10) +
    strip(-2.4, 13.4, up) +
    names(13.8, up, `${relay ? '24V 0V' : 'NC NC'} COM ${run('I', 0, di - 1)}`) +
    box(2, body - 0.6, 18, h - body + 0.6, { fill: PLUG, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    strip(body - 0.6, 10, supply, { down: true, color: PLUG }) +
    names(h - 1.2, supply, relay ? 'L N ⏚' : '24V 0V ⏚', { size: 2.4, color: DARK_INK }) +
    // Behind this door: switch, memory card and USB, from the top to the bottom.
    roundRight(0.2, 25, 15.6, 64.6, 2.4) +
    slider(3.2, 28.8, 3.6, 5.8, lamps.run ? 0 : 1) +
    label(8, 31, 'Run', { size: 1.7, color: INK }) +
    label(8, 34, 'Stop', { size: 1.7, color: INK }) +
    cardSlot(4.2, 39.6, { w: 27, h: 4, vertical: true }) +
    upright(11.6, 53, 'SD') +
    seam(0.8, 69.4, 15, 69.4) +
    usb(6.8, 76.6, 'mini', true) +
    upright(5, 80.6, 'USB') +
    recess(17.4, 26.4, w - 18.6, 42.8, PIT, 1.4) +
    // Plug of the two analog inputs, above the socket of the serial line.
    box(18.8, 29.4, 18.4, 15.8, { fill: '#8D9498', r: 0.8, stroke: '#000000', sw: 0.25 }) +
    box(21.4, 31.4, 13.2, 5, { fill: '#2B2D2F', r: 0.4 }) +
    each(4, (i) => box(22.4 + i * 3, 32.4, 2, 3, { fill: '#D7DBDD', r: 0.2 })) +
    box(22.6, 37.6, 10.8, 6, { fill: '#5A5F63', r: 1.6 }) +
    rj45(20, 48.4, { w: 16.6, h: 17, flip: true, shell: SERIAL }) +
    label(28.3, 68, 'Serial', { size: 1.6, color: INK, anchor: 'middle' }) +
    each(bays.length, (i) => {
      const [x, bw] = bays[i]!
      return cover(x, 27.4, bw, 40.8, '#4B4F53', 0.8) + box(x + bw / 2 - 2, 25.8, 4, 1.8, { fill: '#5A5F63', r: 0.3 })
    }) +
    label(fx, 31, 'M221', { size: 3, color: INK, weight: 700 }) +
    label(fx, 34, relay ? 'Relay OUT' : 'Tr OUT Source', { size: 1.8, color: INK, max: end - fx }) +
    label(end, 36.8, 'IN', { size: 1.6, color: INK, anchor: 'end' }) +
    row(40.4, di, 'in') +
    row(44.6, dq, 'out') +
    label(end, 49.6, 'OUT', { size: 1.6, color: INK, anchor: 'end' }) +
    status
      .map((name, i) => {
        const x = end - 1 - (5 - i) * 2.4
        return (
          mark(x, 52.4, name, lamps, 1.2, 1.8) +
          label(x + 0.6, 54.2, name, { size: 1.6, color: INK, anchor: 'end', rotate: -90 })
        )
      })
      .join('') +
    seam(fx, 60, end, 60) +
    label(end, 64.4, model.order_code ?? model.name, { size: 1.9, color: DIM, anchor: 'end', max: end - fx }) +
    (eth
      ? box(15.9, 73.8, 3.4, 15.8, { fill: NET_FIELD }) +
        upright(18.3, 81.7, 'Ethernet', { size: 1.8 }) +
        rj45(19.2, 73.8, { w: 18.4, h: 15.8, link: lamps.link }) +
        label(19.2, 72.4, 'MAC@ 00-80-F4', { size: 1.5, color: INK })
      : '') +
    names(79, down, relay ? text.relay : text.source) +
    strip(body - 9.6, 13, down, { down: true })
  )
}

/** Output plugs of the M241: seven fast ones, then the rest. */
const M241_OUTPUTS: Record<string, string> = {
  '24R': `V0+ V0- ${run('TR', 0, 3)} ⏚ COM1 Q4 Q5 COM2 Q6 Q7 COM3 Q8 COM4 Q9`,
  '24T': `V0+ V0- ${run('Q', 0, 3)} ⏚ V1+ V1- ${run('Q', 4, 7)} V2+ V2- Q8 Q9`,
  '40R': `V0+ V0- ${run('TR', 0, 3)} ⏚ COM1 ${run('Q', 4, 7)} COM2 Q8 Q9 COM3 Q10 Q11 COM4 Q12 Q13 COM5 Q14 COM6 Q15`,
  '40T': `V0+ V0- ${run('Q', 0, 3)} ⏚ V1+ V1- ${run('Q', 4, 7)} V2+ V2- ${run('Q', 8, 11)} V3+ V3- ${run('Q', 12, 15)}`,
}

const m241: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const body = 90
  const io = param('io', 24)
  const big = io > 24
  const di = inputsOf(model, io)
  const eth = portCount(model, 'ethernet') > 0
  const can = portCount(model, 'can') > 0
  const relay = /R$/.test(model.order_code ?? '')
  const status = ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'BAT', 'SL1', 'SL2', 'TM4']
  if (eth) status.push('ETH')
  if (can) status.push('CAN_R', 'CAN_E')
  const serial: Run[] = [[big ? 12 : 15, 21.4, 4]]
  const first: Run[] = [[big ? 33.8 : 36.8, 66.8, 13]]
  const second: Run[] = [big ? [100.8, 87, 17] : [103.8, 36, 7]]
  const down: Run[] = big
    ? [
        [48, 36, 7],
        [84.2, 92.6, 18],
      ]
    : [
        [47.6, 36, 7],
        [83.8, 51.4, 10],
      ]
  const supply: Run[] = [[10, 18, 3]]
  const bus: Run[] = [[11.4, 24, 5]]
  const door = w - 16.4
  const edge = door - 1.6
  const digitX = edge - 13.4
  const bays = big ? 2 : 1
  const bx = digitX - 1.6 - bays * 35.6
  // The numbers themselves light up.
  const digits = (y: number, count: number, side: 'in' | 'out') =>
    each(count, (i) => {
      const at: Terminal = [side, i]
      const x = digitX + 1.4 + (i % 4) * 3.2
      const cy = y + Math.floor(i / 4) * 3.8
      return terminalLamp(
        at,
        box(x - 1.4, cy - 1.7, 2.8, 2.4, { fill: '#191C1E', r: 0.2 }) +
          label(x, cy + 0.1, String(i), {
            size: 1.7,
            color: terminalLit(at) ? LED.green : DIM,
            anchor: 'middle',
            max: 2.4,
          }),
      )
    })
  s.shadow = { top: h, r: 0 }
  return (
    clips(body - 0.6, 15.6, ...(big ? [37, 137.4] : [25, 109])) +
    shade(w, body) +
    housing(0, 0, w, body, MODICON, 1.2) +
    disc(6.6, 8, 4, { fill: '#33373A', stroke: '#000000', sw: 0.3 }) +
    disc(w - 7.4, 81.4, 4, { fill: '#33373A', stroke: '#000000', sw: 0.3 }) +
    strip(1.2, 11.6, first) +
    strip(1.2, 11.6, second) +
    names(16, first, `${relay ? '24V 0V' : 'NC NC'} COM0 ${run('I', 0, 3)} ⏚ COM1 ${run('I', 4, 7)}`) +
    names(16, second, `COM2 ${run('I', 8, di - 1)}`) +
    codeLabel(3.8, 19, 10) +
    (eth
      ? box(1.8, 31, 23, 33.4, { fill: NET_FIELD, r: 1 }) +
        rj45(4, 44.6, { w: 18.6, h: 18, link: lamps.link, flip: true }) +
        label(13.3, 67.4, 'Ethernet', { size: 2.1, color: INK, anchor: 'middle' }) +
        label(13.3, 69.8, 'MAC@ 00-80-F4', { size: 1.5, color: INK, anchor: 'middle' })
      : '') +
    box(32, 20, edge - 32, 50, { fill: PIT, r: 3.4, stroke: '#0B0F12', sw: 0.4 }) +
    lampColumn(35.6, 25, status, lamps, 3.4) +
    line(46.4, 23, 46.4, 67, INK, 0.3) +
    label(bx - 3, 26, 'M241', { size: 4, color: INK, anchor: 'end', weight: 700 }) +
    label(bx - 3, 30.4, model.order_code ?? model.name, { size: 2.6, color: INK, anchor: 'end', max: bx - 51 }) +
    label(bx - 3, 34, relay ? 'RELAY' : 'Tr OUT Source', { size: 2.6, color: INK, anchor: 'end' }) +
    each(bays, (i) => {
      const x = bx + i * 35.6
      return (
        cover(x, 20.4, 35.2, 49.2, '#4B4F53', 0.4) +
        label(x + 4, 24.6, 'I0 U0 0V I1 U1 V+ V- ⏚', { size: 2, color: INK, max: 27 }) +
        each(4, (k) => box(x + 6 + k * 7, 65.6, 2.4, 1.2, { fill: LENS, r: 0.2 })) +
        label(x + 28.2, 64.6, 'PWR', { size: 1.7, color: INK, anchor: 'middle' })
      )
    }) +
    label(digitX, 24.4, 'IN', { size: 2.2, color: INK }) +
    digits(28, di, 'in') +
    label(digitX, 51.4, 'OUT', { size: 2.2, color: INK }) +
    digits(55, io - di, 'out') +
    // Door at the right with the switch, battery, memory card and USB behind it.
    recess(door, 19.6, 16, 50.6, PIT, 2) +
    slider(door + 1.6, 21.8, 3.4, 6, lamps.run ? 0 : 1) +
    label(door + 6, 24, 'RUN', { size: 1.6, color: INK }) +
    label(door + 6, 27, 'STOP', { size: 1.6, color: INK }) +
    box(door + 1, 30, 6, 25, { fill: '#8D9498', r: 2.4, stroke: '#000000', sw: 0.25 }) +
    disc(door + 4, 42.4, 1.8, { stroke: '#2B2D2F', sw: 0.4 }) +
    line(door + 3, 42.4, door + 5, 42.4, '#2B2D2F', 0.4) +
    line(door + 4, 41.4, door + 4, 43.4, '#2B2D2F', 0.4) +
    cardSlot(door + 9, 29.4, { w: 26, h: 3.8, vertical: true }) +
    seam(door + 0.6, 57.6, door + 15.4, 57.6) +
    usb(door + 4, 61.2, 'mini') +
    (can
      ? disc(8.4, 83.4, 2, { fill: '#17191B', stroke: DIM, sw: 0.3 }) +
        disc(38.4, 83.4, 2, { fill: '#17191B', stroke: DIM, sw: 0.3 }) +
        strip(79.4, 9, bus) +
        names(78, bus, 'NC CAN_H Shield CAN_L GND', { size: 1.6 }) +
        label(23.4, 74.8, 'CANopen', { size: 2.2, color: INK, anchor: 'middle' }) +
        slider(42.4, 78, 3.4, 6, 1) +
        label(44.1, 87, 'LT', { size: 1.9, color: INK, anchor: 'middle' })
      : box(6, 78.6, 38, 10.6, { fill: '#33373A', r: 0.6 })) +
    strip(1.2, 11.6, serial) +
    names(16, serial, 'COM Shield D0 D1') +
    label(serial[0]![0] + 10.7, 18.4, 'TB Serial 2', { size: 1.7, color: INK, anchor: 'middle' }) +
    label(serial[0]![0] + 10.7, 20.6, 'RJ45 Serial 1', { size: 1.7, color: INK, anchor: 'middle' }) +
    // The plug hangs lower than the picture reaches, so it is drawn a little shorter.
    box(8.8, body - 0.6, 20.4, 7.9, { fill: PLUG, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    strip(body - 0.6, 5.2, supply, { color: PLUG, down: true }) +
    names(body + 6.5, supply, relay ? 'L N ⏚' : '+ − ⏚', { size: 2.2, color: DARK_INK }) +
    names(75.4, down, M241_OUTPUTS[`${big ? 40 : 24}${relay ? 'R' : 'T'}`]!) +
    strip(77.4, 11.6, down, { down: true })
  )
}

const m251: Template = ({ w, h, model, lamps, param }) => {
  const can = param<string>('second', 'ethernet') === 'canopen'
  const status = can
    ? ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'BAT', 'ETH', 'SL', 'TM4', 'CAN-R', 'CAN-E']
    : ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'BAT', 'ETH.1', 'SL', 'TM4', 'ETH.2']
  const net = { link: lamps.link }
  return (
    // Lugs for screws, clips and the plug of the supply; only their edge is seen from the front.
    box(1, -2.8, 8.6, 4, { fill: MODICON, r: 0.8, stroke: '#0B0F12', sw: 0.3 }) +
    box(w - 9.6, h - 1.2, 8.8, 4, { fill: MODICON, r: 0.8, stroke: '#0B0F12', sw: 0.3 }) +
    clips(h - 1.4, 9, 3.6, 33.4) +
    box(13.7, h - 0.6, 20.2, 3.4, { fill: '#8D9498', stroke: '#000000', sw: 0.25 }) +
    each(3, (i) => disc(17.4 + i * 6.4, h + 1.4, 1.2, { fill: '#5A5F63', stroke: '#000000', sw: 0.2 })) +
    housing(0, 0, w, h, MODICON, 1.4) +
    codeLabel(2, 2.4, 8.8) +
    slider(9.6, 13.4, 3.4, 6, lamps.run ? 0 : 1) +
    label(9, 15.8, 'RUN', { size: 1.6, color: INK, anchor: 'end' }) +
    label(9, 18.8, 'STOP', { size: 1.6, color: INK, anchor: 'end' }) +
    box(1.3, 48.4, 22.7, 37, { fill: NET_FIELD, r: 1 }) +
    label(16, 46.6, can ? 'Ethernet' : 'Ethernet 1', { size: 2.1, color: INK, anchor: 'middle' }) +
    sideways(9.6, 49.4, 12.8, 16.6, 'left', net) +
    sideways(9.6, 67.6, 12.8, 16.6, 'left', net) +
    (can
      ? ''
      : label(33.4, 66, 'Ethernet 2', { size: 2.1, color: INK, anchor: 'middle' }) +
        sideways(27, 67.6, 12.6, 16.6, 'right', net)) +
    label(16, 25.4, 'Serial', { size: 2.1, color: INK, anchor: 'middle' }) +
    sideways(9.6, 26.8, 12.8, 16.4, 'right', { shell: SERIAL }) +
    (can ? dsub(26, 53, 9, { vertical: true, male: true }) + upright(42, 68.5, 'CANopen', { size: 2.2 }) : '') +
    box(24, 3.6, w - 24.4, 46.6, { fill: PIT, r: 3.4, stroke: '#0B0F12', sw: 0.4 }) +
    lampColumn(26.8, 8.4, status, lamps, 3.4) +
    line(34.6, 6.6, 34.6, 45.6, INK, 0.3) +
    upright(37.6, 26.8, `M251  ${model.order_code ?? ''}`, { size: 2.4 }) +
    seam(39.2, 4, 39.2, 49.8) +
    cardSlot(43.4, 7.6, { w: 26, h: 3.8, vertical: true }) +
    upright(50.6, 20.6, 'SD') +
    usb(43.8, 38.4, 'mini', true) +
    upright(51, 42.4, 'USB') +
    label(2.6, 88.4, 'MAC@ 00-80-F4', { size: 1.6, color: INK })
  )
}

/** Upright D-sub with three rows of five, as the encoder socket of the M262 has it. */
const hd15 = (x: number, y: number) =>
  part(
    'serial',
    box(x + 2.2, y, 7, 31, { fill: '#AEB6BB', r: 3.4, stroke: '#000000', sw: 0.25 }) +
      each(2, (i) => disc(x + 5.7, y + 3.6 + i * 23.8, 2.2, { fill: '#8C959B', stroke: '#000000', sw: 0.25 })) +
      path(`M${x + 1.6} ${y + 9}l8.2 -1.6q2 0 2 2v12.2q0 2 -2 2l-8.2 -1.6q-1.6 -0.4 -1.6 -2v-9q0 -1.6 1.6 -2Z`, {
        fill: '#C9CFD2',
        stroke: '#4C5155',
        sw: 0.4,
      }) +
      // The first row is the longer side, on the right; contact 1 is the lowest of it.
      each(15, (i) => {
        const column = Math.floor(i / 5)
        return contact(
          i,
          disc(x + 9.4 - column * 3.5, y + 20.4 - (i % 5) * 2.5 + (column === 1 ? 1.2 : 0), 0.62, { fill: '#07090A' }),
        )
      }),
  )

const m262: Template = ({ w, h, model, lamps, param }) => {
  const half = param('io', 8) / 2
  const motion = param('motion', false)
  const status = [
    'PWR',
    'RUN',
    'ERR',
    'FSP',
    'I/O',
    'SD',
    'SL',
    'ETH.1',
    'ETH.2',
    'MS',
    'NS',
    ...(motion ? ['S3'] : []),
  ]
  const net = { link: lamps.link }
  // Upright plug: the wires leave at the right, the names stand at the left.
  const plug = (x: number, y: number, pitch: number, list: string[], width = 8.4) =>
    group(x + width, y, terminals(0, 0, list.length, { pitch, height: width, type: 'plug', color: BLOCK }), 90) +
    list
      .map((name, i) => label(x - 0.8, y + (i + 0.5) * pitch + 0.7, name, { size: 1.8, color: INK, anchor: 'end' }))
      .join('')
  const lampRows = (y: number, side: 'in' | 'out') =>
    label(120.6, y - 2, side === 'in' ? 'IN' : 'OUT', { size: 1.8, color: INK, anchor: 'middle' }) +
    each(
      half,
      (i) =>
        led(118.6, y + 0.6 + i * 3.6, false, 'green', { w: 2, h: 1.1, off: LENS, io: [side, i] }) +
        label(120.6, y + 1.3 + i * 3.6, String(i), { size: 1.7, color: INK }),
    )
  return (
    // Lugs for screws; only their edge fits on the picture.
    box(3.6, h - 1.2, 8.4, 4, { fill: '#9BA1A4', r: 0.8, stroke: '#0B0F12', sw: 0.3 }) +
    box(113, h - 1.2, 8.6, 4, { fill: '#9BA1A4', r: 0.8, stroke: '#0B0F12', sw: 0.3 }) +
    housing(0, 0, w, h, '#4B4F52', 1.2) +
    box(1.6, 28.2, 23.4, 21, { fill: motion ? SAFETY : NET_FIELD, r: 1 }) +
    (motion ? box(1.6, 28.2, 4.4, 21, { fill: NET_FIELD, r: 1 }) : '') +
    upright(4.6, 38.7, 'Ethernet 1') +
    (motion ? upright(8.2, 42.4, 'SERCOS', { size: 1.8 }) : '') +
    sideways(9.4, 30, 13.6, 17.4, 'left', net) +
    box(1.6, 50.2, 23.4, 41.8, { fill: NET_FIELD, r: 1 }) +
    upright(4.6, 71, 'Ethernet 2') +
    sideways(9.4, 52.2, 13.6, 17.4, 'left', net) +
    sideways(9.4, 72.8, 13.6, 17.4, 'left', net) +
    each(3, (i) => upright(8.2, [31.8, 60.9, 81.5][i]!, `CN${i + 1}`, { size: 1.5 })) +
    box(25.8, 8.4, 28, 47, { fill: PIT, r: 3.4, stroke: '#0B0F12', sw: 0.4 }) +
    lampColumn(29, 13, status, lamps, 3.3) +
    seam(39.6, 9, 39.6, 55) +
    cardSlot(43.6, 13, { w: 26, h: 4, vertical: true }) +
    upright(51.4, 26, 'SD') +
    usb(43.8, 43, 'mini', true) +
    upright(51.4, 47, 'USB') +
    label(58.4, 34.6, 'M262', { size: 4, color: INK, weight: 700 }) +
    label(58.4, 39, model.order_code ?? model.name, { size: 2.6, color: INK, max: 40 }) +
    label(58.4, 42.6, 'Tr OUT Source', { size: 2.4, color: INK }) +
    slider(35.6, 59.6, 4, 7.6, lamps.run ? 0 : 1) +
    label(41.2, 62.4, 'RUN', { size: 2.2, color: INK }) +
    label(41.2, 66.8, 'STOP', { size: 2.2, color: INK }) +
    codeLabel(40, 72, 12) +
    each(2, (i) => upright(28 + i * 3, 79, `MAC@ Eth${i + 1}: 00-80-F4`, { size: 1.7 })) +
    box(75, 7, 23.4, 21.6, { fill: PIT, r: 1.4, stroke: '#E6E8E9', sw: 0.4 }) +
    upright(77.6, 17.8, 'Serial') +
    sideways(81.6, 9.2, 13.6, 17.4, 'left', { shell: SERIAL }) +
    upright(80.8, 17.8, 'CN6', { size: 1.5 }) +
    seam(101.3, 1, 101.3, h - 1) +
    seam(101.8, 56.8, w - 1, 56.8) +
    // One plug of eleven contacts: the inputs with their common, then the outputs with their supply.
    box(106.4, 6.2, 9.2, 45, { fill: '#17191B', r: 0.5 }) +
    plug(106.8, 7.7, 3.8, [...run('I', 0, 3).split(' '), 'C']) +
    plug(106.8, 26.7, 3.8, [...run('Q', 0, 3).split(' '), '24V', '0V']) +
    upright(118.4, 49.6, 'CN8', { size: 1.5 }) +
    box(116.6, 7.4, 7.6, 38.6, { fill: '#5F6467', r: 2, stroke: '#17191B', sw: 0.5 }) +
    lampRows(13.4, 'in') +
    lampRows(31.6, 'out') +
    box(87.2, 62.6, 10.4, 28.8, { fill: '#17191B', r: 0.5 }) +
    plug(87.6, 64.3, 5.08, ['AL1', 'AL2', '24V', '0V', '⏚'], 9.6) +
    upright(99.8, 77, 'CN7', { size: 1.5 }) +
    // The first two are the contact of the alarm relay.
    path('M79 64.6h-3.4v3M75.6 70.4v3h3.4M75.6 70.4l-1.6 -2.8', { stroke: INK, sw: 0.3 }) +
    path('M79 75h-3.4v9.4h3.4', { stroke: INK, sw: 0.3 }) +
    upright(74.8, 79.7, 'PLC') +
    (motion
      ? hd15(107.2, 60) + upright(105.4, 75.5, 'Encoder', { size: 2.2 }) + upright(120.8, 75.5, 'CN9', { size: 1.5 })
      : '')
  )
}

/** Lamps of the M340 in the places of the manual: column and row. */
const M340_LAMPS: Record<string, [number, number]> = {
  RUN: [0, 0],
  ERR: [1, 0],
  'I/O': [2, 0],
  'CAN RUN': [0, 1],
  'CAN ERR': [1.5, 1],
  'SER COM': [0, 2],
  'CARD ERR': [1.5, 2],
  'ETH ACT': [0, 3],
  'ETH STS': [1.5, 3],
  'ETH 100': [1.5, 4],
}

const m340: Template = ({ w, h, model, lamps, param }) => {
  const leds = param<string[]>('leds', ['RUN', 'ERR', 'I/O'])
  const can = portCount(model, 'can') > 0
  const eth = portCount(model, 'ethernet') > 0
  const serial = portCount(model, 'rs485') > 0
  const x = 14.4
  // The ring around a socket tells the ports apart: black for serial, green for Ethernet.
  const socket = (y: number, name: string, ring: string, link: boolean) =>
    box(x - 1.3, y - 1.3, 16.6, 14.6, { fill: ring, r: 0.8, stroke: '#000000', sw: 0.25 }) +
    rj45(x, y, { link }) +
    label(x + 7, y - 2, name, { size: 1.9, color: INK, anchor: 'middle' })
  const net = (y: number) => socket(y, 'ETHERNET', '#2FA84A', lamps.link)
  const bus = (y: number) => socket(y, 'SERIAL', '#121516', false)
  return (
    housing(0, 0, w, h, '#45494C', 1.2) +
    box(1.4, 1.2, w - 2.8, 5, { fill: '#2B2E30', r: 0.5 }) +
    label(w / 2, 4.8, model.name, { size: 2.9, color: '#FFFFFF', anchor: 'middle', weight: 600, max: w - 5 }) +
    recess(1.8, 7.2, w - 3.6, 17, '#121516') +
    leds
      .map((name) => {
        const [col, row] = M340_LAMPS[name] ?? [0, 0]
        return lampGrid(3.6 + col * 9.7, 9.4 + row * 3.2, [name], lamps, {
          cols: 1,
          dx: col % 1 || !col ? 12 : 9.6,
          dy: 1,
          size: 1.7,
        })
      })
      .join('') +
    // Memory card door on the left, with the round lamp and grip on top.
    cover(2.6, 27, 8, 33, '#5A5F63', 0.8) +
    disc(6.6, 31.6, 2.4, { fill: '#2B2E30', stroke: '#000000', sw: 0.2 }) +
    label(7.4, 50, 'CARD', { size: 2, color: INK, anchor: 'middle', rotate: -90 }) +
    box(4.4, 57.4, 4.4, 1.4, { fill: '#2B2E30', r: 0.4 }) +
    usb(17.6, 27, 'mini') +
    label(27, 30, 'USB', { size: 1.7, color: INK, max: 4.4 }) +
    (eth ? net(39) : serial && can ? bus(39) : '') +
    (can
      ? dsub(15.6, 63, 9, { vertical: true, length: 29, male: true }) +
        label(11.4, 77.5, 'CANopen', { size: 1.9, color: INK, anchor: 'middle', rotate: -90 })
      : serial
        ? bus(72)
        : '') +
    box(2.6, 64, 5, 26, { fill: '#3B3F42', r: 0.5 }) +
    screw(w / 2, h - 3.2, 1.9)
  )
}

const m580: Template = ({ w, h, model, lamps, param }) => {
  const leds = param<string[]>('leds', ['RUN', 'ERR', 'I/O', 'DL', 'BACKUP', 'ETH MS', 'ETH NS'])
  const safety = param('safety', param<string>('variant', 'standard') === 'safety')
  const hot = param<string>('variant', 'standard') === 'redundant'
  const x = 41
  const socket = (y: number, name: string) =>
    box(x - 1.2, y - 1.2, 17.4, 15.4, { fill: '#2FA84A', r: 0.8, stroke: '#000000', sw: 0.25 }) +
    rj45(x, y, { w: 15, h: 13, link: lamps.link }) +
    label(x - 2.6, y + 6.5, name, { size: 1.9, color: INK, anchor: 'middle', rotate: -90, max: 14 })
  const lw = 29
  return (
    housing(0, 0, w, h, safety ? '#8E1F28' : '#5F6367', 1.6) +
    box(2, 1.8, w - 4, 6.4, { fill: '#2B2E30', r: 0.6 }) +
    label(4, 6.3, model.name, { size: 3.6, color: '#FFFFFF', weight: 600, max: w * 0.55 }) +
    label(w - 4, 6.2, 'M580', { size: 2.8, color: DIM, anchor: 'end' }) +
    codeLabel(4, 11, 10) +
    recess(19.4, 10, w - 22.4, 22.4, '#121516') +
    lampGrid(21.2, 12.8, leds, lamps, { cols: 3, dx: 14, dy: 4.2, size: 1.5 }) +
    box(3, 34.6, w - 6, 5, { fill: '#E4E6E7', r: 0.5 }) +
    label(4.6, 38, 'MAC', { size: 1.9, color: DARK_INK }) +
    label(w / 2, 38, 'IP ADDRESS', { size: 1.9, color: DARK_INK }) +
    // Door of the memory card, over the whole left side.
    cover(3, 42, lw, h - 50, safety ? SAFETY : '#777B7F', 1.4) +
    box(3 + lw / 2 - 6, 46, 12, 2, { fill: '#2B2E30', r: 0.8 }) +
    label(3 + lw / 2, 62, safety ? 'M580S' : 'M580', {
      size: 5,
      color: '#FFFFFF',
      anchor: 'middle',
      weight: 700,
      max: lw - 6,
    }) +
    label(3 + lw / 2, h - 22, 'SD', { size: 2.6, color: INK, anchor: 'middle', weight: 600 }) +
    vents(7, h - 18, lw - 8, 8, 4) +
    seam(35, 42, 35, h - 6) +
    usb(x + 3.6, 43, 'mini') +
    label(x + 1.6, 46, 'USB', { size: 1.8, color: INK, anchor: 'end' }) +
    socket(51.4, 'SERVICE') +
    socket(70.4, 'DEVICE') +
    socket(86.4, 'NETWORK') +
    (hot
      ? recess(x - 1.2, 104.6, 17.4, 14.4, PIT) +
        part('connector', fiber(x + 1, 108.4, 13, 9), 'HSBY') +
        label(x - 2.6, 112, 'HSBY', { size: 1.9, color: INK, anchor: 'middle', rotate: -90 }) +
        led(x + 1, 122.6, false, 'green', { r: 0.9, name: 'Hsby Diag' }) +
        label(x + 3, 123.3, 'Hsby Diag', { size: 1.8, color: INK })
      : vents(x, 108, 15, 14, 6))
  )
}

const premium: Template = ({ w, h, model, lamps, param }) => {
  const double = param<string>('format', 'single') === 'double'
  const fipio = param('fipio', false)
  const eth = portCount(model, 'ethernet') > 0
  const half = 37
  const leds = ['RUN', 'ERR', 'I/O', 'TER', ...(fipio ? ['FIP'] : [])]
  return (
    housing(0, 0, w, h, '#2C2E30', 2) +
    recess(1.2, 1.2, w - 2.4, 13, '#131618', 1.4) +
    label(w / 2, 4.4, model.name, { size: 2.6, color: INK, anchor: 'middle', weight: 600, max: w - 6 }) +
    lampGrid(double ? 9 : 4, 7.4, leds, lamps, { cols: 3, dx: double ? 21 : 11, dy: 4, size: 2.2 }) +
    // Card slots at the left edge, the two round sockets of the terminal port beside the upper one.
    part('connector', pcmcia(1.6, 16, 12.6, 63), 'A') +
    disc(21.5, 17.8, 0.9, { fill: '#000000', stroke: '#8D9498', sw: 0.4 }) +
    label(23.4, 18.6, 'RESET', { size: 1.9, color: INK }) +
    label(29.6, 24, 'TER', { size: 2.4, color: INK, anchor: 'middle' }) +
    part('serial', miniDin(21.5, 30.6, 6), 'TER') +
    part('serial', miniDin(21.5, 52, 6), 'AUX') +
    label(21.5, 61.8, 'AUX', { size: 2.4, color: INK, anchor: 'middle' }) +
    part('connector', pcmcia(4, 83.4, 12, 55.6), 'B') +
    cover(16.6, 84, 18.8, 53, '#3B3E40', 0.8) +
    screw(22, 86.8, 1.6) +
    screw(22, 134.2, 1.6) +
    (fipio
      ? dsub(21.6, 99, 9, { vertical: true, length: 28, male: true }) + upright(20.4, 113, 'FIPIO', { size: 2.2 })
      : '') +
    (double
      ? seam(half, 15, half, h - 3) +
        cover(half + 2.4, 17, half - 5, h - 31, '#34373A', 0.8) +
        (eth
          ? rj45(half + 18, 55.6, { w: 16, h: 14, link: lamps.link }) +
            label(half + 26, 73, 'ETHERNET', { size: 2, color: INK, anchor: 'middle' })
          : '')
      : '') +
    screw(double ? half / 2 : w / 2, h - 5, 2.2) +
    (double ? screw(half * 1.5, h - 5, 2.2) : '')
  )
}

/** Quantum CPU of one slot with the door taken off: battery and key above the switches and sockets. */
function quantumSingle({ w, h, model, lamps }: Scene) {
  const print = (x: number, y: number, name: string) =>
    mark(x, y, name, lamps, 2.2, 1.6) + label(x + 1.9, y + 0.7, name, { size: 2, color: INK, max: 8.4 })
  return (
    housing(0, 0, w, h, '#3A3C3E', 1.2) +
    recess(1.2, 1.4, w - 3, 60, '#1C1F21', 1) +
    label(3, 7.6, '140', { size: 3, color: INK, weight: 700 }) +
    box(10.4, 4.8, w - 14.4, 3.2, { fill: '#D9DAD6' }) +
    label(3, 13, model.order_code ?? 'CPU', { size: 3, color: INK, weight: 600, max: w - 8 }) +
    box(5.4, 19, 25.6, 38.6, { fill: '#0E1112', r: 0.6, stroke: '#5A5F63', sw: 0.3 }) +
    // The places are those of the lamp figure in the manual.
    ['Ready', 'Run', '', 'Modbus 1', 'Modbus 2', 'Modbus +', 'Mem Prt']
      .map((name, i) => (name ? print(7.6, 23 + i * 5, name) : ''))
      .join('') +
    print(19.6, 33, 'Bat1 Low') +
    print(19.6, 48, 'Error') +
    recess(1.2, 69.6, 35, 46.6, '#2A2C2E', 1) +
    part(
      'battery',
      disc(19.3, 82.6, 9.2, { fill: '#8D9498', stroke: '#000000', sw: 0.3 }) +
        disc(19.3, 82.6, 7.6, { fill: '#C9CBCC', stroke: '#5A5D5F', sw: 0.4 }),
    ) +
    label(19.3, 83.4, 'BATT', { size: 2.2, color: DARK_INK, anchor: 'middle' }) +
    dial(19.6, 104.2, 9, 60, '#8D9498') +
    recess(3, 119, w - 5.4, 121, '#2A2C2E', 1) +
    part(
      'switch',
      each(2, (i) => slide(23 + i * 6, 120.4, 3.6, 8.4, i ? 0.5 : 1)),
    ) +
    each(2, (i) =>
      label(24.8 + i * 6, 131, i ? 'COMM' : 'MEM', { size: 1.6, color: INK, anchor: 'middle', max: 5.4 }),
    ) +
    dsub(16.4, 133.4, 9, { vertical: 'left' }) +
    upright(13.6, 149, 'MODBUS', { size: 2.4 }) +
    dsub(16.4, 168.4, 9, { vertical: 'left' }) +
    upright(13.6, 184, 'MODBUS PLUS', { size: 2.4 }) +
    vents(5, 206, w - 12, 26, 8) +
    screw(12, 243.4, 3)
  )
}

const quantum: Template = (s) => {
  if (!s.param('display', false)) return quantumSingle(s)
  const { w, h, model, lamps, param } = s
  const hot = param('hsby', false)
  const state = lamps.error ? 'ERROR' : lamps.run ? 'RUN' : lamps.stop ? 'STOP' : ''
  const key = (x: number, text: string) => button(x, 82, 12.2, 7.4, '#8D9498', text, '#15181A')
  const turn = (x: number, to: number) =>
    disc(x, 85.7, 3.7, { fill: '#8D9498', stroke: '#000000', sw: 0.25 }) + arrow(x, 86, 1.9, to)
  return (
    housing(0, 0, w, h, '#3A3C3E', 1.2) +
    recess(1, 0.8, w - 2, 52.4, '#1C1F21', 1) +
    label(5, 7.2, '140', { size: 3.2, color: INK, weight: 700 }) +
    box(13, 3.8, w - 19, 3.8, { fill: '#C9B21A' }) +
    label(5, 14.6, model.order_code ?? model.name, { size: 4, color: INK, weight: 700, max: w - 12 }) +
    recess(6.8, 19.6, 67, 25, '#4A4F52', 1) +
    lcd(8.8, 22, 63, 20, [state, model.name], lamps.power, { back: '#A9C48A' }) +
    box(0.8, 54, w - 1.6, 7, { fill: '#54585B', r: 0.6 }) +
    // Battery, restart button and key switch, then the keypad with its two lamps.
    part(
      'battery',
      disc(15, 71, 8, { fill: '#8D9498', stroke: '#000000', sw: 0.3 }) +
        disc(15, 71, 6.6, { fill: '#C9B21A', stroke: '#5A5D5F', sw: 0.4 }) +
        box(9.4, 70, 11.2, 2, { fill: '#5A4F12', r: 0.5 }),
    ) +
    disc(29.6, 65, 1.2, { fill: '#0B0E10', stroke: '#8D9498', sw: 0.3 }) +
    label(32, 66, 'RESTART', { size: 2.2, color: INK }) +
    label(29.6, 74, 'BATT', { size: 2.2, color: INK, anchor: 'middle' }) +
    dial(58, 71.6, 7, lamps.run ? 0 : 50, '#8D9498') +
    disc(58, 71.6, 1.4, { fill: '#15181A' }) +
    key(3.6, 'ESC') +
    turn(24, 0) +
    key(34, 'MOD') +
    turn(55.6, 90) +
    key(64.4, 'ENTER') +
    led(18, 85.7, false, 'red', { r: 0.9 }) +
    led(62, 85.7, false, 'red', { r: 0.9 }) +
    recess(2.6, 92.4, 38, 148, '#2A2C2E', 1) +
    cover(41.4, 92.4, w - 44, 148, '#4A4C4E', 1) +
    each(17, (i) => box(42.4, 98 + i * 8, 2, 3.4, { fill: '#101315', r: 0.3 })) +
    (hot
      ? label(33, 97.4, 'Mem. Extract Rdy', { size: 2, color: INK, anchor: 'end' }) +
        mark(36.4, 96.7, 'Mem. Extract Rdy', lamps, 1.8, 1.8)
      : '') +
    sideways(20, 101, 14.4, 17, 'right', { shell: '#5A5F63' }) +
    upright(38.6, 109.5, 'MODBUS', { size: 2.2 }) +
    usb(21.2, 125.6, 'b') +
    upright(38.6, 131, 'USB', { size: 2.2 }) +
    dsub(22.6, 142, 9, { vertical: 'left' }) +
    upright(38.6, 157.5, 'MODBUS PLUS', { size: 2 }) +
    // The two card slots stand one above the other at the left edge.
    pcmcia(6.6, 121.6, 12, 56) +
    upright(5.4, 149.6, 'PC CARD A', { size: 2.2 }) +
    pcmcia(6.6, 180, 12, 55) +
    upright(5.4, 207.5, 'PC CARD B', { size: 2.2 }) +
    box(20.4, 184, 19, 52, { fill: '#33373A', r: 0.8, stroke: '#8D9498', sw: 0.3 }) +
    screw(23.4, 181, 1.4) +
    label(30.4, 193.6, 'COM', { size: 2.2, color: INK, anchor: 'end' }) +
    mark(34, 192.8, 'COM', lamps, 2.4, 1.8) +
    label(30.4, 205.8, 'STS', { size: 2.2, color: INK, anchor: 'end' }) +
    mark(34, 205, 'STS', lamps, 2.4, 1.8) +
    (hot
      ? group(31, 207.6, fiber(0, 0, 17, 9), 90) + upright(38.2, 220, 'HSBY LINK', { size: 1.9 })
      : sideways(22, 213, 14, 17, 'right', { link: lamps.link }) + upright(38.6, 221.5, 'ETHERNET', { size: 1.9 })) +
    label(w / 2, 245.6, 'MAC@ 00:00:54', { size: 2, color: INK, anchor: 'middle' }) +
    screw(14.6, 245, 2.6) +
    screw(66, 245, 2.6)
  )
}

interface Picture {
  x: number
  y: number
  sw: number
  sh: number
}

/** Place of the picture: true size where it fits, `lift` mm above the middle. */
function picture({ w, h, model }: Scene, ratio: number, lift = 0): Picture {
  const { inches, px_width, px_height } = model.screen ?? {}
  const shape = px_width && px_height ? px_width / px_height : ratio
  const full = ((inches ?? Math.hypot(w, h) / 32) * 25.4) / Math.hypot(shape, 1)
  const sh = Math.min(full, (w * 0.92) / shape, h * 0.86)
  const sw = sh * shape
  return { x: (w - sw) / 2, y: (h - sh) / 2 - lift, sw, sh }
}

const panelColor = (on: Lamps) => (on.error ? 'red' : on.warning || on.stop ? 'orange' : 'green')

/**
 * Front lamp of a panel: green in operation, orange with a warning, red with a fault.
 * Nothing is printed beside it; the manuals call it by this name.
 */
const panelLamp = (x: number, y: number, on: Lamps, r = 1.3) =>
  led(x, y, on.power, panelColor(on), { r, name: 'Status LED' })

/** Edges of a frame that falls towards the picture. */
const bevel = (p: Picture, d: number, fill: string) =>
  box(p.x - d, p.y - d, p.sw + 2 * d, p.sh + 2 * d, { fill, r: 1.4 }) +
  path(
    `M${p.x - d} ${p.y - d}h${p.sw + 2 * d}l${-d} ${d}h${-p.sw}v${p.sh}l${-d} ${d}Z`.replace(/-?\d+\.\d+/g, (v) =>
      Number(v).toFixed(2),
    ),
    { fill: '#000000', opacity: 0.24 },
  ) +
  box(p.x - d, p.y - d, p.sw + 2 * d, p.sh + 2 * d, { stroke: '#000000', sw: 0.3, r: 1.4, opacity: 0.5 })

const glass = (p: Picture, rim: number, on: Lamps, accent?: string) =>
  box(p.x - rim, p.y - rim, p.sw + 2 * rim, p.sh + 2 * rim, { fill: '#101315', r: Math.min(rim, 1.5) }) +
  screen(p.x, p.y, p.sw, p.sh, on.power, { accent })

const KEY = '#D9DBDC'

/** Portrait terminal XBT GK, measured on the size drawing of the manual. */
function xbtKeypad(s: Scene) {
  const { w, h, model, lamps } = s
  const centred = picture(s, 4 / 3)
  const p = { ...centred, y: 74.2 - centred.sh / 2 }
  const print = (cx: number, y: number, text: string, size: number, max: number) =>
    label(cx, y, text, { size, color: DARK_INK, anchor: 'middle', weight: 600, max })
  const key = (x: number, y: number, kw: number, kh: number, text: string) =>
    cover(x, y, kw, kh, KEY, 1.2) + print(x + kw / 2, y + kh / 2 + 1.5, text, 4.2, kw - 2)
  // Every function key has a lamp of its own; the application lights it.
  const dot = (x: number, y: number) => disc(x, y, 1, { fill: LENS, stroke: '#1A1D1F', sw: 0.3 })
  const column = (x: number, y: number, pitch: number, lampX: number, name: string, first: number) =>
    each(5, (i) => key(x, y + i * pitch, 16.6, 11.6, `${name}${first + i}`) + dot(lampX, y + 5.8 + i * pitch))
  const round = ['Esc', 0, 'Clr', -90, 180, 90, 'Shift', '', 'Enter']
  const digits = ['7ABC', '8DEF', '9GHI', '4JKL', '5MNO', '6PQR', '1STU', '2VWX', '3YZ_', '+/-', '0', '.']
  return (
    housing(0, 0, w, h, '#4B4F52', 4) +
    box(3, 3, w - 6, h - 6, { fill: '#5A5F62', r: 2.4 }) +
    label(50.5, 21, model.order_code ?? 'XBT GK', { size: 4.4, color: INK, weight: 600 }) +
    label(169.8, 21, 'Magelis', { size: 4, color: INK, anchor: 'end' }) +
    glass(p, 1.6, lamps) +
    column(24.2, 32, 18.1, 22, 'R', 1) +
    column(179.5, 32, 18.1, 198.3, 'R', 6) +
    panelLamp(32.5, 131, lamps, 1.4) +
    each(4, (i) => key(75.2 + i * 18.95, 127, 13.4, 14.6, `R${21 + i}`) + dot(81.9 + i * 18.95, 144)) +
    column(16.4, 147.6, 19, 12.4, 'F', 1) +
    column(187.2, 147.6, 19, 208, 'F', 6) +
    // System keys, without one in the middle of the last row, and the pointer with its two buttons.
    round
      .map((sign, i) => {
        const cx = 61 + (i % 3) * 19.1
        const cy = 160.5 + Math.floor(i / 3) * 19.1
        if (sign === '') return ''
        return (
          disc(cx, cy, 6.8, { fill: KEY, stroke: '#1A1D1F', sw: 0.3 }) +
          (typeof sign === 'number' ? arrow(cx, cy + 0.3, 2.8, sign, DARK_INK) : print(cx, cy + 1.2, sign, 3.4, 11.4))
        )
      })
      .join('') +
    disc(80.1, 226.1, 14.2, { fill: '#3A3D40', stroke: '#1A1D1F', sw: 0.4 }) +
    box(44.6, 215, 71, 22.2, { fill: '#3A3D40', r: 8, stroke: '#1A1D1F', sw: 0.4 }) +
    box(50.6, 217.6, 17, 17, { fill: KEY, r: 3, stroke: '#1A1D1F', sw: 0.3 }) +
    box(92.6, 217.6, 17, 17, { fill: KEY, r: 3, stroke: '#1A1D1F', sw: 0.3 }) +
    disc(80.1, 226.1, 10.4, { fill: '#5A5F62', stroke: '#1A1D1F', sw: 0.4 }) +
    disc(80.1, 226.1, 5.2, { fill: '#26292B', stroke: '#8A8F93', sw: 0.4 }) +
    digits
      .map((text, i) => {
        const x = 123.4 + (i % 3) * 19.05
        const y = 157 + Math.floor(i / 3) * 22.2
        const main = /^\d/.test(text) ? text.charAt(0) : text
        const more = text.slice(main.length)
        return (
          cover(x, y, 16.2, 12, KEY, 1.2) +
          print(x + 8.1, y + (more ? 6 : 7.6), main, 4.6, 14) +
          print(x + 8.1, y + 10, more, 2.8, 14)
        )
      })
      .join('')
  )
}

/**
 * Places of the front lamp by the rounded width of the panel, read on the size
 * drawings and front views of the manuals.
 */
const XBT_LAMP: Record<number, [number, number]> = { 168: [20.3, 121.9], 271: [254.8, 105.7], 395: [376.6, 147] }
const GTO_LAMP: Record<number, [number, number]> = {
  132: [27.6, 91.9],
  170: [24.1, 122.5],
  218: [34.2, 159.3],
  273: [49, 198],
  315: [50.2, 227.6],
}

/** Flat front with a strip down the left and the right edge and the print above the picture. */
function stripFront({ w, h, model, lamps }: Scene, p: Picture, body: string, face: string, name: string) {
  const size = Math.min(5, p.y * 0.2)
  return (
    housing(0, 0, w, h, body, 1) +
    box(3, 1.2, w - 6, h - 2.4, { fill: face, r: 0.6, stroke: '#1A1D1F', sw: 0.3 }) +
    label(p.x, p.y - 5, model.order_code ?? name, { size, color: INK, weight: 600 }) +
    glass(p, 1.5, lamps)
  )
}

const xbt: Template = (s) => {
  if (s.param<string>('keys', 'none') === 'keypad') return xbtKeypad(s)
  const { w, h, lamps } = s
  const p = picture(s, 4 / 3)
  const [x, y] = XBT_LAMP[Math.round(w)] ?? [p.x, (p.y + p.sh + h) / 2]
  return (
    stripFront(s, p, '#4B4F52', '#5A5F62', 'XBT GT') +
    label(p.x + p.sw, p.y - 5, 'Magelis', { size: Math.min(4.6, p.y * 0.18), color: INK, anchor: 'end' }) +
    panelLamp(x, y, lamps, Math.max(1.2, h * 0.007))
  )
}

const gto: Template = (s) => {
  const { w, h, lamps, param } = s
  const keys = param<number>('function_keys', 0)
  const centred = picture(s, 5 / 3)
  // The small panel has its keys at the right, so the picture stands 9 mm left of the middle.
  const p = keys === 6 ? { ...centred, x: centred.x - 9 } : centred
  const [x, y] = GTO_LAMP[Math.round(w)] ?? [p.x, (p.y + p.sh + h) / 2]
  const key = (cx: number, cy: number, i: number) =>
    cover(cx - 5, cy - 3.9, 10, 7.8, '#A3A9AD', 1) +
    disc(cx, cy, 2.9, { fill: '#B9BEC1', stroke: '#5A5F62', sw: 0.3 }) +
    label(cx, cy + 0.9, `F${i + 1}`, { size: 2.6, color: DARK_INK, anchor: 'middle', weight: 600 })
  const field = (fx: number, fy: number, fw: number, fh: number) =>
    box(fx, fy, fw, fh, { fill: '#33363A', r: Math.min(fw, fh) / 2, stroke: '#1A1D1F', sw: 0.3 })
  return (
    stripFront(s, p, '#33363A', '#43474B', 'GTO') +
    (keys === 6 ? field(100, 19.7, 20.6, 67.8) + each(6, (i) => key(110, 29.2 + i * 9.5, i)) : '') +
    (keys === 8 ? field(42.9, 137.7, 132.9, 23.8) + each(8, (i) => key(56.7 + i * 15.05, 150.2, i)) : '') +
    panelLamp(x, y, lamps, 1.3)
  )
}

/** Hinged cover over the two USB sockets on the front of the large panels. */
const usbCap = (x: number, y: number, w: number, h: number) =>
  cover(x, y, w, h, '#2B2E30', 1.4) +
  (w > h
    ? label(x + w / 2, y + h / 2 + 1.2, 'USB', { size: 3.4, color: INK, anchor: 'middle' }) +
      box(x + w - 6, y + h / 2 - 2, 2, 4, { fill: '#6B7074', r: 0.6 })
    : upright(x + w / 2 + 1.2, y + h / 2, 'USB', { size: 3.4 }) +
      box(x + w / 2 - 2, y + h - 6, 4, 2, { fill: '#6B7074', r: 0.6 }))

/** Small window of the brightness sensor. */
const sensor = (x: number, y: number) => disc(x, y, 1.4, { fill: '#0B0D0E', stroke: '#6B7074', sw: 0.4 })

const gtu: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const metal = param<string>('shape', 'wide') === '4:3'
  const large = (model.screen?.inches ?? 0) >= 15
  const name = model.order_code ?? 'GTU'
  if (metal) {
    // The picture stands left of the middle, the cover of the USB sockets at its right.
    const centred = picture(s, 4 / 3)
    const p = { ...centred, x: 198.5 - centred.sw / 2, y: 147.5 - centred.sh / 2 }
    return (
      housing(0, 0, w, h, '#A4A8AB', 4) +
      box(4, 4, w - 8, h - 8, { fill: '#8C9093', r: 2.4 }) +
      bevel(p, 8, '#6E7275') +
      glass(p, 3, lamps, '#2E6B4A') +
      panelLamp(45, 287, lamps, 1.8) +
      label(51, 288.7, name, { size: 5, color: DARK_INK, weight: 600 }) +
      sensor(372, 34) +
      usbCap(367, 126, 13, 65)
    )
  }
  const p = large ? { ...picture(s, 16 / 9), y: 35 } : picture(s, 16 / 10)
  const m = Math.min(w, h) * 0.034
  const lampX = large ? 33.5 : p.x + 0.5
  const lampY = large ? 253 : h - 10.8
  return (
    housing(0, 0, w, h, '#4A4E52', 3) +
    box(m, m, w - 2 * m, h - 2 * m, { fill: '#1D2022', r: 2 }) +
    box(m, m, w - 2 * m, h - 2 * m, { stroke: '#6E7377', sw: 0.35, r: 2 }) +
    screen(p.x, p.y, p.sw, p.sh, lamps.power, { accent: '#2E6B4A' }) +
    box(p.x, p.y, p.sw, p.sh, { stroke: '#000000', sw: 0.6 }) +
    panelLamp(lampX, lampY, lamps, 1.4) +
    label(lampX + 4, lampY + 1.4, name, { size: Math.min(4.6, h * 0.024), color: DIM, weight: 600 }) +
    (large ? sensor(400, 37) + seam(m, 265, w - m, 265) + usbCap(17.6, 268.4, 65.4, 13.6) : '')
  )
}

/** The front is bare steel: the status lamp sits on the box module behind the panel. */
const gtux: Template = (s) => {
  const { w, h, model, lamps } = s
  const p = picture(s, 16 / 9)
  return (
    housing(0, 0, w, h, '#8C9296', 6) +
    box(2.5, 2.5, w - 5, h - 5, { fill: '#AEB4B7', r: 4.4, stroke: '#6B7074', sw: 0.3 }) +
    glass(p, 2.2, lamps, '#2A3238') +
    label(p.x, (p.y + p.sh + 2.2 + h) / 2 + 1.3, model.order_code ?? 'GTUX', {
      size: 3.8,
      color: DARK_INK,
      weight: 600,
    })
  )
}

/** Lamp bars at the upper left: middle, height and length by the rounded width of the panel. */
const ST6_LAMP: Record<number, [number, number, number]> = {
  135: [33, 17, 6.6],
  208: [56.7, 18.8, 22],
  273: [53.5, 25, 21.6],
  313: [55.3, 18.2, 21],
  412: [56.4, 17.9, 12.8],
}
const STM6_LAMP: Record<number, [number, number, number]> = { 140: [36.6, 11.2, 5.4], 201: [51, 13.8, 14.4] }

/** ST6 and STM6 share one flat face without keys. `chin` is the sloping edge at the foot. */
function flatPanel(
  s: Scene,
  o: { frame: string; r: number; name: string; chin: number; bars: Record<number, [number, number, number]> },
) {
  const { w, h, lamps } = s
  const small = (s.model.screen?.inches ?? 0) < 9
  const p = picture(s, small ? 5 / 3 : 16 / 10)
  const [x, y, length] = o.bars[Math.round(w)] ?? [w * 0.26, p.y / 2, w * 0.07]
  const foot = p.y + p.sh + 1.2
  return (
    housing(0, 0, w, h, o.frame, o.r) +
    box(1.7, 1.7, w - 3.4, h - 1.7 - o.chin, { fill: '#26292B', r: o.r - 1, stroke: '#0E1011', sw: 0.3 }) +
    glass(p, 1.2, lamps, '#2E6B4A') +
    label(w / 2, foot + (h - o.chin - foot) / 2 + 1.1, o.name, { size: 3.2, color: '#8D9498', anchor: 'middle' }) +
    led(x, y, lamps.power, panelColor(lamps), { w: length, h: 1.2, name: 'Status LED' })
  )
}

const st6: Template = (s) =>
  flatPanel(s, { frame: '#303336', r: 5, name: 'Harmony ST6', chin: s.w < 150 ? 6 : 10, bars: ST6_LAMP })

const stm6: Template = (s) => flatPanel(s, { frame: '#6B7074', r: 4, name: 'Harmony STM6', chin: 1.7, bars: STM6_LAMP })

const p6: Template = (s) => {
  const { w, h, lamps } = s
  const p = picture(s, 16 / 9)
  const foot = p.y + p.sh
  const at = (part: number) => (w * part).toFixed(2)
  // The dark screen of the kit has its own reflection.
  const shine = lamps.power
    ? path(`M${at(0.62)} 1.6H${at(0.86)}L${at(0.52)} ${h - 1.6}H${at(0.28)}Z`, { fill: '#FFFFFF', opacity: 0.035 })
    : ''
  return (
    housing(0, 0, w, h, '#9A9EA1', 4) +
    box(1.5, 1.5, w - 3, h - 3, { fill: '#0F1113', r: 3 }) +
    screen(p.x, p.y, p.sw, p.sh, lamps.power, { accent: '#3A4A55' }) +
    shine +
    panelLamp(w * 0.08, foot + (h - foot) * 0.5, lamps, 1.2)
  )
}

export const schneider: Record<string, Template> = {
  'schneider-zelio': zelio,
  'schneider-twido': twido,
  'schneider-m200': m200,
  'schneider-m221': m221,
  'schneider-m241': m241,
  'schneider-m251': m251,
  'schneider-m262': m262,
  'schneider-m340': m340,
  'schneider-m580': m580,
  'schneider-premium': premium,
  'schneider-quantum': quantum,
  'schneider-magelis-xbt': xbt,
  'schneider-harmony-gto': gto,
  'schneider-harmony-gtu': gtu,
  'schneider-harmony-gtux': gtux,
  'schneider-harmony-st6': st6,
  'schneider-harmony-stm6': stm6,
  'schneider-harmony-p6': p6,
}
