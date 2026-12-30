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

const MODICON = '#3C3F42'
const BLOCK = '#26292B'
const PIT = '#1F2224'
const INK = '#E6E8E9'
const DIM = '#A9AEB1'
const DARK_INK = '#2B2D2F'
const GREEN = '#3DCD58'
const SAFETY = '#C2202B'
const LENS = '#6B7074'
/** These controllers flash RUN in stop; a half-lit lens stands for that. */
const FLASHING = '#2F9A58'

const lamp = (name: string, on: Lamps): ReturnType<typeof statusLed> => {
  // Shows the network speed, which is not read.
  if (name === 'ETH 100') return [name, false, 'red']
  if (name === 'Ready') return [name, on.power && !on.error, 'green']
  if (name === 'Error A') return [name, on.error, 'red']
  return statusLed(name, on)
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
      const [text, lit, tint] = lamp(name, on)
      const cx = x + (i % o.cols) * o.dx
      const cy = y + Math.floor(i / o.cols) * o.dy
      return (
        led(cx, cy, lit, tint, { w: 1.7, h: 1.7, off: name === 'RUN' && on.stop ? FLASHING : LENS }) +
        label(cx + 1.7, cy + size * 0.35, text, { size, color, max: o.dx - 3.6 })
      )
    })
    .join('')

/** One row of input or output lamps with their numbers. */
const ioRow = (x: number, y: number, count: number, name: 'I' | 'IN' | 'Q' | 'OUT', pitch = 4, color = INK) =>
  label(x - 1.8, y + 0.7, name, { size: 2, color, anchor: 'end', weight: 600 }) +
  each(
    count,
    (i) =>
      led(x + i * pitch, y, false, 'green', { w: 1.4, h: 1.4, off: LENS, io: [name[0] === 'I' ? 'in' : 'out', i] }) +
      label(x + i * pitch, y - 1.4, String(i), { size: 1.5, color, anchor: 'middle', max: pitch - 0.6 }),
  )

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

/** Removable screw terminal block with a pull-out lug at both ends. */
function plugBlock(
  x: number,
  y: number,
  w: number,
  o: { height?: number; pitch?: number; type?: 'screw' | 'push' } = {},
) {
  const { height = 11, pitch = 5.08, type = 'screw' } = o
  const count = Math.max(2, Math.floor((w - 5) / pitch))
  const row = count * pitch
  return (
    box(x, y + 1, w, height - 2, { fill: BLOCK, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    box(x + 0.4, y + 1.4, 1.4, height - 2.8, { fill: '#5A5F63', r: 0.4 }) +
    box(x + w - 1.8, y + 1.4, 1.4, height - 2.8, { fill: '#5A5F63', r: 0.4 }) +
    terminals(x + (w - row) / 2, y, count, { pitch, height, type, color: BLOCK })
  )
}

/** Card slot, USB port and run/stop switch that sit behind one small door. */
function service(x: number, y: number, on: Lamps, wide = false) {
  const w = wide ? 34 : 18
  const h = wide ? 22 : 30
  const ux = x + 2.4
  const uy = y + (wide ? 13 : 11.4)
  const sx = wide ? x + 19 : ux
  const sy = wide ? uy + 0.4 : y + 21
  return (
    recess(x, y, w, h, PIT, 1) +
    label(ux, y + 3.4, 'SD', { size: 1.9, color: INK }) +
    cardSlot(ux, y + 4.2, { w: wide ? 26 : 13.4, h: 2.8 }) +
    usb(ux, uy, 'mini') +
    label(wide ? ux : ux + 8.6, wide ? uy + 6.6 : uy + 2.8, 'USB', { size: 1.8, color: INK, max: wide ? 8 : 4.6 }) +
    slider(sx, sy, 9, 3.2, on.run ? 0 : 1) +
    label(sx, sy + 5.6, 'RUN/STOP', { size: 1.7, color: INK, max: 11 }) +
    box(x + 0.5, y + 0.5, w - 1, h - 1, { fill: '#FFFFFF', r: 0.8, opacity: 0.05 }) +
    box(x + w / 2 - 3, y + h - 1.1, 6, 1.1, { fill: '#5A5F63', r: 0.4 })
  )
}

/** Empty cartridge bay: flat cover with a grip. */
const cartridge = (x: number, y: number, w: number, h: number, no: number) =>
  cover(x, y, w, h, '#4B4F53', 1.2) +
  box(x + 2.5, y + 2.5, w - 5, 5, { fill: '#5C6165', r: 0.6 }) +
  label(x + w / 2, y + 6.1, String(no), { size: 2.8, color: INK, anchor: 'middle', weight: 600 }) +
  vents(x + w * 0.28, y + h - 8, w * 0.44, 5, 3)

/** Series name with the green bar of the Modicon range and the reference below it. */
const nameplate = (x: number, y: number, series: string, reference: string, max: number, size = 5) =>
  box(x, y - size * 0.76, 1.1, size * 0.8, { fill: GREEN }) +
  label(x + 2.6, y, series, { size, color: INK, weight: 700, max: max - 2.6 }) +
  label(x, y + size * 0.86, reference, { size: size * 0.52, color: DIM, max })

const busTab = (x: number, y: number, h = 14) => box(x, y, 1.5, h, { fill: '#5A5F63', stroke: '#000000', sw: 0.2 })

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
const pcmcia = (x: number, y: number, w: number, h: number, name: string) =>
  box(x, y, w, h, { fill: '#0C0F11', r: 0.6, stroke: '#7E858A', sw: 0.4 }) +
  box(x + w * 0.24, y + 2, w * 0.52, h - 4, { fill: '#4C5155', r: 0.4 }) +
  box(x + w * 0.24, y + h * 0.42, w * 0.52, h * 0.16, { fill: '#6D7378' }) +
  label(x + w / 2, y - 1.2, name, { size: 2.1, color: INK, anchor: 'middle' })

/** Optical socket with two fibres. */
const fiber = (x: number, y: number, w = 14, h = 12) =>
  box(x, y, w, h, { fill: '#8D9498', r: 0.6, stroke: '#000000', sw: 0.25 }) +
  box(x + 1.2, y + 1.6, w - 2.4, h - 3.2, { fill: '#15181A', r: 0.4 }) +
  each(2, (i) => disc(x + w * (0.32 + i * 0.36), y + h / 2, h * 0.17, { fill: '#0B0E10', stroke: '#6FB7E8', sw: 0.7 }))

const zelio: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io', 10)
  const di = model.digital_inputs ?? Math.round(io * 0.6)
  const wide = w > 100
  const strip = h * 0.18
  const inputs = [...(wide ? '123456789ABCDEFG' : '1234BCDE')].slice(0, di).map((c) => `I${c}`)
  const upper = [...(model.supply?.includes('AC') ? ['L', 'N'] : ['+', '−']), ...inputs]
  const upPitch = Math.min(6.4, (w - 8) / upper.length)
  const dq = Math.min(io - di, 10)
  const outPitch = (w - 8) / dq
  const lx = wide ? 13 : 7
  const ly = strip + 5.4
  const lw = 43
  const keysY = ly + 32.6
  const state = lamps.error ? 'ERROR' : lamps.run ? 'RUN' : lamps.stop ? 'STOP' : ''
  const right = lx + lw + 4.6
  const keyW = wide ? 13 : 11
  return (
    railClip(w * 0.18, -1.6, 7) +
    railClip(w * 0.72, -1.6, 7) +
    housing(0, 0, w, h, '#D9DAD6', 2) +
    terminals((w - upper.length * upPitch) / 2, 2.4, upper.length, {
      pitch: upPitch,
      height: 8.6,
      color: '#BFC1BC',
      names: upper,
      nameSide: 'bottom',
      nameColor: DARK_INK,
    }) +
    box(3, strip, w - 6, h - 2 * strip, { fill: '#4B5054', r: 2, stroke: '#0B0F12', sw: 0.3 }) +
    box(4, strip + 1, w - 8, 1, { fill: '#FFFFFF', r: 0.5, opacity: 0.14 }) +
    label(lx - 0.6, strip + 3.7, 'Zelio Logic', { size: 2.4, color: INK, weight: 600 }) +
    label(w - 6, strip + 3.7, model.order_code ?? '', { size: 2.1, color: DIM, anchor: 'end', max: 24 }) +
    lcd(
      lx,
      ly + 1.6,
      lw,
      24.6,
      [inputs.map((n) => n.slice(1)).join(''), state, '', '123456789A'.slice(0, dq)],
      lamps.power,
      { back: '#B4C78C' },
    ) +
    each(4, (i) => {
      const kx = lx + i * (lw / 4)
      return (
        button(kx + 0.8, keysY, lw / 4 - 1.6, 7, '#8C9296') +
        arrow(kx + lw / 8, keysY + 3.7, 1.5, [-90, 0, 180, 90][i]!, '#F2F4F5') +
        label(kx + lw / 8, keysY + 10.4, `Z${i + 1}`, { size: 1.9, color: INK, anchor: 'middle' })
      )
    }) +
    button(right, ly + 1, keyW, 9.4, '#2FA84A', 'Menu/OK', '#FFFFFF') +
    button(right, ly + 15, keyW, 7.4, '#ECEDEB', 'Shift', DARK_INK) +
    cover(right, keysY - 4.6, keyW, 15, '#C9CBC6', 0.8) +
    box(right + 2.4, keysY - 1.8, keyW - 4.8, 9.4, { fill: '#8C9296', r: 0.5 }) +
    (wide
      ? box(right + keyW + 6, ly + 1, w - right - keyW - 13, 42, { fill: '#575D61', r: 1.2 }) +
        each(7, (i) => line(right + keyW + 10, ly + 7 + i * 5, w - 11, ly + 7 + i * 5, '#000000', 0.5, 0.25))
      : '') +
    each(
      dq,
      (i) =>
        terminals(4 + i * outPitch + (outPitch - 10) / 2, h - 11, 2, { pitch: 5, height: 8.6, color: '#BFC1BC' }) +
        label(4 + (i + 0.5) * outPitch, h - 12.2, `Q${i === 9 ? 'A' : i + 1}`, { size: 2.1, anchor: 'middle' }),
    ) +
    (param<string>('body', 'compact') === 'modular' ? cover(w - 3.4, h * 0.36, 3, h * 0.28, '#A9ABA6', 0.5) : '')
  )
}

const CREAM = '#D6D5CC'

/** Lid of a Twido base, opened: potentiometers and the round serial ports behind it. */
const twidoPort = (cx: number, cy: number, name: string, r = 5.2) =>
  miniDin(cx, cy, r) + label(cx, cy + r + 2.6, name, { size: 1.8, anchor: 'middle', color: INK })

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
  const slot = rw / blocks
  return (
    housing(0, 0, w, h, CREAM, 1.5) +
    label(2.6, 6, 'Twido', { size: 3.6, weight: 700, color: DARK_INK, max: left - 4 }) +
    recess(1.8, 8.4, left - 2, h - 11, '#4B5054', 0.8) +
    dial(6, 13.4, 2.1, -50, '#F2F1EA') +
    box(10.4, 11.4, 6, 4, { fill: '#E3E2DA', r: 0.4, stroke: '#000000', sw: 0.2 }) +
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
          top,
          terminals(0, 0, 13, { pitch: long / 13, height: slot - 1.2, color: '#3A3E41' }),
          90,
        )
      const cx = x + slot / 2
      return (
        box(cx - 4.4, top, 8.8, long, { fill: '#B9BCBE', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        box(cx - 3.2, top + 5, 6.4, long - 10, { fill: '#1A1D1F', r: 0.3 }) +
        each(26, (i) =>
          box(cx - 1.9 + (i % 2) * 2.7, top + 7 + Math.floor(i / 2) * ((long - 15) / 12), 1.1, 1.1, {
            fill: '#C9A24A',
          }),
        ) +
        each(2, (i) => box(cx - 2.6, top + 0.8 + i * (long - 4.2), 5.2, 2.6, { fill: '#5A5F63', r: 0.5 }))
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
    each(io > 16 ? 2 : 1, (i) =>
      dial(3 + lid / 2 + (io > 16 ? i * 8 - 4 : 0), py + 20.4, 2.4, i ? 40 : -50, '#F2F1EA'),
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

const m200: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const dq = io - di
  const eth = portCount(model, 'ethernet') > 0
  const bars = Math.floor((w - 12) / 5.08)
  const x0 = (w - bars * 5.08) / 2
  const px = 28
  const pw = w - px - 5
  const pitch = Math.min(4, (pw - 13) / di)
  const names = (up: boolean, i: number) =>
    i < 2 ? (up ? ['C', 'C'] : ['+', '−'])[i]! : i - 2 < (up ? di : dq) ? String(i - 2) : ''
  const door = (y: number, up: boolean) =>
    cover(1.4, y, w - 2.8, 15.4, '#5A5F63', 1) +
    each(bars, (i) => box(x0 + i * 5.08 + 1, up ? y + 1.6 : y + 9.2, 3.1, 4.6, { fill: '#202325', r: 0.6 })) +
    box(4, up ? y + 8.6 : y + 2.6, w - 8, 4.6, { fill: '#C9CCCD', r: 0.4 }) +
    each(bars, (i) =>
      label(x0 + (i + 0.5) * 5.08, up ? y + 11.8 : y + 5.8, names(up, i), {
        size: 2,
        color: DARK_INK,
        anchor: 'middle',
        max: 4.4,
      }),
    )
  const bays = w > 160 ? 2 : 1
  const bay = Math.min(42, (w - px - 33) / bays - 1)
  return (
    railClip(w * 0.3, -1.6, 7) +
    housing(0, 0, w, h, '#4A4E51', 2.4) +
    door(1.4, true) +
    door(h - 16.8, false) +
    recess(4, 19.4, 20, eth ? 51.4 : 40, PIT, 1) +
    usb(6, 23.4, 'mini') +
    label(15, 26.3, 'USB', { size: 1.9, color: INK }) +
    slider(6, 30.6, 8, 3.2, lamps.run ? 0 : 1) +
    label(15, 33, 'R / S', { size: 1.9, color: INK }) +
    label(6, 40, 'SL', { size: 1.9, color: INK }) +
    rj45(6, 41, { shell: '#4C5155' }) +
    (eth ? label(6, 56.4, 'ETH', { size: 1.9, color: INK }) + rj45(6, 57.4, { link: lamps.link }) : '') +
    box(px, 19.4, pw, 27, { fill: '#C9CCCD', r: 1, stroke: '#0B0F12', sw: 0.25 }) +
    lampGrid(px + 4, 23.4, ['PWR', 'RUN', 'ERR', 'SL', ...(eth ? ['ETH'] : [])], lamps, {
      cols: 5,
      dx: Math.min(13, (pw - 4) / 5),
      dy: 4,
      size: 2.1,
      color: DARK_INK,
    }) +
    seam(px + 2, 27.4, px + pw - 2, 27.4) +
    ioRow(px + 9, 33.6, di, 'IN', pitch, DARK_INK) +
    ioRow(px + 9, 41.6, dq, 'OUT', pitch, DARK_INK) +
    label(px, 56, 'M200', { size: 5, color: INK, weight: 700 }) +
    label(px, 61, 'Easy Modicon', { size: 2.6, color: DIM }) +
    label(px, 69, model.name, { size: 2.7, color: INK, max: 26 }) +
    each(bays, (i) => {
      const x = w - 5 - (bays - i) * (bay + 1.4) + 1.4
      return cover(x, 49.6, bay, 20.6, '#565B5F', 1.2) + vents(x + bay * 0.2, 60.6, bay * 0.6, 6.4, 4)
    })
  )
}

function m221Book({ w, h, model, lamps, param }: Scene) {
  const half = param('io', 16) / 2
  const he10 = param<string>('terminals', 'screw') === 'he10'
  const eth = portCount(model, 'ethernet') > 0
  const names = eth
    ? ['PWR', 'RUN', 'ERR', 'SD', 'BAT', 'SL', 'ACT', 'LINK']
    : ['PWR', 'RUN', 'ERR', 'SD', 'BAT', 'SL1', 'SL2']
  const top = 36
  const pitch = Math.min(3.6, 34 / half)
  const column = (x: number, name: string) =>
    label(x + 5, top + 3, name, { size: 2.2, color: INK, anchor: 'middle', weight: 600 }) +
    (he10
      ? box(x - 0.4, top + 4.4, 10.8, 34, { fill: '#B9BCBE', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        box(x + 1.4, top + 7, 7.2, 28.8, { fill: '#1A1D1F', r: 0.3 }) +
        each(20, (i) =>
          box(x + 3 + (i % 2) * 2.8, top + 8.2 + Math.floor(i / 2) * 2.7, 1.1, 1.1, { fill: '#C9A24A' }),
        ) +
        each(2, (i) => box(x + 2.4, top + 3.6 + i * 33.4, 5.2, 2.2, { fill: '#5A5F63', r: 0.5 }))
      : group(x + 10.6, top + 4.4, terminals(0, 0, 9, { pitch: 3.81, height: 11, color: BLOCK }), 90))
  return (
    railClip(12, -1.6, 7) +
    housing(0, 0, w, h, MODICON, 2) +
    service(3, 3, lamps) +
    recess(23, 3, w - 26, 23, PIT) +
    lampGrid(26, 6.6, names, lamps, { cols: 4, dx: 10.4, dy: 4.2, size: 1.8 }) +
    ioRow(30, 16.6, half, 'I', pitch) +
    ioRow(30, 22.6, half, 'Q', pitch) +
    nameplate(24, 32.4, 'M221', '', 24, 4.6) +
    label(w - 3.4, 32.4, model.name, { size: 2.4, color: DIM, anchor: 'end', max: 22 }) +
    column(9, 'IN') +
    column(w - 20, 'OUT') +
    box(w / 2 - 9.4, top + 4.4, 18.8, 34, { fill: '#4B4F53', r: 0.8 }) +
    each(7, (i) => line(w / 2 - 7, top + 9 + i * 4.2, w / 2 + 7, top + 9 + i * 4.2, '#000000', 0.5, 0.3)) +
    each(2, (i) => {
      const net = eth && i === 1
      return (
        rj45(4 + i * 16.5, h - 10.6, { h: 9.6, link: net && lamps.link, shell: net ? undefined : '#4C5155' }) +
        label(4 + i * 16.5, h - 11.6, net ? 'ETH' : `SL${i + 1}`, { size: 1.8, color: INK })
      )
    }) +
    terminals(w - 20, h - 10.6, 3, { pitch: 5.4, height: 9, type: 'plug', color: BLOCK }) +
    label(w - 20, h - 11.6, '24 V DC', { size: 1.8, color: INK }) +
    busTab(w - 1.5, 40)
  )
}

const m221: Template = (s) => {
  if (s.param<string>('body', 'compact') === 'book') return m221Book(s)
  const { w, h, model, lamps, param } = s
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const eth = portCount(model, 'ethernet') > 0
  const carts = param('cartridges', 1)
  const px = 25
  const pw = w - px - 4
  const names = ['PWR', 'RUN', 'ERR', 'SD', 'BAT', ...(eth ? ['SL', 'ACT', 'LINK'] : ['SL1', 'SL2'])]
  const cols = w > 140 ? 8 : 4
  const pitch = Math.min(4, (pw - 14) / di)
  const cartX = w - 4 - carts * 34.6
  const textX = 38
  return (
    railClip(w * 0.25, -1.6, 7) +
    housing(0, 0, w, h, MODICON, 2) +
    plugBlock(4, 2, w - 8) +
    plugBlock(4, h - 13, w * 0.3 - 1) +
    plugBlock(4 + w * 0.3, h - 13, w * 0.7 - 8) +
    seam(1, 15.4, w - 1, 15.4) +
    seam(1, h - 15.4, w - 1, h - 15.4) +
    service(4, 18.4, lamps) +
    recess(px, 18.4, pw, 25.4, PIT) +
    lampGrid(px + 4, 22, names, lamps, { cols, dx: (pw - 4) / cols, dy: 4.4 }) +
    ioRow(px + 10, w > 140 ? 31 : 33, di, 'IN', pitch) +
    ioRow(px + 10, w > 140 ? 39 : 40, io - di, 'OUT', pitch) +
    label(4, 55.6, 'SL1', { size: 2, color: INK }) +
    rj45(4, 56.8, { shell: '#4C5155' }) +
    label(20, 55.6, eth ? 'ETH' : 'SL2', { size: 2, color: INK }) +
    rj45(20, 56.8, eth ? { link: lamps.link } : { shell: '#4C5155' }) +
    nameplate(textX, 56.6, 'M221', model.name, cartX - textX - 2) +
    label(textX, 67.6, 'Modicon', { size: 2.4, color: DIM, max: cartX - textX - 2 }) +
    each(carts, (i) => cartridge(cartX + i * 34.6 + 0.8, 47, 33, 24, i + 1)) +
    busTab(w - 1.5, 38)
  )
}

const m241: Template = ({ w, h, model, lamps, param }) => {
  const io = param('io', 24)
  const di = inputsOf(model, io)
  const eth = portCount(model, 'ethernet') > 0
  const can = portCount(model, 'can') > 0
  const carts = param('cartridges', 1)
  const names = ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'BAT', 'SL1', 'SL2', 'TM4']
  if (eth) names.push('ETH')
  if (can) names.push('CAN R', 'CAN E')
  const cartX = w - 4 - carts * 36
  return (
    railClip(w * 0.2, -1.6, 7) +
    railClip(w * 0.75, -1.6, 7) +
    housing(0, 0, w, h, MODICON, 2) +
    plugBlock(24, 2, (w - 29) / 2) +
    plugBlock(25 + (w - 29) / 2, 2, (w - 29) / 2) +
    cover(4, 2, 18, 12, '#4B4F53', 1) +
    label(13, 9.2, 'BAT', { size: 2.4, color: INK, anchor: 'middle' }) +
    box(1, 15.6, w - 2, 7, { fill: PIT }) +
    ioRow(31, 20, di, 'IN') +
    service(4, 25, lamps) +
    recess(25, 25, 44, 25, PIT) +
    lampGrid(28.4, 29.2, names, lamps, { cols: 3, dx: 14, dy: 5.4, size: 2.1 }) +
    nameplate(73, 33, 'M241', model.name, cartX - 76, 6) +
    label(73, 44.4, 'Modicon', { size: 2.8, color: DIM, max: cartX - 76 }) +
    label(25, 53.6, 'SL1', { size: 2, color: INK }) +
    rj45(25, 54.6, { shell: '#4C5155', h: 11.6 }) +
    (eth ? label(42, 53.6, 'ETH', { size: 2, color: INK }) + rj45(42, 54.6, { link: lamps.link, h: 11.6 }) : '') +
    (can
      ? terminals(60, 55.6, 5, { pitch: 4.4, height: 10.4, type: 'plug', color: '#3E6B47' }) +
        label(60, 53.6, 'CAN', { size: 2, color: INK }) +
        slider(84.6, 57, 3, 7, 1) +
        label(86.1, 53.6, 'TER', { size: 1.7, color: INK, anchor: 'middle' })
      : box(60, 54.6, 27, 11.6, { fill: '#46494C', r: 0.8 })) +
    each(carts, (i) => cartridge(cartX + i * 36 + 1, 25, 34, 41.4, i + 1)) +
    box(1, h - 22.4, w - 2, 7, { fill: PIT }) +
    ioRow(31, h - 18, io - di, 'OUT') +
    plugBlock(4, h - 13.4, 21) +
    plugBlock(27, h - 13.4, 21) +
    plugBlock(50, h - 13.4, w - 55) +
    label(4, h - 17.2, 'SL2', { size: 2, color: INK }) +
    busTab(0, 34, 20) +
    busTab(w - 1.5, 34, 20)
  )
}

const m251: Template = ({ w, h, model, lamps, param }) => {
  const can = param<string>('second', 'ethernet') === 'canopen'
  const names = ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'BAT', 'SL', 'ETH.1', ...(can ? ['CAN R', 'CAN E'] : ['ETH.2'])]
  const socket = (x: number, y: number, name: string, serial = false) =>
    label(x, y - 1.1, name, { size: 2, color: INK, max: 24 }) +
    rj45(x, y, { h: 11.4, link: !serial && lamps.link, shell: serial ? '#4C5155' : undefined })
  return (
    railClip(w / 2 - 4, -1.6) +
    housing(0, 0, w, h, MODICON, 2) +
    box(1, 1, w - 2, 6, { fill: '#4B4F53', r: 1 }) +
    box(3, 2.4, 1, 3.2, { fill: GREEN }) +
    label(5.4, 5.4, 'M251', { size: 3.6, color: INK, weight: 700 }) +
    label(w - 3, 5.2, model.name, { size: 2.3, color: DIM, anchor: 'end', max: 24 }) +
    service(3, 9, lamps) +
    recess(23, 9, w - 26, 30, PIT) +
    lampGrid(26, 13, names, lamps, { cols: 2, dx: 13.4, dy: 4.7, size: 1.9 }) +
    socket(4, 44, 'ETH 1') +
    rj45(18.4, 44, { h: 11.4, link: lamps.link }) +
    (can
      ? dsub(4, 59, 9, { length: 30, male: true }) + label(35.6, 66, 'CANopen', { size: 2, color: INK, max: 9 })
      : socket(4, 60, 'ETH 2')) +
    socket(4, h - 14.6, 'SL', true) +
    terminals(24, h - 12.6, 3, {
      pitch: 8,
      height: 10,
      color: BLOCK,
      names: ['+', '−', '⏚'],
      nameColor: INK,
    }) +
    cover(37, 43, w - 40, 13, '#4B4F53', 0.8) +
    label(37 + (w - 40) / 2, 50.6, 'TM4', { size: 2.2, color: DIM, anchor: 'middle' }) +
    busTab(0, 46) +
    busTab(w - 1.5, 46)
  )
}

/** Small white field with a square code, as printed on the front of the M262. */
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

const m262: Template = ({ w, h, model, lamps, param }) => {
  const half = param('io', 8) / 2
  const motion = param('motion', false)
  const names = ['PWR', 'RUN', 'ERR', 'I/O', 'SD', 'FSP', 'MS', 'NS', 'SL', 'ETH1', 'ETH2', ...(motion ? ['S3'] : [])]
  const socket = (x: number, name: string, serial = false) =>
    label(x, 58.4, name, { size: 2.1, color: INK, max: 15 }) +
    rj45(x, 59.6, { w: 15, h: 13, link: !serial && lamps.link, shell: serial ? '#4C5155' : undefined })
  return (
    railClip(w * 0.2, -1.6) +
    railClip(w * 0.72, -1.6) +
    housing(0, 0, w, h, '#35383B', 3) +
    box(1.4, 22, w - 2.8, 30, { fill: '#474B4E' }) +
    plugBlock(5, 2.4, 52, { type: 'push', height: 12 }) +
    plugBlock(w - 57, 2.4, 52, { type: 'push', height: 12 }) +
    ioRow(14, 19.4, half, 'I', 6) +
    ioRow(w - 48, 19.4, half, 'Q', 6) +
    service(5, 25.4, lamps, true) +
    recess(43, 24.4, 44, 25, PIT) +
    lampGrid(46.4, 28.4, names, lamps, { cols: 3, dx: 14, dy: 5.4, size: 2.1 }) +
    nameplate(91, 32, 'M262', model.name, 30, 6) +
    codeLabel(w - 16, 40, 10) +
    label(91, 46, 'Modicon', { size: 2.6, color: DIM, max: 16 }) +
    (motion ? box(1.4, 52, w - 2.8, 1.2, { fill: GREEN }) : seam(1.4, 52, w - 1.4, 52)) +
    socket(7, 'ETH 1') +
    (motion ? label(7, 76.4, 'Sercos', { size: 2.6, color: GREEN, weight: 600 }) : '') +
    socket(27, 'ETH 2') +
    rj45(42.4, 59.6, { w: 15, h: 13, link: lamps.link }) +
    socket(63, 'SL', true) +
    (motion
      ? label(83, 58.4, 'ENCODER', { size: 2.1, color: INK }) + dsub(83, 60, 15, { length: 37 })
      : cover(83, 58, 37, 15, '#474B4E', 1) + vents(90, 62, 23, 7, 4)) +
    terminals(7, h - 17, 3, {
      pitch: 6.4,
      height: 12,
      type: 'push',
      color: BLOCK,
      names: ['+', '−', '⏚'],
      nameColor: INK,
    }) +
    label(28, h - 9.6, '24 V DC', { size: 2.2, color: INK }) +
    cover(42, h - 18, w - 47, 14, '#474B4E', 1) +
    busTab(0, 60, 20) +
    busTab(w - 1.5, 60, 20)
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
        fiber(x + 1, 108.4, 13, 9) +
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
  const half = double ? w / 2 : w
  const leds = ['RUN', 'ERR', 'I/O', 'TER', ...(fipio ? ['FIP'] : [])]
  const cx = half / 2
  return (
    housing(0, 0, w, h, '#2C2E30', 2.4) +
    path(`M3 27V12Q3 3.4 11.6 3.4H${w - 11.6}Q${w - 3} 3.4 ${w - 3} 12V27Z`, {
      fill: '#565A5D',
      stroke: '#0B0F12',
      sw: 0.3,
    }) +
    path(`M5.4 24.6V13Q5.4 6 12.4 6H${w - 12.4}Q${w - 5.4} 6 ${w - 5.4} 13V24.6Z`, { fill: '#131618' }) +
    lampGrid(double ? 14 : 9, 12.6, leds, lamps, {
      cols: double ? 3 : 2,
      dx: double ? 17 : 12,
      dy: 5,
      size: 2.4,
    }) +
    box(3, 29, w - 6, 7.4, { fill: '#D9DAD6', r: 0.5 }) +
    label(w / 2, 34, model.name, { size: 3.3, color: DARK_INK, anchor: 'middle', weight: 600, max: w - 8 }) +
    (double ? seam(half, 38, half, h - 9) : '') +
    disc(half - 6, 42, 0.9, { fill: '#000000', stroke: '#8D9498', sw: 0.4 }) +
    label(half - 8, 42.8, 'RESET', { size: 1.9, color: INK, anchor: 'end' }) +
    miniDin(cx, 53, 6) +
    label(cx, 62.6, 'TER', { size: 2.4, color: INK, anchor: 'middle' }) +
    miniDin(cx, 72, 6) +
    label(cx, 81.6, 'AUX', { size: 2.4, color: INK, anchor: 'middle' }) +
    pcmcia(cx - 5, 89, 10, 52, 'PCMCIA') +
    (double
      ? (eth
          ? rj45(half + (half - 16) / 2, 46, { w: 16, h: 14, link: lamps.link }) +
            label(half * 1.5, 63.6, 'ETHERNET', { size: 2.2, color: INK, anchor: 'middle' })
          : cover(half + 5, 42, half - 10, 20, '#3B3E40', 0.8)) +
        (fipio
          ? dsub(half + 3, 68, 9, { length: half - 6 }) +
            label(half * 1.5, 83.6, 'FIPIO', { size: 2.2, color: INK, anchor: 'middle' })
          : cover(half + 5, 66, half - 10, 16, '#3B3E40', 0.8)) +
        pcmcia(half * 1.5 - 7, 89, 14, 52, 'SLOT 1')
      : '') +
    screw(w / 2, h - 5, 2.2)
  )
}

/** Quantum CPU of one slot: lamp window above a full-height hinged lens. */
function quantumSingle({ w, h, model, lamps }: Scene) {
  const x = (w - 12.5) / 2
  return (
    housing(0, 0, w, h, '#3A3C3E', 1.2) +
    box(2, 2.4, w - 4, 8, { fill: '#C9CBCC', r: 0.5 }) +
    label(w / 2, 8, model.order_code ?? '140 CPU', {
      size: 4,
      color: DARK_INK,
      anchor: 'middle',
      weight: 700,
      max: w - 7,
    }) +
    recess(3, 13, w - 6, 35, '#121516') +
    ledColumn(
      7,
      17.6,
      4.4,
      ['Ready', 'Run', 'Modbus', 'Modbus+', 'Bat Low', 'Mem Prt', 'Error A'].map((n) => lamp(n, lamps)),
      { w: 3, h: 1.8, size: 2.8, color: INK, off: LENS },
    ) +
    cover(3, 51, w - 6, h - 63, '#4A4C4E', 1.2) +
    each(3, (i) => box(1.8, 60 + i * 74, 2.4, 9, { fill: '#6D7275', r: 0.4, stroke: '#000000', sw: 0.2 })) +
    recess(6.4, 55, w - 11.6, h - 71, '#2A2C2E', 1) +
    each(
      2,
      (i) =>
        slider(11 + i * 11, 63, 4.4, 11, i ? 0.5 : 0) +
        label(13.2 + i * 11, 61.4, `S${i + 1}`, { size: 2.2, color: INK, anchor: 'middle' }),
    ) +
    label(w / 2 + 0.6, 84, 'MODBUS', { size: 2.4, color: INK, anchor: 'middle' }) +
    dsub(x + 0.6, 86, 9, { vertical: true }) +
    label(w / 2 + 0.6, 125, 'MODBUS PLUS', { size: 2.4, color: INK, anchor: 'middle', max: w - 14 }) +
    dsub(x + 0.6, 127, 9, { vertical: true }) +
    label(w / 2 + 0.6, 169, 'BATTERY', { size: 2.4, color: INK, anchor: 'middle' }) +
    disc(w / 2 + 0.6, 181, 9, { fill: '#5A5D5F', stroke: '#000000', sw: 0.3 }) +
    box(w / 2 - 5.4, 180, 12, 2, { fill: '#26282A', r: 0.5 }) +
    box(9, 197, w - 17, 34, { fill: '#D9DAD6', r: 0.5 }) +
    each(6, (i) => line(11, 202.6 + i * 4.8, w - 10, 202.6 + i * 4.8, '#8D9498', 0.4)) +
    screw(w / 2, h - 6, 2.6)
  )
}

const quantum: Template = (s) => {
  if (!s.param('display', false)) return quantumSingle(s)
  const { w, h, model, lamps, param } = s
  const hot = param('hsby', false)
  const state = lamps.error ? 'ERROR' : lamps.run ? 'RUN' : lamps.stop ? 'STOP' : ''
  const right = w * 0.56
  return (
    housing(0, 0, w, h, '#3A3C3E', 1.2) +
    box(2, 2.4, w - 4, 8, { fill: '#C9CBCC', r: 0.5 }) +
    label(w / 2, 8, model.name, { size: 4.2, color: DARK_INK, anchor: 'middle', weight: 700, max: w - 8 }) +
    recess(4, 13, w - 8, 55, '#26282A', 1.2) +
    lcd(10, 18, w * 0.6, 14, [state, model.name], lamps.power, { back: '#A9C48A' }) +
    each(5, (i) => {
      const x = i < 3 ? 9 + i * 16.6 : 17.3 + (i - 3) * 16.6
      const y = i < 3 ? 39 : 51
      const turn = [null, null, 0, null, 90][i]
      return (
        button(x, y, 14.6, 8.6, '#8D9498', ['ESC', 'MOD', '', 'ENTER', ''][i], '#15181A') +
        (typeof turn === 'number' ? arrow(x + 7.3, y + 4.6, 1.9, turn) : '')
      )
    }) +
    dial(w - 13, 26, 6, lamps.run ? 0 : 50, '#C9CBCC') +
    disc(w - 13, 26, 1.4, { fill: '#15181A' }) +
    label(w - 13, 36.4, 'LOCK', { size: 2.2, color: INK, anchor: 'middle' }) +
    ledColumn(w - 17, 46, 6, [lamp('COM', lamps), lamp('ERR', lamps)], {
      w: 2.8,
      h: 1.8,
      size: 2.6,
      color: INK,
      off: LENS,
    }) +
    cover(3, 72, w - 6, h - 84, '#4A4C4E', 1.2) +
    recess(6, 76, w - 12, h - 92, '#2A2C2E', 1) +
    label(11, 83.4, 'MODBUS', { size: 2.4, color: INK }) +
    rj45(11, 85, { w: 16, h: 14, shell: '#5A5F63' }) +
    label(11, 106.4, 'USB', { size: 2.4, color: INK }) +
    usb(11, 108, 'b') +
    label(11, 126.4, 'MODBUS PLUS', { size: 2.4, color: INK, max: 24 }) +
    dsub(11, 128, 9, { vertical: true }) +
    label(11, 167.4, hot ? 'HSBY' : 'ETHERNET', { size: 2.4, color: INK }) +
    (hot ? fiber(11, 169, 16, 14) : rj45(11, 169, { w: 16, h: 14, link: lamps.link })) +
    pcmcia(right, 86, 9, 62, 'A') +
    pcmcia(right + 16, 86, 9, 62, 'B') +
    cover(right - 1, 158, 27, 24, '#5A5D5F', 1) +
    label(right + 12.5, 171.4, 'BATTERY', { size: 2.6, color: INK, anchor: 'middle' }) +
    box(10, 194, w - 20, 34, { fill: '#D9DAD6', r: 0.5 }) +
    each(6, (i) => line(13, 199.6 + i * 4.8, w - 13, 199.6 + i * 4.8, '#8D9498', 0.4)) +
    screw(w * 0.25, h - 6, 2.6) +
    screw(w * 0.75, h - 6, 2.6)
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

/** Front lamp of a panel: green in operation, orange with a warning, red with a fault. */
const panelLamp = (x: number, y: number, on: Lamps, r = 1.3) =>
  led(x, y, on.power, on.error ? 'red' : on.warning || on.stop ? 'orange' : 'green', { r })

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

/** Portrait terminal XBT GK: soft keys beside the picture, keypad below it. */
function xbtKeypad(s: Scene) {
  const { w, h, model, lamps } = s
  const p = { ...picture(s, 4 / 3), y: 26 }
  const side = p.x - 14
  const top = p.y + p.sh + 15
  const key = (x: number, y: number, kw: number, kh: number, text: string, turn?: number) =>
    cover(x, y, kw, kh, KEY, 1.8) +
    (turn === undefined
      ? label(x + kw / 2, y + kh / 2 + 1.7, text, {
          size: Math.min(4.8, kh * 0.5),
          color: DARK_INK,
          anchor: 'middle',
          weight: 600,
          max: kw - 3,
        })
      : arrow(x + kw / 2, y + kh / 2 + 0.4, 3, turn, DARK_INK))
  const fw = (w - 24) / 7
  const body = h - top - 38
  const rowH = (body - 2) / 4
  return (
    housing(0, 0, w, h, '#4B4F52', 5) +
    box(5, 5, w - 10, h - 10, { fill: '#5A5F62', r: 3 }) +
    label(12, 16, model.order_code ?? 'XBT GK', { size: 4.4, color: INK, weight: 600 }) +
    panelLamp(w - 14, 14, lamps, 1.6) +
    bevel(p, 6, '#3A3D40') +
    glass(p, 1.6, lamps) +
    each(5, (i) => {
      const y = p.y + i * ((p.sh - 11) / 4)
      return key(8, y, side - 4, 11, `R${i + 1}`) + key(w - 4 - side, y, side - 4, 11, `R${i + 6}`)
    }) +
    each(14, (i) => {
      const x = 12 + (i % 7) * fw
      const y = top + Math.floor(i / 7) * 12.6
      return key(x + 1.4, y, fw - 2.8, 10, `F${i + 1}`)
    }) +
    each(9, (i) =>
      key(
        14 + (i % 3) * 29,
        top + 30 + Math.floor(i / 3) * ((rowH * 4) / 3),
        26,
        (rowH * 4) / 3 - 3.4,
        ['ESC', '', 'HOME', '', 'MOD', '', 'SYST', '', 'ENTER'][i]!,
        [undefined, 0, undefined, -90, undefined, 90, undefined, 180][i],
      ),
    ) +
    each(12, (i) => key(w - 98 + (i % 3) * 29, top + 30 + Math.floor(i / 3) * rowH, 26, rowH - 2.6, '789456123+0.'[i]!))
  )
}

const xbt: Template = (s) => {
  if (s.param<string>('keys', 'none') === 'keypad') return xbtKeypad(s)
  const { w, h, model, lamps } = s
  const p = picture(s, 4 / 3, h * 0.022)
  const d = Math.min(p.x, p.y) * 0.55
  const foot = p.y + p.sh + d
  return (
    housing(0, 0, w, h, '#4B4F52', 4) +
    box(2, 2, w - 4, h - 4, { stroke: '#8A8F93', sw: 0.5, r: 3, opacity: 0.6 }) +
    bevel(p, d, '#3C4043') +
    glass(p, 1.5, lamps) +
    label(w / 2, foot + (h - foot) * 0.62, model.order_code ?? 'XBT GT', {
      size: Math.min(5, (h - foot) * 0.42),
      color: INK,
      anchor: 'middle',
      weight: 600,
    }) +
    panelLamp(p.x + p.sw + d * 0.5, foot + (h - foot) * 0.5, lamps, Math.max(1.2, h * 0.007))
  )
}

const gto: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const keys = param('function_keys', 0)
  const p = picture(s, 5 / 3, keys ? h * 0.055 : h * 0.02)
  const rim = Math.min(3.4, p.x * 0.2)
  const foot = p.y + p.sh + rim
  const kh = Math.min(10, (h - foot) * 0.34)
  const slot = (p.sw + 2 * rim) / Math.max(keys, 1)
  const textY = keys ? h - 5.4 : foot + (h - foot) * 0.6
  return (
    housing(0, 0, w, h, '#33363A', 5) +
    box(3, 3, w - 6, h - 6, { fill: '#43474B', r: 3.4 }) +
    box(3, 3, w - 6, h - 6, { stroke: '#7C8286', sw: 0.45, r: 3.4 }) +
    glass(p, rim, lamps, '#2E6B4A') +
    each(keys, (i) =>
      button(
        p.x - rim + i * slot + slot * 0.09,
        foot + (h - foot - 7) * 0.24,
        slot * 0.82,
        kh,
        '#A3A9AD',
        `F${i + 1}`,
        '#15181A',
      ),
    ) +
    label(p.x - rim, textY + 1, model.order_code ?? 'GTO', {
      size: Math.min(4.4, (h - foot) * 0.2),
      color: INK,
      weight: 600,
    }) +
    panelLamp(p.x + p.sw + rim - 2, textY, lamps, 1.3)
  )
}

/** Pull-out cap over the USB sockets on the front of the large panels. */
const usbCap = (x: number, y: number) =>
  cover(x, y, 20, 12, '#2B2E30', 1.4) +
  label(x + 10, y + 7.2, 'USB', { size: 3, color: INK, anchor: 'middle' }) +
  box(x + 7, y + 9.4, 6, 1, { fill: '#6B7074', r: 0.4 })

const gtu: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const metal = param<string>('shape', 'wide') === '4:3'
  const p = picture(s, 16 / 10, metal ? 3 : 1.5)
  const large = (model.screen?.inches ?? 0) >= 15
  const name = model.order_code ?? 'GTU'
  if (metal) {
    const foot = p.y + p.sh + 11
    return (
      housing(0, 0, w, h, '#A4A8AB', 4) +
      box(4, 4, w - 8, h - 8, { fill: '#8C9093', r: 2.4 }) +
      bevel(p, 11, '#6E7275') +
      glass(p, 3, lamps, '#2E6B4A') +
      panelLamp(p.x, foot + (h - foot) * 0.5, lamps, 1.8) +
      label(p.x + 6, foot + (h - foot) * 0.5 + 1.7, name, { size: 5, color: DARK_INK, weight: 600 }) +
      usbCap(p.x + p.sw - 20, foot + (h - foot - 12) / 2)
    )
  }
  const m = Math.min(w, h) * 0.034
  const foot = p.y + p.sh
  const lampY = foot + (h - m - foot) * 0.55
  return (
    housing(0, 0, w, h, '#4A4E52', 3) +
    box(m, m, w - 2 * m, h - 2 * m, { fill: '#1D2022', r: 2 }) +
    box(m, m, w - 2 * m, h - 2 * m, { stroke: '#6E7377', sw: 0.35, r: 2 }) +
    screen(p.x, p.y, p.sw, p.sh, lamps.power, { accent: '#2E6B4A' }) +
    box(p.x, p.y, p.sw, p.sh, { stroke: '#000000', sw: 0.6 }) +
    panelLamp(m + 7, lampY, lamps, 1.4) +
    label(m + 11, lampY + 1.4, name, { size: Math.min(4.6, h * 0.024), color: DIM, weight: 600 }) +
    (large ? usbCap(w - m - 26, lampY - 6) : '')
  )
}

const gtux: Template = (s) => {
  const { w, h, model, lamps } = s
  const p = picture(s, 16 / 9)
  const lampY = p.y + p.sh + (h - p.y - p.sh) * 0.46
  return (
    housing(0, 0, w, h, '#1F2224', 6) +
    box(2.6, 2.6, w - 5.2, h - 5.2, { fill: '#2C2F32', r: 5 }) +
    box(5.4, 5.4, w - 10.8, h - 10.8, { stroke: '#0E1011', sw: 1.2, r: 3.6 }) +
    box(6.6, 6.6, w - 13.2, h - 13.2, { stroke: '#54595D', sw: 0.3, r: 3 }) +
    glass(p, Math.min(4, p.x * 0.18), lamps, '#2A3238') +
    disc(w / 2, p.y * 0.52 + 1, 2.6, { fill: '#0B0D0E', stroke: '#6B7074', sw: 0.5 }) +
    disc(w / 2, p.y * 0.52 + 1, 1.2, { fill: '#3A4A5A' }) +
    panelLamp(p.x, lampY, lamps, 1.4) +
    label(p.x + 4.6, lampY + 1.3, model.order_code ?? 'GTUX', { size: 3.8, color: DIM, weight: 600 })
  )
}

/** ST6 and STM6 share one flat face without keys. */
function flatPanel(s: Scene, o: { frame: string; r: number; name: string; edge?: number }) {
  const { w, h, lamps } = s
  const p = picture(s, (s.model.screen?.inches ?? 0) < 9 ? 5 / 3 : 16 / 10, 1.6)
  const foot = p.y + p.sh
  const rim = Math.min(p.x, p.y) * 0.3
  const textY = foot + rim + (h - foot - rim) * 0.5
  return (
    housing(0, 0, w, h, o.frame, o.r) +
    (o.edge ? box(o.edge, o.edge, w - 2 * o.edge, h - 2 * o.edge, { fill: '#26292B', r: o.r - 1 }) : '') +
    box(p.x - rim, p.y - rim, p.sw + 2 * rim, p.sh + 2 * rim, { fill: '#111416', r: 2 }) +
    box(p.x - rim, p.y - rim, p.sw + 2 * rim, p.sh + 2 * rim, { stroke: '#5A5F63', sw: 0.3, r: 2, opacity: 0.6 }) +
    screen(p.x, p.y, p.sw, p.sh, lamps.power, { accent: '#2E6B4A' }) +
    label(w / 2, textY + 1.1, o.name, { size: 3.2, color: '#8D9498', anchor: 'middle' }) +
    panelLamp(p.x + p.sw - 2, textY, lamps, 1.1)
  )
}

const st6: Template = (s) => flatPanel(s, { frame: '#303336', r: 5, name: 'Harmony ST6' })

const stm6: Template = (s) => flatPanel(s, { frame: '#6B7074', r: 3, name: 'Harmony STM6', edge: 2.6 })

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
    led(w / 2, foot + (h - foot) * 0.5, lamps.power, lamps.error ? 'red' : 'white', { w: 7, h: 1.2, off: '#2E3336' })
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
