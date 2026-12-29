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
  LED,
  label,
  led,
  ledColumn,
  line,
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
 */
const lampRows = (names: string[], on: Lamps, network = false) =>
  names.map((name): ReturnType<typeof statusLed> => {
    if (name === 'NET ERR') return [name, false, 'red']
    const [, lit, color] = statusLed(name, on)
    if (name === 'COMM') return [name, network && lit, 'yellow']
    return [name, lit, name === 'LINK/ACT' ? 'yellow' : color]
  })

/* ---------- Bricks: CPM and CP ---------- */

/** Barrier terminal block with two staggered rows of screws, the mark of all Omron bricks. */
function screwBlock(x: number, y: number, w: number, h: number, fill = BLOCK, cell = '#33373A') {
  const count = Math.max(2, Math.round(w / 9.2))
  const pitch = w / (count + 0.5)
  const r = Math.min(pitch * 0.29, h * 0.17)
  return (
    box(x, y, w, h, { fill, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    each(2, (row) =>
      each(count, (i) => {
        const cx = x + (i + (row ? 1 : 0.5)) * pitch
        const cy = y + h * (row ? 0.74 : 0.27)
        return (
          box(cx - pitch * 0.42, cy - h * 0.2, pitch * 0.84, h * 0.4, { fill: cell, r: 0.4 }) +
          disc(cx, cy, r, { fill: METAL, stroke: '#000000', sw: 0.2 }) +
          line(cx - r * 0.65, cy + r * 0.3, cx + r * 0.65, cy - r * 0.3, '#3C4246', 0.5)
        )
      }),
    )
  )
}

interface IoStyle {
  pitch: number
  /** Points of one channel: 12 inputs or 8 outputs. */
  per: number
  color: string
  off?: string
  /** Channels below each other at this distance instead of side by side. */
  row?: number
}

/** Input or output lamps with their numbers, which begin again in every channel. */
const ioLamps = (
  x: number,
  y: number,
  count: number,
  side: 'in' | 'out',
  { pitch, per, color, off = '#5E6266', row }: IoStyle,
) =>
  each(count, (i) => {
    const ch = Math.floor(i / per)
    const cx = x + (row ? i % per : i) * pitch + (row ? 0 : ch * 2.4)
    const cy = y + (row ? ch * row : 0)
    return (
      led(cx, cy, false, 'yellow', { w: 1.9, h: 1.2, off, io: [side, i] }) +
      label(cx, cy - 1.3, String(i % per), { size: 1.5, color, anchor: 'middle' })
    )
  })

const cpm1a: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 6
  const dq = model.digital_outputs ?? 4
  const body = '#D8D7CF'
  const io = { pitch: 3.1, color: PRINT, off: '#8D908C', row: 5 }
  const tag = (y: number, text: string) => label(20, y, text, { size: 2.2, color: PRINT, anchor: 'end', weight: 600 })
  const right = Math.max(w * 0.64, 45)
  // On the narrow type the name stands above the lamps, on the others beside them.
  const top = w < 80 ? 26 : 32
  return (
    each(2, (i) => box(i ? w - 9 : 3, -1.6, 6, 2.6, { fill: '#BDBCB4', r: 0.6, stroke: '#000000', sw: 0.2 })) +
    each(2, (i) => box(i ? w - 9 : 3, h - 1, 6, 2.6, { fill: '#BDBCB4', r: 0.6, stroke: '#000000', sw: 0.2 })) +
    housing(0, 0, w, h, body) +
    each(2, (i) => {
      const y = i ? h - 16.5 : 1
      return (
        screwBlock(2, y, w - 4, 15.5) +
        // The hinged cover hides one of the two screw rows.
        cover(2, i ? y : y + 7.6, w - 4, 7.9, '#26282A', 0.6)
      )
    }) +
    seam(1, 18.4, w - 1, 18.4) +
    seam(1, h - 18.4, w - 1, h - 18.4) +
    tag(26, 'IN') +
    ioLamps(23, 25.3, di, 'in', { ...io, per: 12 }) +
    lampRows(param('leds', ['PWR', 'RUN', 'ERR/ALM', 'COMM']), lamps)
      .map(([name, lit, color], i) => {
        const x = 23 + Math.floor(i / 2) * 11
        const y = 38.4 + (i % 2) * 5
        return (
          led(x, y, lit, color, { w: 2.4, h: 1.5, off: '#8D908C' }) +
          label(x + 2, y + 0.8, name, { size: 2, color: PRINT, max: 8 })
        )
      })
      .join('') +
    tag(56, 'OUT') +
    ioLamps(23, 55.3, dq, 'out', { ...io, per: 8 }) +
    (param('peripheral_port', true)
      ? cover(3, 47, 10.4, 20, '#CBCAC1') +
        box(5, 49.5, 6.4, 13, { stroke: '#8B8A82', sw: 0.3, r: 0.6 }) +
        box(6.2, 64, 4, 1.2, { fill: '#8B8A82', r: 0.5 })
      : '') +
    label(right, top, 'SYSMAC', { size: 2.6, color: PRINT, max: w - right - 4 }) +
    label(right, top + 5.6, 'CPM1A', { size: 4.8, color: PRINT, weight: 700, max: w - right - 4 }) +
    label(right, top + 9.4, model.name.replace('CPM1A-', ''), { size: 2.2, color: PRINT, max: w - right - 4 }) +
    (param('expansion', false)
      ? cover(w - 13, 44, 9.5, 24, '#CBCAC1') +
        vents(w - 11, 48, 5.5, 15, 6, { color: '#6C6B64' }) +
        label(w - 14.4, 57, 'EXP', { size: 2.2, color: PRINT, anchor: 'end' })
      : '')
  )
}

const cpm2a: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 12
  const dq = model.digital_outputs ?? 8
  const io = { pitch: 3.2, color: PRINT, off: '#7F837F', row: 4.6 }
  const x = 24
  const right = Math.max(w * 0.58, 76)
  const tag = (y: number, text: string) => label(x - 2.4, y, text, { size: 2.2, color: PRINT, anchor: 'end' })
  return (
    housing(0, 0, w, h, '#B9BBB5') +
    screwBlock(2, 1.2, w - 4, 17.6, '#202224') +
    screwBlock(2, h - 18.8, w - 4, 17.6, '#202224') +
    box(1.5, 20, w - 3, h - 40, { fill: '#C6C8C2', r: 0.8, stroke: '#6F726E', sw: 0.25 }) +
    box(x - 7, 21.4, 47, 47.4, { fill: '#D3D5CF', r: 0.8 }) +
    tag(25.8, 'IN') +
    ioLamps(x, 25, di, 'in', { ...io, per: 12 }) +
    seam(x - 6, 38.4, x + 39, 38.4) +
    lampRows(param('leds', ['PWR', 'RUN', 'COMM', 'ERR/ALM']), lamps)
      .map(
        ([name, lit, color], i) =>
          led(x + 1 + i * 10, 42.4, lit, color, { w: 2.8, h: 1.6, off: '#7F837F' }) +
          label(x + 1 + i * 10, 46.2, name, { size: 1.9, color: PRINT, anchor: 'middle' }),
      )
      .join('') +
    seam(x - 6, 48.6, x + 39, 48.6) +
    tag(54.2, 'OUT') +
    ioLamps(x, 53.4, dq, 'out', { ...io, per: 8 }) +
    dial(6, 25, 1.9, -30) +
    dial(12, 25, 1.9, 40) +
    (param('peripheral_port', true)
      ? cover(3.6, 30, 10.6, 32, '#AFB1AB') +
        box(6.4, 34, 5, 20, { stroke: '#767973', sw: 0.3, r: 0.6 }) +
        box(6.9, 57.4, 4, 1.4, { fill: '#767973', r: 0.5 }) +
        label(3.6, 66.4, 'PERIPHERAL', { size: 1.9, color: PRINT, max: 12 })
      : '') +
    label(right, 27.6, 'SYSMAC', { size: 2.6, color: PRINT }) +
    label(right + 12.6, 27.6, 'CPM2A', { size: 4.4, color: PRINT, weight: 700 }) +
    label(right + 29, 27.6, model.name.replace('CPM2A-', ''), { size: 2.2, color: PRINT, max: w - right - 32 }) +
    each(portCount(model, 'rs232'), () => dsub(right, 38) + label(right, 54, 'PORT', { size: 2.2, color: PRINT })) +
    slider(right, 58, 7, 3, 0) +
    label(right + 8.6, 60.4, 'COMM', { size: 1.9, color: PRINT }) +
    each(
      portCount(model, 'expansion'),
      () =>
        cover(w - 13, 38, 9.4, 28, '#AFB1AB') +
        vents(w - 11, 42, 5.4, 18, 7, { color: '#5D605B' }) +
        label(w - 8.3, 35.6, 'EXP', { size: 2.1, color: PRINT, anchor: 'middle' }),
    )
  )
}

const IO_X = 33
const OPTION = 35.9

/** Slots for serial, Ethernet or analog boards under blank covers, right-aligned at `right`. */
const optionSlots = (right: number, y: number, count: number, fill = '#3A3D41') =>
  each(count, (i) => {
    const x = right - (count - i) * (OPTION + 1.2) + 1.2
    return (
      cover(x, y, OPTION, OPTION, fill, 1) +
      box(x + 3, y + 3.4, OPTION - 6, OPTION - 12, { stroke: '#000000', sw: 0.3, r: 0.8, opacity: 0.45 }) +
      box(x + OPTION / 2 - 5, y + OPTION - 5.4, 10, 2.4, { fill: '#1A1C1E', r: 0.6 }) +
      (count > 1 ? label(x + 5, y + 8.4, String(i + 1), { size: 2.8, color: SOFT }) : '')
    )
  })

/** Body of the CP bricks with the parts that all of them share. */
function cpBrick(
  s: Scene,
  o: { r?: number; body?: string; face?: string; flat?: boolean; bottom?: string; guard?: string } = {},
) {
  const { w, h, model, lamps, param } = s
  const { r = 1.8, body = BRICK, face = '#34373A' } = o
  const [series = '', type = ''] = model.name.split('-')
  const di = model.digital_inputs ?? 6
  const dq = model.digital_outputs ?? 4
  const room = w - IO_X - 6
  const pitch = Math.min(4.2, (room - 5) / di)
  const io = { pitch, color: SOFT }
  return (
    each(2, (i) => box(i ? w * 0.75 - 4 : w * 0.25 - 4, h - 0.6, 8, 2.2, { fill: '#17181A', r: 0.5 })) +
    housing(0, 0, w, h, body, r) +
    screwBlock(2.5, 1.4, w - 5, 14) +
    (o.bottom ?? screwBlock(2.5, h - 15.4, w - 5, 14)) +
    (o.guard ?? '') +
    (o.flat
      ? box(1, 16.6, w - 2, h - 33.2, { fill: face }) + seam(1, 16.6, w - 1, 16.6) + seam(1, h - 16.6, w - 1, h - 16.6)
      : cover(1.2, 16.4, w - 2.4, h - 33, face, 1.2)) +
    label(5, 24, series, { size: 4.6, color: INK, weight: 700, max: 13.4 }) +
    label(19.4, 24, type, { size: 2.5, color: INK, max: 7.6 }) +
    label(IO_X - 2, 24.6, 'IN', { size: 1.8, color: SOFT, anchor: 'end' }) +
    ioLamps(IO_X + 0.6, 24, di, 'in', { ...io, per: 12 }) +
    label(IO_X - 2, h - 18.4, 'OUT', { size: 1.8, color: SOFT, anchor: 'end' }) +
    ioLamps(IO_X + 0.6, h - 19, dq, 'out', { ...io, per: 8 }) +
    ledColumn(23, 30, 3.5, lampRows(param('leds', []), lamps), { size: 1.9, w: 2.2, h: 1.3, color: INK })
  )
}

/** Open door with the USB socket for the programming software. */
const usbDoor = (x: number, y: number) =>
  recess(x, y, 14.6, 13.4, '#141618') +
  usb(x + 1.3, y + 1.2, 'b') +
  label(x + 7.3, y + 16, 'PERIPHERAL', { size: 1.7, color: SOFT, anchor: 'middle', max: 14 })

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

/** Serial or RS-485 ports of CP1E and CP2E, below the USB socket. */
const cpSerial = (model: Model) =>
  each(
    portCount(model, 'rs232'),
    () => dsub(5, 49.6, 9, { length: 28 }) + label(5, 63.6, 'RS-232C', { size: 1.7, color: SOFT }),
  ) +
  each(
    portCount(model, 'rs485'),
    () =>
      terminals(38, 50, 5, { pitch: 4.6, height: 9.6, type: 'plug', color: '#2E6B4A' }) +
      label(38, 63.6, 'RS-485', { size: 1.7, color: SOFT }),
  )

const expansion = (w: number, model: Model) =>
  each(
    portCount(model, 'expansion'),
    () =>
      cover(w - 11, 28, 7.6, 33, '#3F4347') +
      each(5, (i) => box(w - 9.2, 32 + i * 5, 4, 2, { fill: '#1A1C1E', r: 0.4 })) +
      label(w - 7.2, 64.2, 'EXP', { size: 1.7, color: SOFT, anchor: 'middle' }),
  )

/** Hinged see-through cover over the screws. */
const smoked = (w: number, y: number) =>
  box(2, y - 0.4, w - 4, 14.8, { fill: '#0C0E10', r: 0.8, opacity: 0.5 }) +
  box(2.4, y, w - 4.8, 0.5, { fill: '#FFFFFF', opacity: 0.3 }) +
  box(2, y - 0.4, w - 4, 14.8, { stroke: '#6A7076', sw: 0.3, r: 0.8, opacity: 0.7 }) +
  box(w / 2 - 6, y + 5.6, 12, 2.4, { fill: '#0C0E10', r: 1.2, opacity: 0.6 })

/** Flat cover over the inner screw row with the printed terminal numbers. */
const numbered = (w: number, y: number, strip: number) =>
  box(1.4, y, w - 2.8, 7.6, { fill: '#303337', r: 0.4, stroke: '#000000', sw: 0.25 }) +
  box(3, strip, w - 6, 2.6, { fill: '#C9CCCE', r: 0.3 }) +
  each(Math.floor((w - 8) / 4.6), (i) => box(5 + i * 4.6, strip + 0.8, i % 3 ? 1.8 : 2.6, 1, { fill: '#4A4E53' }))

const cp1e: Template = (s) => {
  const { w, h, model, param } = s
  const slots = param('option_slots', 0)
  const right = w - 5
  const free = right - slots * (OPTION + 1.2)
  const x = portCount(model, 'rs485') ? 66 : 41
  return (
    cpBrick(s, { guard: smoked(w, 1.4) + smoked(w, h - 15.4) }) +
    usbDoor(5, 28.4) +
    dial(38, 32, 2, -40) +
    dial(38, 38, 2, 30) +
    cpSerial(model) +
    optionSlots(right, 27.6, slots) +
    plate(x + 1, 41, Math.min(free - x - 2, 46), model)
  )
}

/** Small white socket for an external 0 to 10 V setting. */
const analogPlug = (x: number, y: number) =>
  box(x, y, 5.2, 5.2, { fill: '#DADDD8', r: 0.4, stroke: '#000000', sw: 0.2 }) +
  each(2, (i) => box(x + 1.1 + i * 1.8, y + 1.6, 1.2, 2, { fill: '#3A3D41' }))

const cp1l: Template = (s) => {
  const { w, model, lamps, param } = s
  const slots = param('option_slots', 0)
  const net = portCount(model, 'ethernet') > 0
  const right = w - (portCount(model, 'expansion') ? 13 : 4)
  return (
    cpBrick(s) +
    (net
      ? recess(4.4, 28, 15.4, 14, '#141618') +
        rj45(5.1, 28.8, { link: lamps.link, h: 12.4 }) +
        label(12.1, 45, 'ETHERNET', { size: 1.7, color: SOFT, anchor: 'middle' })
      : usbDoor(5, 28.4)) +
    cover(5, 48, 14.6, 14.6, '#3F4347') +
    box(7, 50.4, 10.6, 5.4, { fill: '#25272A', r: 0.5 }) +
    label(12.3, 60.6, 'MEMORY', { size: 1.7, color: SOFT, anchor: 'middle' }) +
    dial(24.6, 55.6, 2.7, -35) +
    analogPlug(29.4, 53) +
    optionSlots(right, 27.6, slots) +
    expansion(w, model) +
    plate(41, 41, Math.min(right - slots * (OPTION + 1.2) - 44, 46), model)
  )
}

/** Two red digits. Always dark, because their text is not read. */
function digits(x: number, y: number, h = 7.4) {
  const w = h * 0.52
  return (
    recess(x, y, 2 * w + 5.2, h + 3.2, '#1A0A0A', 0.6) +
    each(2, (i) =>
      group(
        x + 1.8 + i * (w + 1.6),
        y + 1.6,
        path(`M0 0H${w.toFixed(2)}V${h}H0ZM0 ${h / 2}H${w.toFixed(2)}`, { stroke: '#5A1C1C', sw: h * 0.12 }),
      ),
    )
  )
}

/** Row of small DIP switches. */
const dip = (x: number, y: number, count: number, on = 0) =>
  box(x, y, count * 1.9 + 0.8, 5, { fill: '#9E2B25', r: 0.4, stroke: '#000000', sw: 0.2 }) +
  each(count, (i) => {
    const up = on & (1 << i)
    return (
      box(x + 0.8 + i * 1.9, y + 0.8, 1.2, 3.4, { fill: '#2A0E0C' }) +
      box(x + 0.8 + i * 1.9, y + (up ? 0.8 : 2.6), 1.2, 1.6, { fill: '#F1EFEA' })
    )
  })

const cp1h: Template = (s) => {
  const { w, h, model, param } = s
  const special = param('line_driver', false)
  return (
    cpBrick(s, {
      face: '#383B3F',
      bottom: special
        ? screwBlock(2.5, h - 15.4, 44, 14, '#35566B', '#24404F') + screwBlock(48, h - 15.4, w - 50.5, 14)
        : undefined,
    }) +
    usbDoor(5, 28.4) +
    cover(5, 48, 14.6, 14.6, '#3F4347') +
    label(12.3, 60.6, 'MEMORY', { size: 1.7, color: SOFT, anchor: 'middle' }) +
    digits(40, 29) +
    dial(43, 46, 2.4, -35) +
    analogPlug(48, 43.6) +
    (param('analog', false)
      ? terminals(21.5, 55, 13, { pitch: 2.6, height: 7.8, type: 'plug', color: '#2E6B4A' }) +
        dip(56, 56, 3, 1) +
        label(21.5, 54, 'ANALOG', { size: 1.7, color: SOFT })
      : '') +
    (special ? label(5, h - 18.4, 'LINE DRIVER', { size: 1.7, color: '#8FC0DC' }) : '') +
    optionSlots(w - 13, 27.6, param('option_slots', 2)) +
    expansion(w, model)
  )
}

/** Same outline as CP1E, but a flat face with sharp corners and no raised middle. */
const cp2e: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const slots = param('option_slots', 0)
  const net = portCount(model, 'ethernet')
  const right = w - 5
  const free = right - slots * (OPTION + 1.2)
  const x = portCount(model, 'rs485') ? 66 : 38
  return (
    cpBrick(s, {
      r: 0.6,
      body: '#1F2123',
      face: '#27292C',
      flat: true,
      guard: numbered(w, 8.8, 12.4) + numbered(w, h - 16.4, h - 15),
    }) +
    usbDoor(5, 28.4) +
    each(net, (i) => rj45(5 + i * 15.4, 50, { link: lamps.link, h: 12 })) +
    (net ? label(5, 64.6, net > 1 ? 'ETHERNET 1 / 2' : 'ETHERNET', { size: 1.7, color: SOFT }) : '') +
    cpSerial(model) +
    optionSlots(right, 27.6, slots, '#313438') +
    plate(x + 2, 41, Math.min(free - x - 4, 46), model)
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
  recess(x, y, 14, 7.6, '#101214') +
  box(x + 2, y + 1.7, 10, 4.2, { fill: '#D4D6D3', r: 0.4 }) +
  each(5, (i) => box(x + 3 + i * 1.7, y + 2.7, 0.9, 2.2, { fill: '#6B5B2A' }))

/** Upright 9-pin port, named along its side. */
const uprightPort = (x: number, y: number, length: number) =>
  dsub(x, y, 9, { vertical: true, length }) +
  label(x - 1.2, y + length / 2, 'PORT', { size: 1.9, color: INK, anchor: 'middle', rotate: -90 })

/** 40-pin flat cable connector of the CPUs with built-in inputs and outputs. */
const milConnector = (x: number, y: number, h: number) =>
  recess(x, y, 13, h, '#0E1011') +
  each(2, (i) => box(x + 1.4, i ? y + h - 5.4 : y + 1, 10.2, 4.4, { fill: '#6A7076', r: 0.6 })) +
  box(x + 2.6, y + 6, 7.8, h - 12, { stroke: '#4A4E53', sw: 0.5, r: 0.3 }) +
  each(40, (i) =>
    box(x + 4.2 + (i % 2) * 3.4, y + 7.4 + Math.floor(i / 2) * ((h - 14.4) / 20), 1.2, 1.2, { fill: '#C9A24A' }),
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

/** EtherNet/IP part of a CJ2: display, lamps, node address switches and the port. */
const eipPart = (x: number, on: Lamps, names: string[]) =>
  box(x + 1.6, 2.4, 27.8, 22, { fill: '#131416', r: 0.8, stroke: '#000000', sw: 0.2 }) +
  digits(x + 2.8, 6.4, 9) +
  ledColumn(x + 19.4, 5.4, 3.9, lampRows(names, on, true), { size: 1.9, w: 2, h: 1.3, color: INK }) +
  label(x + 15.5, 29.6, 'NODE No.', { size: 1.9, color: INK, anchor: 'middle' }) +
  each(
    2,
    (i) =>
      disc(x + 9 + i * 13, 37.4, 5.6, { fill: '#23262A', stroke: '#000000', sw: 0.2 }) +
      each(16, (k) => {
        const a = (k * Math.PI) / 8
        return disc(x + 9 + i * 13 + 4.8 * Math.sin(a), 37.4 - 4.8 * Math.cos(a), 0.3, { fill: SOFT })
      }) +
      dial(x + 9 + i * 13, 37.4, 3.7, i * 45) +
      label(x + 9 + i * 13, 46, i ? 'x1' : 'x16', { size: 1.8, color: SOFT, anchor: 'middle' }),
  ) +
  box(x + 4, 50, 23, 7.4, { fill: '#E4E5E2', r: 0.4 }) +
  each(18, (i) => box(x + 6 + i * 1.05, 51.4, i % 3 ? 0.35 : 0.65, 4.6, { fill: '#2B2B2B' })) +
  label(x + 15.5, 65.2, 'EtherNet/IP', { size: 2.3, color: INK, anchor: 'middle' }) +
  rj45(x + 7.8, 67, { link: on.link, w: 15.4, h: 13.6 })

const cj2: Template = ({ w, h, model, lamps, param }) => {
  const net = portCount(model, 'ethernet') > 0
  const cpu = net ? w - 31 : w
  const slim = cpu < 40
  const serial = portCount(model, 'rs232') > 0
  const name = model.name.split('-')
  return (
    sliders(net ? [cpu / 2 - 4.5, w - 20] : [w / 2 - 4.5], h) +
    housing(0, 0, w, h, '#313439', 1) +
    cjHead(cpu, cpu, `${name[0]}-${name.slice(1).join('-')}`, lampRows(param('leds', []), lamps)) +
    (name[2] ? label(15.4, 15.4, name[2], { size: 2.2, color: SOFT }) : '') +
    battery(2.4, 26.6, cpu - 4.8, slim ? 9.4 : 11, '#3E4247') +
    (slim
      ? cfSlot(4, 40, 34) +
        cardLamps(12.4, 40) +
        usb(13.4, 46.4, 'b') +
        label(19.4, 59.6, 'PERIPHERAL', { size: 1.7, color: INK, anchor: 'middle' }) +
        (serial
          ? uprightPort(15.4, 61, 26)
          : cover(12, 61.6, 16.6, 25, '#3E4247') +
            box(14, 64, 12.6, 15, { stroke: '#000000', sw: 0.3, r: 0.6, opacity: 0.45 }) +
            label(20.3, 84, 'OPTION', { size: 1.9, color: SOFT, anchor: 'middle' }))
      : cfSlot(5, 43, 32) +
        cardLamps(14, 43) +
        usb(14, 55, 'b') +
        label(20, 68.4, 'PERIPHERAL', { size: 1.7, color: INK, anchor: 'middle' }) +
        vents(14, 73, 12, 11, 4) +
        uprightPort(32, 53, 31)) +
    (net ? seam(cpu, 1, cpu, h - 1.6) + eipPart(cpu, lamps, param('net_leds', [])) : '')
  )
}

const cs1: Template = ({ w, h, model, lamps, param }) => {
  const [series = '', cpu = ''] = model.name.split('-')
  // BKUP and COMM stand in a second column, next to the last two lamps of the first.
  const leds = lampRows(param('leds', []), lamps)
  const second = (name: string) => name === 'BKUP' || name === 'COMM'
  const style = { size: 2.2, w: 2.4, h: 1.5, color: INK }
  const right = w - 33.6
  return (
    box(w / 2 - 9, -1.6, 18, 3, { fill: '#2A2C2F', r: 0.6 }) +
    housing(0, 0, w, h, '#4B4F54', 1.2) +
    box(2, 2.6, w - 4, 17, { fill: '#1A1C1E', r: 0.8, stroke: '#000000', sw: 0.2 }) +
    label(4.4, 7, 'SYSMAC', { size: 2.1, color: SOFT }) +
    label(4.4, 12, series, { size: 4.6, color: INK, weight: 700 }) +
    label(4.4, 16.4, cpu, { size: 3.2, color: INK }) +
    ledColumn(
      w - 36,
      5.4,
      3.9,
      leds.filter(([name]) => !second(name)),
      style,
    ) +
    ledColumn(
      w - 18,
      13.2,
      3.9,
      leds.filter(([name]) => second(name)),
      style,
    ) +
    battery(2.6, 22, w - 26, 16, '#575C61') +
    recess(w - 21.4, 22, 18.8, 16, '#33363A') +
    dip(w - 20, 27.4, 8, 0) +
    recess(2.6, 41, w - 5.2, 18.6, '#33363A') +
    cardLamps(6, 44.6, false) +
    button(21, 43.2, 6.4, 6, '#6A7076') +
    cardSlot(5, 53, { w: 44, h: 4 }) +
    button(51.6, 52, 7, 6, '#5C6166') +
    label(55, 49.8, 'EJECT', { size: 1.7, color: SOFT, anchor: 'middle' }) +
    (param('inner_board', true)
      ? cover(2.6, 63, 24, 55, '#575C61') + label(5, 69, 'OPEN', { size: 2.4, color: INK }) + vents(6, 78, 17, 32, 9)
      : '') +
    peripheral(right + 9, 66) +
    label(right + 16, 77, 'PERIPHERAL', { size: 2, color: INK, anchor: 'middle' }) +
    dsub(right, 96, 9, { length: 31 }) +
    label(right + 15.5, 112, 'PORT', { size: 2.2, color: INK, anchor: 'middle' }) +
    seam(right - 2, 86, w - 3, 86) +
    screw(w / 2, h - 5.4, 2.6)
  )
}

/** The program talks to a controller over EtherNet/IP. It knows nothing about the EtherCAT side. */
const portLamps = (name: string, on: Lamps): Lamps => (name.includes('EtherCAT') ? { ...on, link: false } : on)

/** Name of a port over the socket and its three lamps to the left of it. */
const namedPort = (x: number, y: number, name: string, leds: string[], on: Lamps, lamps = 22) => {
  const [port = '', bus = ''] = name.split(' ')
  const lit = portLamps(name, on)
  return (
    label(x - lamps, y - 1.6, port, { size: 1.9, color: SOFT }) +
    label(x - lamps + 9, y - 1.6, bus, { size: 2.3, color: INK, weight: 600, max: lamps + 5 }) +
    rj45(x, y, { link: lit.link, h: 12.6 }) +
    ledColumn(x - lamps + 1.2, y + 2, 3.8, lampRows(leds, lit, true), {
      size: 1.9,
      w: 2.2,
      h: 1.4,
      color: INK,
      max: lamps - 5,
    })
  )
}

const portNames = (model: Model) => model.ports.filter((p) => p.kind === 'ethernet').map((p) => p.label)

const nj: Template = ({ w, h, model, lamps, param }) => {
  const net = param<string[]>('net_leds', [])
  return (
    sliders([10, w - 19], h) +
    housing(0, 0, w, h, NJ, 1.2) +
    // Glossy front with the lighter column that carries the ports.
    box(43, 1.4, w - 44.4, h - 3, { fill: '#2B2E32', r: 0.8 }) +
    label(4, 6, 'SYSMAC', { size: 2, color: SOFT }) +
    label(4, 11.8, param('series_text', model.name), { size: 5.4, color: INK, weight: 700, max: 24 }) +
    ledColumn(29.4, 4.8, 3.6, lampRows(param('leds', []), lamps), {
      size: 1.8,
      w: 2.2,
      h: 1.4,
      color: INK,
      max: 10,
    }) +
    cover(3, 24, 37, 20, '#33363A', 0.8) +
    box(6, 36.6, 31, 4, { stroke: '#0A0B0C', sw: 0.3, r: 0.4 }) +
    label(6, 30.4, 'SD', { size: 3.4, color: INK, weight: 600 }) +
    path('M31.6 31h4l-2 -3z', { fill: SOFT }) +
    button(4, 47.4, 7, 5, '#5C6166') +
    label(12.6, 50.8, 'SD PWR', { size: 1.8, color: SOFT }) +
    dip(28, 47.4, 5, 0) +
    battery(3, 56, 37, 29, '#33363A') +
    box(6, 76, 31, 5, { fill: '#25282B', r: 0.6 }) +
    usb(w - 18, 5, 'b') +
    label(w - 20, 11.6, 'PERIPHERAL', { size: 1.9, color: INK, anchor: 'end' }) +
    portNames(model)
      .map((name, i) => seam(44, 20 + i * 34, w - 2, 20 + i * 34) + namedPort(w - 19.4, 32 + i * 34, name, net, lamps))
      .join('')
  )
}

/* ---------- NX and NY ---------- */

/** Removable screwless block: a round wire hole and a flat release slot for each terminal. */
function springBlock(x: number, y: number, w: number, h: number, columns: number, rows: number) {
  const px = w / columns
  const py = h / rows
  const r = Math.min(px * 0.27, py * 0.2)
  return (
    box(x + 0.3, y + 0.5, w, h, { fill: '#000000', r: 0.6, opacity: 0.3 }) +
    box(x, y, w, h, { fill: '#44484D', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    each(rows * columns, (i) => {
      const cx = x + ((i % columns) + 0.5) * px
      const cy = y + Math.floor(i / columns) * py
      return (
        disc(cx, cy + py * 0.68, r, { fill: '#0D0F10' }) +
        box(cx - r, cy + py * 0.16, r * 2, py * 0.2, { fill: '#8B9197', r: 0.3 })
      )
    }) +
    each(rows - 1, (i) => line(x + 0.6, y + (i + 1) * py, x + w - 0.6, y + (i + 1) * py, '#000000', 0.25, 0.5))
  )
}

/** On NX1P2 the contact number itself is the lamp. */
const contactRow = (x: number, y: number, count: number, tag: 'IN' | 'OUT') =>
  label(x - 1.4, y + 0.8, tag, { size: 1.9, color: SOFT, anchor: 'end' }) +
  each(count, (i) => {
    const cx = x + i * 3.3 + Math.floor(i / 8) * 2 + 1.5
    const io: Terminal = [tag === 'IN' ? 'in' : 'out', i]
    const color = terminalLit(io) ? LED.yellow : '#747A80'
    return terminalLamp(
      io,
      box(cx - 1.45, y - 1.5, 2.9, 3, { fill: '#17191B', r: 0.3 }) +
        label(cx, y + 0.75, String(i).padStart(2, '0'), { size: 1.9, color, anchor: 'middle' }),
    )
  })

const END = 12
/** Bus end cover, a separate part on the right of an NX rack. */
const endCover = (x: number, h: number) =>
  housing(x, 0, END, h, '#34373B', 1) +
  box(x + 2.4, 8, END - 4.8, h - 16, { stroke: '#000000', sw: 0.3, r: 0.8, opacity: 0.4 }) +
  each(2, (i) => box(x + 3.6, i ? h - 6 : 3, END - 7.2, 2.6, { fill: '#17191B', r: 0.4 }))

const sdDoor = (x: number, y: number, w: number, h: number) =>
  cover(x, y, w, h, '#383B40', 0.8) +
  label(x + 3, y + 6, 'SD', { size: 3.4, color: INK, weight: 600 }) +
  group(x + w - 7, y + 6, path('M0 0h4l-2 -3z', { fill: SOFT })) +
  box(x + 3, y + h - 7, w - 6, 3.4, { fill: '#1A1C1E', r: 0.5 })

const nx1p: Template = ({ w, h, model, lamps, param }) => {
  const cpu = w - END
  const slots = param('option_slots', 1)
  const ports = portNames(model)
  const net = param<string[]>('net_leds', [])
  const style = { size: 1.8, w: 2.2, h: 1.4, color: INK, max: 9 }
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NX, 1) +
    seam(1, 26.4, cpu - 1, 26.4) +
    seam(1, 74.6, cpu - 1, 74.6) +
    sdDoor(3.4, 3, 24, 21.6) +
    springBlock(31, 3, cpu - 35, 21, Math.round((cpu - 35) / 5.9), 2) +
    contactRow(38, 29.4, model.digital_inputs ?? 0, 'IN') +
    label(4.4, 38.6, 'NX1P2', { size: 4.8, color: INK, weight: 700 }) +
    label(22, 38.6, model.name.split('-')[1] ?? '', { size: 2.4, color: SOFT }) +
    ledColumn(6, 46.6, 4, lampRows(param('leds', []), lamps), style) +
    ports
      .map(
        (name, i) =>
          label(18 + i * 14, 44.4, name.split(' ')[0] ?? '', { size: 1.8, color: SOFT }) +
          ledColumn(19.2 + i * 14, 46.6, 4, lampRows(net, portLamps(name, lamps), true), style),
      )
      .join('') +
    cover(4.4, 62, 18, 10, '#383B40', 0.8) +
    label(13.4, 68, 'BATTERY', { size: 1.9, color: SOFT, anchor: 'middle' }) +
    optionSlots(cpu - 5, 33.6, slots, '#3A3D42') +
    ports
      .map((name, i) => {
        const [port = '', bus = ''] = name.split(' ')
        return (
          rj45(5 + i * 16.4, 80.4, { link: portLamps(name, lamps).link, h: 12.6 }) +
          label(5 + i * 16.4, 78.8, port, { size: 1.9, color: INK }) +
          label(5 + i * 16.4, 95.8, bus, { size: 1.9, color: SOFT, max: 14 })
        )
      })
      .join('') +
    contactRow(47, 77.6, model.digital_outputs ?? 0, 'OUT') +
    springBlock(41, 80.4, cpu - 45, 16.4, Math.round((cpu - 45) / 5.9), 2)
  )
}

const nx102: Template = ({ w, h, model, lamps, param }) => {
  const cpu = w - END
  const net = param<string[]>('net_leds', [])
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NJ, 1) +
    label(4, 9, 'NX102', { size: 5.4, color: INK, weight: 700 }) +
    label(4, 12.8, model.name.split('-')[1] ?? '', { size: 2.4, color: SOFT }) +
    ledColumn(6, 16.4, 3.2, lampRows(param('leds', []), lamps), { size: 1.9, w: 2.2, h: 1.4, color: INK }) +
    sdDoor(29, 4, cpu - 32.4, 30) +
    seam(1, 36.4, cpu - 1, 36.4) +
    portNames(model)
      .map(
        (name, i) =>
          (i ? line(3, 36.2 + i * 20.4, 41, 36.2 + i * 20.4, '#50555A', 0.25) : '') +
          namedPort(26.4, 41.6 + i * 20.4, name, net, lamps),
      )
      .join('') +
    springBlock(44.4, 40, 12.6, 54, 2, 4)
  )
}

const nx502: Template = ({ w, h, model, lamps, param }) => {
  const cpu = w - END
  const net = param<string[]>('net_leds', [])
  return (
    endCover(cpu, h) +
    housing(0, 0, cpu, h, NJ, 1) +
    label(4.6, 9.6, 'NX502', { size: 6, color: INK, weight: 700 }) +
    label(4.6, 13.6, model.name.split('-')[1] ?? '', { size: 2.6, color: SOFT }) +
    ledColumn(6.6, 18.4, 3.7, lampRows(param('leds', []), lamps), { size: 2.1, w: 2.4, h: 1.5, color: INK }) +
    recess(27, 4, 58, 34, '#131517') +
    vents(29, 6.4, 54, 31, 8, { color: '#5B6066' }) +
    sdDoor(90, 4, cpu - 94, 34) +
    cover(4, 42, 99, 24, '#2F3236', 1) +
    vents(8, 45.4, 91, 18, 30, { vertical: true }) +
    portNames(model)
      .map(
        (name, i) =>
          (i ? line(2 + i * 34, 70, 2 + i * 34, h - 4, '#50555A', 0.25) : '') +
          namedPort(20.8 + i * 34, 78, name, net, lamps, 17.2),
      )
      .join('') +
    springBlock(107, 42, 12.6, 54, 2, 4)
  )
}

const nx701: Template = ({ w, h, model, lamps, param }) => {
  const names = param<string[]>('leds', [])
  const net = param<string[]>('net_leds', [])
  const ports = portNames(model)
  const style = { size: 1.9, w: 2.4, h: 1.5, color: INK }
  // PORT1 and PORT2 stand below each other, PORT3 has the right half.
  const place = [
    [18, 45.6],
    [18, 55.6],
    [70, 45.6],
  ]
  const socket = [9, 33, w - 50]
  return (
    each(2, (i) => box(i ? w - 34 : 22, -1.8, 12, 3, { fill: METAL, r: 0.6, stroke: '#000000', sw: 0.2 })) +
    housing(0, 0, w, h, NJ, 1) +
    recess(w * 0.34, 1.4, w * 0.27, 8.4, '#0F1112') +
    vents(w * 0.34 + 1.4, 2.8, w * 0.27 - 2, 6, 14, { vertical: true, color: '#7A8086' }) +
    dip(5, 3, 8, 0) +
    cover(w * 0.64, 1.8, 12, 7.6, '#383B40', 0.6) +
    cardSlot(w - 32, 4, { w: 26, h: 3 }) +
    seam(1, 12.4, w - 1, 12.4) +
    label(6, 22, 'NX701', { size: 6.6, color: INK, weight: 700 }) +
    label(30, 22, model.name.split('-')[1] ?? '', { size: 3, color: SOFT }) +
    each(2, (i) => vents(i ? w - 11 : 4, 28, 7, 38, 9, { color: '#5B6066' })) +
    box(14, 26, w - 28, 42, { fill: '#131416', r: 1.2, stroke: '#000000', sw: 0.2 }) +
    names
      .map((name, i) => {
        const [row] = lampRows([name], lamps)
        return ledColumn(18 + (i % 3) * 22, 31 + Math.floor(i / 3) * 5, 1, [row!], style)
      })
      .join('') +
    line(16, 40.2, w - 16, 40.2, '#50555A', 0.25) +
    ports
      .map((name, i) => {
        const [x = 18, y = 45] = place[i] ?? []
        const [port = '', bus = ''] = name.split(' ')
        return (
          label(x - 1, y, port, { size: 2, color: SOFT }) +
          label(x + 8.4, y, bus, { size: 2.2, color: INK, weight: 600 }) +
          lampRows(net, portLamps(name, lamps), true)
            .map((row, k) => ledColumn(x + k * 15, y + 3.6, 1, [row], style))
            .join('')
        )
      })
      .join('') +
    ports
      .map((name, i) => {
        const x = socket[i] ?? 9
        return (
          recess(x - 2, 74, 20, 21, '#2B2E32') +
          label(x + 8, 78, name.split(' ')[0] ?? '', { size: 2.2, color: INK, anchor: 'middle' }) +
          rj45(x, 79.6, { link: portLamps(name, lamps).link, w: 16, h: 14 })
        )
      })
      .join('')
  )
}

/** DVI-I socket: 24 pins and the analog cross. */
const dvi = (x: number, y: number) =>
  box(x, y, 39, 14, { fill: '#AEB6BB', r: 1, stroke: '#000000', sw: 0.25 }) +
  each(2, (i) => disc(i ? x + 36 : x + 3, y + 7, 1.9, { fill: '#8C959B', stroke: '#000000', sw: 0.2 })) +
  box(x + 6.4, y + 2.4, 26.2, 9.2, { fill: '#E9EAE6', r: 0.8, stroke: '#4A4E53', sw: 0.4 }) +
  each(24, (i) => box(x + 8 + (i % 8) * 2, y + 3.9 + Math.floor(i / 8) * 2.4, 1.1, 1.1, { fill: '#2B2B2B' })) +
  path(`M${x + 25.4} ${y + 7}h5.4M${x + 28.1} ${y + 4.2}v5.6`, { stroke: '#2B2B2B', sw: 0.5 })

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
  const mid = 56
  const names = param<string[]>('leds', [])
  return (
    housing(0, 0, w, h, '#A9ADB0', 1.6) +
    each(2, (i) => box(i ? w - 1 : -2, h - 16, 3, 9, { fill: '#8D9296', r: 0.5 })) +
    vents(6, 2.4, w - 12, 13, 46, { vertical: true, color: '#3A3F43' }) +
    box(5, 19, w - 10, h - 24, { fill: '#C3C6C8', r: 1, stroke: '#5E6468', sw: 0.3 }) +
    disc(16, 30, 5, { fill: '#8D9296', stroke: '#2B2B2B', sw: 0.3 }) +
    path('M16 26.6v3.4M13.9 28.1a2.9 2.9 0 1 0 4.2 0', { stroke: '#2B2B2B', sw: 0.7 }) +
    lampRows(names, lamps)
      .map(
        ([name, lit, color], i) =>
          led(29 + i * 13, 28.4, lit, color, { r: 1.3 }) +
          label(29 + i * 13, 34.4, name, { size: 2.6, color: PRINT, anchor: 'middle' }),
      )
      .join('') +
    label(w - 11, 31.6, model.name, { size: 5, color: PRINT, anchor: 'end', weight: 600 }) +
    seam(8, 40, w - 8, 40) +
    terminals(12, mid, 3, { pitch: 7, height: 15, type: 'plug', color: '#2E6B4A' }) +
    label(12, mid - 2, '24 VDC', { size: 2.5, color: PRINT }) +
    terminals(41, mid, 5, { pitch: 4.6, height: 13, type: 'plug', color: '#2B2D30' }) +
    label(41, mid - 2, 'I/O', { size: 2.5, color: PRINT }) +
    each(portCount(model, 'rs232'), () => dsub(72, mid, 9, { male: true })) +
    label(72, mid - 2, 'OPTION', { size: 2.5, color: PRINT }) +
    each(param('dvi', 0), () => dvi(113, mid)) +
    label(113, mid - 2, 'DVI-I', { size: 2.5, color: PRINT }) +
    each(portCount(model, 'usb_a'), (i) => usb(160 + (i % 2) * 16, mid - 3 + Math.floor(i / 2) * 10, 'a')) +
    label(160, mid - 5, 'USB', { size: 2.5, color: PRINT }) +
    each(
      portCount(model, 'ethernet'),
      (i) =>
        rj45(202 + i * 23, mid - 1, { link: lamps.link, w: 17, h: 15 }) +
        label(202 + i * 23, mid - 3, `LAN ${i + 1}`, { size: 2.5, color: PRINT }),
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
