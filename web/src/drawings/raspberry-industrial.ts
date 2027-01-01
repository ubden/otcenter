/**
 * Industrial computers around a Raspberry Pi module: housed, for the cabinet or the wall.
 * Every front is measured from the pictures of its manufacturer. Sockets that point up or
 * down show only their edge, as they look from the front of the cabinet.
 */
import type { Pin } from '../api/types.ts'
import {
  box,
  contacts,
  disc,
  each,
  group,
  housing,
  label,
  led,
  line,
  type PartKind,
  part,
  path,
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  type Template,
  type TextStyle,
  usb,
} from './kit.ts'
import { pinTitle } from './pcb.ts'

/** A contact as the front shows it; devices without pins in the library give only names. */
type Contact = Pick<Pin, 'name'> & Partial<Pin>

const rowOf = (s: Scene, start: string): Contact[] => s.model.pins.find((r) => r.id.startsWith(start))?.pins ?? []
const nameOf = (p: Contact) => pinTitle({ number: 0, kind: 'signal', ...p } as Pin)
const contact = (p: Contact, art: string) => part('pin', art, nameOf(p))

const HOLE = '#0A0D0E'
const GOLD = '#D9B45B'

const seat = (cx: number, cy: number, r: number) => disc(cx, cy, r + 0.25, { fill: '#000000', opacity: 0.55 })
const head = (cx: number, cy: number, r: number, turn: number) =>
  disc(cx, cy, r, { fill: '#A9B1B6', stroke: '#000000', sw: 0.15 }) +
  group(cx, cy, box(-r * 0.85, -r * 0.14, r * 1.7, r * 0.28, { fill: '#39424A' }), turn)
const slotted = (cx: number, cy: number, r: number, turn = -30) => seat(cx, cy, r) + head(cx, cy, r, turn)
/** Opening for a wire, and the dark of its inside. */
const opening = (x: number, y: number, w: number, h: number) => box(x, y, w, h, { fill: HOLE, r: 0.2 })
const dark = (x: number, y: number, w: number, h: number) => opening(x + 0.15, y + 0.15, w - 0.3, h - 0.3)

/** Plug-in terminal, lying: one screw and one wire opening for each contact. */
function plug(
  pins: Contact[],
  at: { x: number; y: number; w: number; h: number; xs: number[]; screw: number; wire: number; r?: number },
  name = '',
) {
  const r = at.r ?? 1.7
  const up = at.wire < at.screw
  return (
    box(at.x, at.y, at.w, at.h, { fill: '#1D2124', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(at.x + 0.3, at.y + 0.3, at.w - 0.6, 0.35, { fill: '#FFFFFF', opacity: 0.2 }) +
    contacts(
      pins.map(nameOf),
      at.xs.map((x, i) => [
        seat(x, at.screw, r) +
          opening(x - 1.2, at.wire - 0.55, 2.4, 1.1) +
          box(x - 1.2, at.wire + (up ? 0.55 : -0.8), 2.4, 0.25, { fill: '#FFFFFF', opacity: 0.18 }),
        head(x, at.screw, r, i % 2 ? 20 : -35) + dark(x - 1.2, at.wire - 0.55, 2.4, 1.1),
      ]),
      name,
    )
  )
}

/** Ethernet socket turned by a quarter: `across` is its height, `along` its width. */
function jack(
  x: number,
  y: number,
  across: number,
  along: number,
  s: { latch: 'left' | 'right'; greenOnTop: boolean; link: boolean; shell?: string },
) {
  const cw = s.greenOnTop
  const flip = (s.latch === 'left') !== cw
  const art = rj45(0, 0, { w: along, h: across, link: s.link, flip, shell: s.shell ?? '#AEB5BA' })
  return cw ? group(x + across, y, art, 90) : group(x, y + along, art, -90)
}

/** Two USB sockets in one shell, side by side and standing, or above each other and lying. */
function usbPair(x: number, y: number, w: number, h: number, tongue: string, lying = false) {
  const one = (i: number) => {
    const [cw, ch] = lying ? [w - 1.6, h / 2 - 1.6] : [w / 2 - 1.8, h - 1.6]
    const cx = lying ? x + 0.8 : x + 0.9 + i * (w / 2)
    const cy = lying ? y + 0.8 + i * (h / 2) : y + 0.8
    return part(
      'usb_a',
      box(cx, cy, cw, ch, { fill: HOLE, r: 0.3, stroke: '#7E878D', sw: 0.25 }) +
        (lying
          ? box(cx + 1.4, cy + ch * 0.5, cw - 2.8, ch * 0.32, { fill: tongue })
          : box(cx + cw * 0.5, cy + 1.4, cw * 0.32, ch - 2.8, { fill: tongue })) +
        each(4, (k) =>
          lying
            ? box(cx + 2.4 + (k * (cw - 5.6)) / 3, cy + ch * 0.5, 0.8, ch * 0.14, { fill: GOLD })
            : box(cx + cw * 0.5, cy + 2.4 + (k * (ch - 5.6)) / 3, cw * 0.14, 0.8, { fill: GOLD }),
        ),
    )
  }
  return box(x, y, w, h, { fill: '#B4BBC0', r: 0.5, stroke: '#000000', sw: 0.25 }) + one(0) + one(1)
}

/**
 * Shadow of the housing alone, for devices whose plugs stand out over it. Black by its name, because
 * `bodyColor` takes the largest area with a number for the colour of the sides.
 */
function shadow(s: Scene, w: number, h: number, r: number) {
  s.shadow = { top: s.h, r: 0 }
  return box(0.8, 1.4, w, h, { fill: 'black', r, opacity: 0.18 })
}

/** Antenna socket seen from the front. */
const sma = (cx: number, cy: number, r: number) =>
  part(
    'connector',
    disc(cx, cy, r, { fill: GOLD, stroke: '#6E5A26', sw: 0.2 }) +
      disc(cx, cy, r * 0.78, { stroke: '#8A6E2C', sw: 0.25 }) +
      disc(cx, cy, r * 0.6, { fill: '#22282C' }) +
      disc(cx, cy, r * 0.2, { fill: '#F3DFA2' }),
    'Antenna',
  )

/** Edge of a socket whose opening points up or down. `out` is how far its shell stands out. */
function mouth(kind: PartKind, x: number, y: number, w: number, face: 'up' | 'down', name: string, out = 0.6) {
  const top = face === 'up' ? y - out : y - 1.1
  return part(
    kind,
    box(x - 0.4, face === 'up' ? y : y - 1.5, w + 0.8, 1.5, { fill: '#000000', opacity: 0.45, r: 0.3 }) +
      box(x, top, w, out + 1.1, { fill: '#B4BBC0', r: 0.25, stroke: '#000000', sw: 0.2 }) +
      box(x + 0.8, face === 'up' ? top : top + out + 0.7, w - 1.6, 0.4, { fill: '#1B2023' }),
    name,
  )
}

/** Two-dimensional code of the type label, as an even pattern without content. */
const code = (x: number, y: number, w: number, h: number, ink: string) => {
  const [cols, rows] = [Math.round(w / 0.75), Math.round(h / 0.75)]
  const [dx, dy] = [w / cols, h / rows]
  return (
    box(x, y, dx * 0.8, h, { fill: ink }) +
    box(x, y + h - dy * 0.8, w, dy * 0.8, { fill: ink }) +
    each(rows - 1, (r) =>
      each(cols - 1, (c) =>
        (r * 7 + c * 5 + r * c) % 3 === 0 ? box(x + (c + 1) * dx, y + r * dy, dx, dy, { fill: ink }) : '',
      ),
    )
  )
}

/** Signs printed next to terminals; not every font has them. */
const SIGN = {
  ground: 'M0 -1V0.7M-0.9 0.7H0.9',
  earth: 'M0 -1.1V0M-1 0H1M-0.6 0.5H0.6M-0.25 1H0.25',
  /** Contact of a relay. */
  relay: 'M-2.4 0H-1M-1 0L0.9 -0.9M1 0H2.4',
  power: 'M0 -1.2V-0.1M-0.7 -0.8A1 1 0 1 0 0.7 -0.8',
} as const
const sign = (kind: keyof typeof SIGN, x: number, y: number, ink: string) =>
  group(x, y, path(SIGN[kind], { stroke: ink, sw: 0.32 }))

// KUNBUS Revolution Pi

const CAP = '#D5D8D8'
const PRINT = '#7A3324'
/** Window of a lamp that is off. */
const DARK = '#3A3E44'

/** Print of a terminal on the front: ground and earth stand as signs. */
const printed = (name: string, x: number, y: number, ink: string, size = 1.8) =>
  name === 'GND' || name === 'ground'
    ? sign('ground', x, y, ink)
    : name === 'FE'
      ? sign('earth', x, y, ink)
      : /^(NC|·)$/.test(name) || !name
        ? ''
        : label(x, y + size * 0.36, name, { size, color: ink, anchor: 'middle', weight: 600 })

/** Line that holds the terminals of one plug together, with its name in the middle. */
function bracket(x0: number, x1: number, foot: number, level: number, name: string) {
  const mid = (x0 + x1) / 2
  const half = name.length * 0.62 + 0.8
  return (
    path(`M${x0} ${foot}V${level}H${mid - half}M${mid + half} ${level}H${x1}V${foot}`, { stroke: PRINT, sw: 0.3 }) +
    label(mid, level + 0.7, name, { size: 1.9, color: PRINT, anchor: 'middle', weight: 600 })
  )
}

const print = (x: number, y: number, text: string, size: number, s: TextStyle = {}) =>
  label(x, y, text, { size, color: PRINT, ...s })

/** Orange front between two light grey ends; `knobs` are the rail clips on top: place, width, colour. */
function revpi(s: Scene, color: string, knobs: [x: number, w?: number, fill?: string][]) {
  const { w, h } = s
  s.shadow = { top: 0, r: 1.2 }
  return (
    knobs
      .map(([x, wide = 5.2, fill = '#22272B']) => box(x, -1.6, wide, 2, { fill, r: 0.5, stroke: '#000000', sw: 0.15 }))
      .join('') +
    housing(0, 0, w, h, CAP, 1.2) +
    box(0.35, 3.5, w - 0.7, h - 7, { fill: color }) +
    box(0.35, 3.5, 0.5, h - 7, { fill: '#FFFFFF', opacity: 0.2 }) +
    box(w - 0.95, 3.5, 0.6, h - 7, { fill: '#000000', opacity: 0.16 })
  )
}

/** Empty opening at the end of the housing, as deep as a plug. */
const bay = (x: number, y: number, w: number, h: number) =>
  recess(x, y, w, h, '#9EA5A9', 0.5) +
  box(x, y, 0.9, h, { fill: '#000000', opacity: 0.4 }) +
  box(x + w - 0.9, y, 0.9, h, { fill: '#000000', opacity: 0.4 }) +
  box(x + 0.9, y, w - 1.8, 1.6, { fill: '#000000', opacity: 0.22 })

/** Light bar of three lamps; `gap` parts it into three windows. */
function lightBar(x: number, y: number, h: number, names: string[], s: Scene, side: 'left' | 'right', gap = 0) {
  const step = h / 3
  const tx = side === 'left' ? x + 1.6 : x - 1.6
  return names
    .map((name, i) => {
      const cy = y + step * (i + 0.5)
      const text = name === 'Power' ? 'PWR' : name
      return (
        led(x, cy, text === 'PWR' && s.lamps.power, 'green', { w: 1.5, h: step - gap - 0.05, off: DARK, name }) +
        print(tx, cy + 0.75, name, 2.1, { anchor: side === 'left' ? 'start' : 'end', weight: 600 })
      )
    })
    .join('')
}

const title = (x: number, y: number, name: string) =>
  print(x, y, 'REVOLUTION PI', 3, { anchor: 'middle', weight: 700, max: 23.4 }) +
  print(x, y + 3.1, name, 2.4, { anchor: 'middle', weight: 600 })

const blueprint = {
  /** Type label data that every device of the series carries. */
  mac: (x: number, y: number, names: string[]) =>
    names.map((name, i) => print(x, y + i * 2.8, `MAC ${name}`, 1.9)).join(''),
}

const connect: Template = (s) => {
  const face = s.param<string>('face', '5')
  const on = s.lamps.link
  const x4 = rowOf(s, 'X4')
  const head = (color: string, right?: string) => revpi(s, color, [[3.2], [36.5, 5.2, right]])
  const arc = path('M19 0.3Q24 4 29 0.3Z', { fill: '#22272B' })
  const row = (pins: Contact[], xs: number[], y: number) =>
    pins.map((p, i) => printed(p.name, xs[i]!, y, PRINT)).join('')

  if (face === 's') {
    const [x2, bus] = [rowOf(s, 'X2'), rowOf(s, 'RS485')]
    return (
      head('#F06000', '#B9BDBE') +
      arc +
      part('hdmi', bay(2, 0.4, 20, 9.8), 'X1 HDMI') +
      plug(x2, { x: 22.3, y: 0.8, w: 21, h: 9.6, xs: [24.9, 30, 35.3, 40.2], screw: 6.2, wire: 2.1 }) +
      bracket(1.2, 21.6, 11, 13.4, 'X1 HDMI') +
      bracket(22.7, 43.6, 11, 13.4, 'X2') +
      sign('ground', 25.6, 12, PRINT) +
      printed('IN', 30, 12, PRINT) +
      sign('relay', 35.7, 12.4, PRINT) +
      printed('OUT', 40.6, 12, PRINT) +
      lightBar(2.8, 14.2, 8.4, ['PWR', 'A1', 'A2'], s, 'left') +
      lightBar(42.2, 14.2, 8.4, ['WD', 'REL', 'A3'], s, 'right') +
      title(22.4, 18.4, 'RevPi Connect S') +
      jack(5.9, 25.9, 14, 18, { latch: 'left', greenOnTop: true, link: on }) +
      jack(25, 25.9, 14, 18, { latch: 'right', greenOnTop: false, link: on }) +
      print(3.3, 35.8, 'A', 2.6, { anchor: 'middle', weight: 700 }) +
      print(41.6, 35.8, 'B', 2.6, { anchor: 'middle', weight: 700 }) +
      usb(5.4, 46.3, 'micro', true) +
      print(15.5, 48.2, 'MAC ADD:', 1.9) +
      print(15.5, 50.9, 'A', 1.9) +
      print(15.5, 53.7, 'B', 1.9) +
      disc(41.4, 53.7, 1.3, { fill: '#000000', opacity: 0.18 }) +
      usbPair(5.5, 58, 16.6, 15.5, '#E9ECEE') +
      box(30.3, 57.8, 9.8, 17.3, { fill: '#1D2124', r: 0.4, stroke: '#000000', sw: 0.2 }) +
      contacts(
        bus.map(nameOf),
        bus.map((_, i) => {
          const y = 61 + i * 3.6
          return [
            box(34.9, y - 1.4, 3.9, 2.8, { fill: '#D9DDDF', r: 0.3, stroke: '#000000', sw: 0.15 }) +
              box(31.1, y - 0.9, 2.8, 1.8, { fill: '#33393D', r: 0.3 }),
            opening(35.6, y - 0.8, 2.5, 1.6) + box(31.3, y - 0.7, 2.4, 1.4, { fill: '#33393D', r: 0.2 }),
          ]
        }),
        'RS485',
      ) +
      bus.map((p, i) => printed(p.name, 42, 61 + i * 3.6, PRINT)).join('') +
      print(28.9, 66.4, 'RS485', 2, { anchor: 'middle', rotate: -90, weight: 600 }) +
      code(1.8, 74.9, 6.1, 6, PRINT) +
      code(31, 76.3, 8.8, 3.8, PRINT) +
      bay(1.8, 85.4, 20.2, 10) +
      bracket(22.9, 43.6, 84.4, 82, 'X4') +
      row(x4, [26.2, 30.4, 35.5, 40.8], 83.8) +
      plug(x4, { x: 23, y: 85.5, w: 20.4, h: 10, xs: [25.6, 30.5, 35.5, 40.3], screw: 90, wire: 94 })
    )
  }

  if (face === '4') {
    const [upper, lower] = [rowOf(s, 'X2, top'), rowOf(s, 'X2, bottom')]
    return (
      head('#F07504') +
      arc +
      part('hdmi', bay(2.5, 0.4, 19.4, 8), 'X1 HDMI') +
      plug(upper, { x: 22.4, y: 0.3, w: 19.8, h: 8.1, xs: [25, 29.9, 34.9, 39.7], screw: 5.5, wire: 1.7 }, 'X2') +
      bracket(22.5, 43.5, 8.8, 11, 'X2') +
      path('M25 8.9V9.4H29.9V8.9', { stroke: PRINT, sw: 0.3 }) +
      sign('ground', 27.4, 10.2, PRINT) +
      printed('N', 35.8, 9.8, PRINT) +
      printed('P', 40.7, 9.8, PRINT) +
      lightBar(2.8, 12.1, 9.9, ['PWR', 'A1', 'A2'], s, 'left', 1.1) +
      lightBar(42.3, 12.1, 9.9, ['A3', 'A4', 'A5'], s, 'right', 1.1) +
      title(22.4, 16.6, 'RevPi Connect 4') +
      box(5, 24.8, 27, 19.3, { fill: '#8E979D', r: 0.5, stroke: '#000000', sw: 0.2 }) +
      jack(5.2, 25.2, 13, 18.5, { latch: 'left', greenOnTop: false, link: on }) +
      jack(18.8, 25.2, 13, 18.5, { latch: 'right', greenOnTop: false, link: on }) +
      print(2.9, 35.9, 'A', 2.6, { anchor: 'middle', weight: 700 }) +
      print(34.1, 35.9, 'B', 2.6, { anchor: 'middle', weight: 700 }) +
      blueprint.mac(5.8, 47.6, ['A', 'B']) +
      usbPair(5.7, 52, 16.5, 16.3, '#2E6FC4') +
      disc(32.5, 60.1, 3.9, { fill: '#1D2124' }) +
      sma(32.5, 60.1, 3) +
      disc(41.8, 54.5, 1.3, { fill: '#000000', opacity: 0.18 }) +
      usb(5.3, 73.5, 'micro', true) +
      code(9.8, 74.2, 6, 6, PRINT) +
      code(33.9, 77.1, 7.4, 4, PRINT) +
      bracket(1.2, 22, 87.2, 84.2, 'X2') +
      sign('relay', 4.6, 86.9, PRINT) +
      printed('OUT', 9, 86.7, PRINT, 1.7) +
      row(lower.slice(2), [14.6, 19.3], 86.7) +
      bracket(23, 43.7, 87.2, 84.2, 'X4') +
      row(x4, [26.2, 30.5, 36, 41.1], 86.7) +
      plug(lower, { x: 2.7, y: 88.2, w: 20, h: 7.5, xs: [5.6, 10.3, 15.3, 20.1], screw: 90.8, wire: 94.6 }) +
      plug(x4, { x: 23, y: 88.2, w: 19.9, h: 7.5, xs: [25.7, 30.6, 35.2, 39.8], screw: 90.8, wire: 94.6 })
    )
  }

  const [x2, can] = [rowOf(s, 'X2'), rowOf(s, 'X3')]
  return (
    head('#EA5B04') +
    arc +
    part('hdmi', bay(1.6, 0.6, 20.6, 9.9), 'X1 HDMI') +
    plug(x2, { x: 22.6, y: 1, w: 20.8, h: 9.8, xs: [25.2, 30, 35.4, 40.4], screw: 6.8, wire: 2.7 }, 'X2 RS485') +
    bracket(1.2, 22, 11, 13.8, 'X1 HDMI') +
    bracket(22.9, 43.8, 11, 13.8, 'X2 RS485') +
    row(x2, [26.2, 30.8, 36.2, 41], 12) +
    lightBar(2.7, 14.7, 8.3, ['PWR', 'A1', 'A2'], s, 'left') +
    lightBar(42.1, 14.7, 8.3, ['A3', 'A4', 'A5'], s, 'right') +
    title(22.4, 18.5, 'RevPi Connect 5') +
    box(4.8, 26.3, 27, 18.2, { fill: '#8E979D', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    jack(5.1, 26.6, 13, 17.6, { latch: 'left', greenOnTop: false, link: on }) +
    jack(18.5, 26.6, 13, 17.6, { latch: 'right', greenOnTop: false, link: on }) +
    print(3, 36.9, 'A', 2.6, { anchor: 'middle', weight: 700 }) +
    print(33.8, 36.9, 'B', 2.6, { anchor: 'middle', weight: 700 }) +
    blueprint.mac(5.8, 48.4, ['A', 'B']) +
    code(29.8, 46.7, 7.8, 3.6, PRINT) +
    usbPair(5.5, 52, 16.5, 15, '#2E6FC4') +
    disc(32.3, 59.5, 5.4, { fill: '#1D2124', stroke: '#000000', sw: 0.2 }) +
    box(29.2, 56.5, 6.2, 6.2, { fill: '#B58F3A', r: 0.4 }) +
    sma(32.3, 59.5, 2.9) +
    print(32.3, 68, 'WLAN | BT', 1.9, { anchor: 'middle' }) +
    disc(41.4, 54.2, 1.3, { fill: '#000000', opacity: 0.18 }) +
    usb(5.4, 70.7, 'c', true) +
    code(26.4, 72.4, 6, 6, PRINT) +
    bracket(1.2, 22, 85, 82.4, 'X3 CAN') +
    row(can, [4.2, 9.2, 14.3, 19.3], 84.4) +
    bracket(22.9, 43.8, 85, 82.4, 'X4 PWR') +
    row(x4, [26.2, 30.6, 36, 41], 84.4) +
    [x4[2], x4[3]]
      .map((p, i) => label(36 + i * 5, 85, p?.name ?? '', { size: 1.7, color: PRINT, anchor: 'middle' }))
      .join('') +
    plug(can, { x: 1.7, y: 86, w: 20.8, h: 9.5, xs: [4.6, 9.9, 15, 19.9], screw: 89.6, wire: 93.9 }, 'X3 CAN') +
    plug(x4, { x: 22.6, y: 86, w: 20.6, h: 9.5, xs: [25.4, 30.5, 35.6, 40.2], screw: 89.6, wire: 93.9 })
  )
}

const core: Template = (s) => {
  const x4 = rowOf(s, 'X4')
  return (
    revpi(s, '#FF6A00', [[3.7], [14]]) +
    part('hdmi', bay(1.5, 0.6, 19.8, 9.7), 'X1 HDMI') +
    seam(11.4, 0.8, 11.4, 10.2) +
    print(3, 13.2, 'X1', 1.9, { rotate: -90, weight: 600 }) +
    lightBar(2.5, 14.5, 8.5, ['PWR', 'A1', 'A2'], s, 'left') +
    box(1.8, 24.8, 1.5, 8.4, { fill: DARK, r: 0.3 }) +
    print(11, 17.6, 'RevPi', 2.9, { weight: 700 }) +
    print(11, 20.6, 'Core S', 2.6, { weight: 700 }) +
    jack(4.4, 25.8, 14.2, 17, { latch: 'right', greenOnTop: true, link: s.lamps.link }) +
    usb(5, 47.1, 'micro', true) +
    print(8.9, 50.8, 'MAC ADD:', 1.9) +
    code(8.9, 51.7, 7.4, 3.2, PRINT) +
    disc(19.6, 54, 1.3, { fill: '#000000', opacity: 0.18 }) +
    usbPair(5, 58.6, 16, 15.4, '#E9ECEE') +
    code(1.8, 76.1, 5.8, 5.7, PRINT) +
    print(3, 85.4, 'X4', 1.9, { rotate: -90, weight: 600 }) +
    printed('24V', 5.6, 84.6, PRINT, 1.6) +
    printed('0V', 9.4, 84.6, PRINT, 1.6) +
    sign('earth', 19.6, 84.4, PRINT) +
    plug(x4, { x: 1.5, y: 86, w: 19.8, h: 9.4, xs: [4.1, 8.9, 14, 18.7], screw: 89.8, wire: 93.9 })
  )
}

/** Expansion modules: 28 spring terminals in two columns, counted from the lower right. */
const revpiIo: Template = (s) => {
  const [io, x2, x4] = [rowOf(s, 'I/O'), rowOf(s, 'X2'), rowOf(s, 'X4')]
  const digital = s.param('face', 'dio') === 'dio'
  const at = (i: number): [number, number] => [i % 2 ? 6.2 : 13.8, 73.8 - Math.floor(i / 2) * 3.523]
  return (
    revpi(s, '#FF6A00', [[6.5, 9.4]]) +
    (digital
      ? plug(x2, { x: 1, y: 1.1, w: 20.4, h: 9.2, xs: [3.6, 8.4, 14, 18.8], screw: 6.6, wire: 2.7 }) +
        print(2.3, 13.4, 'X2', 1.8, { rotate: -90, weight: 600 }) +
        [4.6, 8.6, 13.7, 17.9].map((x, i) => printed(x2[i]?.name ?? '', x, 12.1, PRINT, 1.6)).join('') +
        printed('I', 6.6, 13.9, PRINT, 1.6) +
        printed('O', 15.8, 13.9, PRINT, 1.6)
      : bay(1.5, 0.6, 19.8, 9.7)) +
    lightBar(2, 14.8, 8.1, ['Power', 'OUT', 'IN'], s, 'left') +
    box(1.2, 24.6, 1.5, 8.4, { fill: DARK, r: 0.3 }) +
    print(12.6, 17.6, 'RevPi', 2.9, { weight: 700 }) +
    print(12.6, 20.6, digital ? 'DIO' : 'AIO', 2.7, { weight: 700 }) +
    print(5.9, 25, digital ? 'O2' : '28', 1.7, { anchor: 'middle' }) +
    print(18.3, 25, digital ? 'O1' : '27', 1.7, { anchor: 'middle' }) +
    box(3.2, 25.6, 16.7, 51.2, { fill: '#1D2124', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(4.2, 26, 7.4, 50.2, { fill: '#8E979B' }) +
    box(12, 26, 7.4, 50.2, { fill: '#8E979B' }) +
    io
      .map((p, i) => {
        const [x, y] = at(i)
        return contact(
          p,
          disc(x, y, 1.45, { fill: '#4A5257' }) +
            disc(x, y, 1.15, { fill: HOLE }) +
            box(x + 1.8, y - 1.3, 1.9, 2.6, { fill: '#F07A14', r: 0.3, stroke: '#7A3324', sw: 0.12 }) +
            box(x + 3.8, y - 0.9, 0.9, 1.8, { fill: HOLE, r: 0.15 }),
        )
      })
      .join('') +
    each(13, (i) => line(4.2, 72.04 - i * 3.523, 19.4, 72.04 - i * 3.523, '#000000', 0.12, 0.3)) +
    print(5, 80.4, digital ? 'I2' : '2', 1.7, { anchor: 'middle' }) +
    print(18.6, 80.4, digital ? 'I1' : '1', 1.7, { anchor: 'middle' }) +
    (digital ? print(2.5, 55, 'I 14', 1.5, { rotate: -90 }) + print(2.5, 50.4, 'O 14', 1.5, { rotate: -90 }) : '') +
    code(8.6, 78.2, 5.4, 5.4, PRINT) +
    print(3, 85.6, 'X4', 1.8, { rotate: -90, weight: 600 }) +
    printed('24V', 5.4, 84.6, PRINT, 1.6) +
    printed('0V', 9.2, 84.6, PRINT, 1.6) +
    sign('earth', 19.4, 84.4, PRINT) +
    plug(x4, { x: 1, y: 86, w: 20.4, h: 9.5, xs: [3.6, 8.4, 14, 18.8], screw: 89.9, wire: 94 })
  )
}

/** Spring plug on the edge of the housing: wires enter outside, one lever for each contact. */
function levers(
  pins: Contact[],
  x: number,
  w: number,
  y: number,
  up: boolean,
  xs: number[],
  name: { socket?: string; block?: string } = {},
) {
  const tip = up ? y - 12.8 : y + 12.8
  const body =
    box(x, up ? y - 9.4 : y, w, 9.4, { fill: '#22272A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    box(x, up ? y - 2.2 : y, w, 2.2, { fill: '#000000', opacity: 0.35 })
  return (
    (name.socket ? part('connector', body, name.socket) : body) +
    contacts(
      pins.map(nameOf),
      xs.map((cx) => [
        box(cx - 1.1, up ? tip : y + 8, 2.2, 4.8, { fill: '#2B3035', r: 0.4, stroke: '#000000', sw: 0.2 }) +
          box(cx - 1.05, up ? y - 7.6 : y + 4.2, 2.1, 3.4, { fill: HOLE, r: 0.3 }),
        box(cx - 0.8, up ? tip + 0.4 : y + 11.9, 1.6, 0.5, { fill: '#FFFFFF', opacity: 0.25 }) +
          box(cx - 0.6, up ? y - 7.2 : y + 4.6, 1.2, 0.5, { fill: '#8E979D' }),
      ]),
      name.block,
    )
  )
}

const flat: Template = (s) => {
  // The plugs stand out above and below; the housing is 90 mm high.
  const [w, top, h] = [s.w, s.param('top', 13.4), 90]
  const ink = PRINT
  const p = (x: number, y: number, text: string, size: number, t: TextStyle = {}) =>
    label(x, y, text, { size, color: ink, ...t })
  const lamp = (x: number, y: number, name: string, lit = false) =>
    led(x, y, lit, 'green', { w: 3.2, h: 3.2, off: DARK, name })
  const side = (names: Contact[], xs: number[]) =>
    names.map((q, i) => p(xs[i]! + 0.7, 88.6, q.name, 1.9, { rotate: -90, weight: 600 })).join('')
  const [power, analog, bus, rj14] = [rowOf(s, 'POWER'), rowOf(s, 'ANALOG'), rowOf(s, 'RS485-0'), rowOf(s, 'RS485-1')]
  return group(
    0,
    top,
    shadow(s, w, h, 1.5) +
      [15, 77].map((x) => box(x, -1.8, 13.8, 2.2, { fill: '#22272B', r: 0.4 })).join('') +
      levers(rowOf(s, 'relay'), 5.6, 7.2, 0, true, [7.45, 10.85], { socket: 'Relay output' }) +
      mouth('usb_a', 19.8, 0, 13.4, 'up', 'USB') +
      mouth('ethernet', 39.6, 0, 15.6, 'up', 'LAN 0') +
      mouth('ethernet', 58, 0, 44, 'up', 'LAN 1 / SWITCH') +
      housing(0, 0, w, h, '#F26200', 1.5) +
      box(0.3, 0.3, w - 0.6, 22.3, { fill: '#FFFFFF', opacity: 0.06 }) +
      seam(0.4, 22.6, w - 0.4, 22.6) +
      box(0.3, 68, w - 0.6, 21.6, { fill: '#D25000' }) +
      seam(0.4, 68, w - 0.4, 68) +
      group(9.4, 4.4, path(SIGN.relay, { stroke: ink, sw: 0.32 }), 90) +
      p(26.6, 4.6, 'USB', 2.2, { anchor: 'middle', weight: 600 }) +
      p(47.4, 4.6, 'LAN 0', 2.2, { anchor: 'middle', weight: 600 }) +
      p(80, 4.6, 'LAN 1 / SWITCH', 2.2, { anchor: 'middle', weight: 600 }) +
      part(
        'button',
        path('M73 8.3H83.2Q84.5 8.3 84.5 9.6V12.6Q84.5 13.9 83.2 13.9H73', {
          stroke: '#000000',
          sw: 0.7,
          opacity: 0.5,
        }),
        'Push button',
      ) +
      p(62, 29.8, 'REVOLUTION PI', 5.2, { weight: 700, max: 39.6 }) +
      p(62, 34.2, 'RevPi Flat S', 3.6, { weight: 600 }) +
      lamp(22.6, 37.7, 'Power', s.lamps.power) +
      sign('power', 18.2, 37.8, ink) +
      lamp(22.6, 45.2, 'A1') +
      p(19.6, 46.1, 'A1', 2.4, { anchor: 'end', weight: 600 }) +
      lamp(22.6, 52.8, 'A2') +
      p(19.6, 53.7, 'A2', 2.4, { anchor: 'end', weight: 600 }) +
      ['A3', 'A4', 'A5']
        .map((name, i) => lamp(29.5, 37.7 + i * 7.55, name) + p(32.5, 38.6 + i * 7.55, name, 2.4, { weight: 600 }))
        .join('') +
      part('usb_micro', box(-0.5, 41, 1.3, 7.6, { fill: '#B4BBC0', r: 0.2, stroke: '#000000', sw: 0.2 }), 'micro USB') +
      p(3.4, 49.6, 'Micro USB', 1.9, { rotate: -90 }) +
      box(82, 42.2, 19.5, 6.2, { stroke: ink, sw: 0.25, r: 0.6 }) +
      p(91.8, 44.8, 'Powered by', 1.7, { anchor: 'middle' }) +
      p(91.8, 47.3, 'Raspberry Pi', 2.2, { anchor: 'middle', weight: 600 }) +
      code(5, 59.8, 6.1, 6.1, ink) +
      p(12.2, 61.9, 'Ident. No.', 1.8) +
      p(12.2, 63.9, 'Serial No.', 1.8) +
      p(12.2, 65.9, 'Revision No.', 1.8) +
      code(39.3, 59.8, 6.2, 6.1, ink) +
      ['LAN 0', 'LAN 1', 'WLAN'].map((t, i) => p(46.8, 61.9 + i * 2, `${t}:`, 1.8)).join('') +
      p(101.4, 65.9, 'revolutionpi.com', 2.2, { anchor: 'end' }) +
      p(4.8, 72.3, 'Power Supply 24 V DC', 1.9) +
      p(101.4, 72.3, 'Made in Germany', 1.9, { anchor: 'end' }) +
      [
        [14.2, 'POWER'],
        [34, 'ANALOG'],
        [52, 'RS485-0'],
      ]
        .map(([x, t]) => p(x as number, 79, t as string, 2.1, { anchor: 'middle', weight: 600 }))
        .join('') +
      p(67.6, 88.2, 'RS485-1', 2.1, { anchor: 'middle', weight: 600 }) +
      p(83.8, 88.2, 'WLAN', 2.1, { anchor: 'middle', weight: 600 }) +
      plug(power, { x: 9.4, y: 89.8, w: 10, h: 10.4, xs: [11.9, 17], screw: 94.8, wire: 98.8, r: 1.35 }) +
      levers(analog, 25.6, 17.8, h, false, [27.5, 31, 34.5, 37.95, 41.45]) +
      box(46, 89.8, 13.8, 2.2, { fill: '#1D2124', r: 0.3 }) +
      levers(bus, 47.4, 11, h, false, [49.5, 52.95, 56.4], { block: 'RS485-0' }) +
      side(power, [11.9, 17]) +
      side(analog, [27.5, 31, 34.5, 37.95, 41.45]) +
      side(bus, [49.5, 52.95, 56.4]) +
      mouth('serial', 61.4, h, 12.6, 'down', `RS485-1: ${rj14.map((q) => q.name).join(', ')}`) +
      // Antenna socket
      box(81, 90, 5.7, 4.2, { fill: GOLD, stroke: '#6E5A26', sw: 0.2 }) +
      each(4, (i) => line(81, 90.8 + i * 0.9, 86.7, 90.8 + i * 0.9, '#8A6E2C', 0.25)),
  )
}

/** Names of the terminals of the RevPi Compact, group by group from left to right. */
type Group = [title: string, x0: number, x1: number, names: string[]]

const compact: Template = (s) => {
  const [w, top, h, first, pitch] = [s.w, 10, 90, 35.6, 5.1]
  const ink = '#6B2C1D'
  const p = (x: number, y: number, text: string, size: number, t: TextStyle = {}) =>
    label(x, y, text, { size, color: ink, ...t })
  const groups = (list: Group[], up: boolean) =>
    list
      .map(([name, x0, x1, names]) => {
        const xs = names.map((_, i) => Math.round((x0 + 2.5 + i * pitch) * 100) / 100)
        const pins = s.model.pins.length ? rowOf(s, name) : names.map((n) => ({ name: n }))
        return (
          plug(
            pins,
            up
              ? { x: x0, y: -10, w: x1 - x0, h: 10.4, xs, screw: -4.6, wire: -8.6, r: 1.45 }
              : { x: x0, y: 89.6, w: x1 - x0, h: 10.4, xs, screw: 94.8, wire: 98.7, r: 1.45 },
            name === 'RS485' ? name : '',
          ) +
          names
            .map((n, i) => {
              // Two lines: the letters above the number.
              const [a, b] = n.split(' ')
              const y = up ? 2.6 : 87
              return n === 'FE' || n === 'GND'
                ? sign(n === 'FE' ? 'earth' : 'ground', xs[i]!, y, ink)
                : p(xs[i]!, y + 0.3, a!, 1.7, { anchor: 'middle', weight: 600 }) +
                    p(xs[i]!, y + 2, b ?? '', 1.7, { anchor: 'middle', weight: 600 })
            })
            .join('') +
          path(up ? `M${x0 + 0.6} 5.4V6.9H${x1 - 0.6}V5.4` : `M${x0 + 0.6} 85V83.4H${x1 - 0.6}V85`, {
            stroke: ink,
            sw: 0.3,
          }) +
          p((x0 + x1) / 2, up ? 9.6 : 82.6, name, 2.1, { anchor: 'middle', weight: 600 })
        )
      })
      .join('')
  const upper = s.param<Group[]>('upper', [])
  const lower = s.param<Group[]>('lower', [])
  // Mirrored: the yellow lamp is on the left, the green one on the right.
  const jackAt = (x: number, name: string) =>
    `<g transform="translate(${x + 16} 40.9) scale(-1 1)">${rj45(0, 0, { w: 16, h: 16.6, link: s.lamps.link })}</g>` +
    p(x + 8, 39.1, name, 2.4, { anchor: 'middle', weight: 700 })
  return group(
    0,
    top,
    shadow(s, w, h, 1.5) +
      mouth('hdmi', 9, 0, 15, 'up', 'HDMI') +
      housing(0, 0, w, h, '#FF6A10', 1.5) +
      box(0.3, 14, w - 0.6, 8.7, { fill: '#FFFFFF', opacity: 0.1 }) +
      box(0.3, 67, w - 0.6, 8.9, { fill: '#000000', opacity: 0.08 }) +
      [14, 22.7, 67, 75.9].map((y) => seam(0.4, y, w - 0.4, y)).join('') +
      seam(5.2, 22.7, 5.2, 67) +
      seam(155, 22.7, 155, 67) +
      groups(upper, true) +
      groups(lower, false) +
      p(7.4, 31, 'REVOLUTION PI', 5.2, { weight: 700, max: 38 }) +
      p(7.4, 36, 'RevPi Compact', 3.6, { weight: 600 }) +
      p(153.7, 29.7, 'KUNBUS', 3.4, { anchor: 'end', weight: 700 }) +
      box(7.5, 57.8, 20, 6.2, { stroke: ink, sw: 0.25, r: 0.6 }) +
      p(17.5, 60.4, 'Powered by', 1.7, { anchor: 'middle' }) +
      p(17.5, 62.9, 'Raspberry Pi', 2.2, { anchor: 'middle', weight: 600 }) +
      ['A2', 'A1', 'PWR']
        .map((name, i) => {
          const x = 47.6 + i * 2.6
          return (
            led(x, 55, name === 'PWR' && s.lamps.power, 'green', { r: 0.85, off: DARK, name }) +
            [...name].map((c, k) => p(x, 58.2 + k * 2, c, 1.9, { anchor: 'middle', weight: 600 })).join('')
          )
        })
        .join('') +
      part('button', disc(60.2, 55, 0.5, { fill: HOLE }), 'Reset') +
      box(71.7, 40.1, 33.5, 17.7, { fill: '#6E767B', r: 0.5 }) +
      jackAt(72.2, 'B') +
      jackAt(88.9, 'A') +
      usbPair(111.3, 40.2, 15.4, 16.5, '#E9ECEE', true) +
      usbPair(132.6, 40.2, 15.4, 16.5, '#E9ECEE', true) +
      each(8, (i) =>
        led(first + 0.1 + i * pitch, 70.1, false, 'green', { r: 0.85, off: DARK, name: `Digital input ${7 - i}` }),
      ) +
      each(8, (i) =>
        led(107 + i * pitch, 70.1, false, 'green', { r: 0.85, off: DARK, name: `Digital output ${7 - i}` }),
      ) +
      code(106, 58.6, 6, 6, ink) +
      code(23.4, 82, 6, 6, ink) +
      mouth('usb_micro', 11, h, 7.6, 'down', 'micro USB'),
  )
}

// Seeed Studio

const recomputer: Template = (s) => {
  const { w, h } = s
  s.shadow = { top: 0, r: 1.5 }
  const io = rowOf(s, 'I/O')
  const lamp = (name: string, y: number, lit = false) =>
    led(47.1, y, lit, 'green', { w: 4.8, h: 2.4, off: '#B9BFC9', name }) +
    label(44.9, y + 3.2, name, { size: 1.45, color: '#E3E7EA', weight: 600 })
  const row = (i: number) => 78.7 + i * 3.81
  /** Three contacts of the upper, middle or lower third of a column; the odd ones of the row stand on the left. */
  const block = (third: number, left: 0 | 1, name: string) => {
    const rows = [0, 1, 2].map((i) => third * 3 + i)
    const x = left ? 17.4 : 25.6
    return contacts(
      rows.map((i) => nameOf(io[i * 2 + left]!)),
      rows.map((i) => {
        const y = row(i)
        return [
          disc(x, y, 1.45, { fill: '#1E6E40' }) + box(x + 1.7, y - 1.45, 2.9, 2.9, { fill: '#F08A1D', r: 0.3 }),
          disc(x, y, 1.1, { fill: HOLE }) +
            box(x + 1.7, y - 1.45, 2.9, 2.9, { r: 0.3, stroke: '#7A4A12', sw: 0.12 }) +
            box(x + 2.95, y - 1.45, 0.3, 2.9, { fill: '#9A5610' }),
        ]
      }),
      name,
    )
  }
  const grey = '#5A6167'
  const p = (x: number, y: number, text: string, t: TextStyle = {}) =>
    label(x, y, text, { size: 1.5, color: grey, ...t })
  return (
    box(40, 3, w - 40, h - 6, { fill: '#17191B', r: 0.8, stroke: '#000000', sw: 0.3 }) +
    each(3, (i) => line(46.6 + i * 1.2, 3.4, 46.6 + i * 1.2, h - 3.4, '#3A3F43', 0.3)) +
    box(44.2, 20.4, w - 44.2, 92, { fill: '#17191B' }) +
    // The antenna sockets stand one behind the other on the upper side.
    box(24.2, -1.7, 7, 2, { fill: GOLD, stroke: '#6E5A26', sw: 0.2 }) +
    each(3, (i) => line(24.2, -1.2 + i * 0.5, 31.2, -1.2 + i * 0.5, '#8A6E2C', 0.2)) +
    housing(0, 0, 44, h, '#C6CAD0', 1.5) +
    box(42.4, 0.4, 1.4, h - 0.8, { fill: '#FFFFFF', opacity: 0.55 }) +
    line(0.4, 7, 42.4, 7, '#FFFFFF', 0.4, 0.5) +
    box(7.4, 16.2, 30.8, 100.6, { fill: '#AEB4BB', r: 2, stroke: '#7E858C', sw: 0.3 }) +
    box(10.4, 18.5, 24.9, 95.3, { fill: '#BCC2C8', r: 1, stroke: '#969DA4', sw: 0.2 }) +
    path('M11.4 18.9H34.4V25.8H12.6Z', { fill: '#7AB51D' }) +
    label(23.2, 23.3, 'reComputer R', { size: 2.5, color: '#FFFFFF', anchor: 'middle', weight: 600, max: 19.6 }) +
    jack(15.4, 27, 13.8, 17, { latch: 'left', greenOnTop: false, link: s.lamps.link }) +
    jack(15.4, 46.5, 13.8, 17, { latch: 'left', greenOnTop: false, link: s.lamps.link }) +
    p(13.6, 35.5, 'ETH0', { rotate: -90, anchor: 'middle' }) +
    p(13.6, 55, 'ETH1', { rotate: -90, anchor: 'middle' }) +
    p(32.6, 35.5, '1000M', { rotate: -90, anchor: 'middle' }) +
    p(32.6, 55, '100M', { rotate: -90, anchor: 'middle' }) +
    usb(16.1, 68.3, 'c') +
    p(13.6, 70, 'USB', { rotate: -90, anchor: 'middle' }) +
    box(15, 75.6, 16.8, 37, { fill: '#2E9A5B', r: 0.4, stroke: '#0F4A29', sw: 0.25 }) +
    box(15, 75.6, 16.8, 0.6, { fill: '#FFFFFF', opacity: 0.25 }) +
    block(0, 0, 'COM1') +
    block(0, 1, 'COM2') +
    block(1, 0, 'DI') +
    block(1, 1, 'DO') +
    block(2, 0, 'COM3') +
    block(2, 1, 'COM4') +
    io
      .map((q, i) =>
        label(i % 2 ? 14.7 : 32.1, row(Math.floor(i / 2)) + 0.45, q.name, {
          size: 1.25,
          color: grey,
          anchor: i % 2 ? 'end' : 'start',
          max: i % 2 ? 4 : 3,
        }),
      )
      .join('') +
    ['PWR', 'ACT', 'USER', '4G', 'DI1', 'DI2']
      .map((n, i) => lamp(n, 24.5 + i * 5.96, n === 'PWR' && s.lamps.power))
      .join('') +
    ['DO1', 'DO2', 'COM1', 'COM2', 'COM3', 'COM4'].map((n, i) => lamp(n, 76.3 + i * 6)).join('')
  )
}

const reterminal: Template = (s) => {
  const { w, h } = s
  s.shadow = { top: 0, r: 8 }
  const grey = '#6A7075'
  const lamp = (x: number, name: string, color: 'yellow' | 'red' | 'green', lit = false) =>
    led(x, 177.3, lit, color, { w: 4, h: 2.6, off: '#B9BEC1', name }) +
    label(x, 183.4, name, { size: 2, color: grey, anchor: 'middle', weight: 600 })
  return (
    box(0, 0, w, h, { fill: '#D9D9D9', r: 8, stroke: '#4A4F53', sw: 0.6 }) +
    box(0.7, 0.7, w - 1.4, h - 1.4, { stroke: '#FFFFFF', sw: 0.6, r: 7.4, opacity: 0.7 }) +
    path(
      `M8 187.6H${w - 8}Q${w - 3.4} 187.6 ${w - 1.6} 184.4Q${w - 2.4} 190.4 ${w - 8} 190.6H8Q2.4 190.4 1.6 184.4Q3.4 187.6 8 187.6Z`,
      {
        fill: '#000000',
        opacity: 0.12,
      },
    ) +
    path(`M126 171.4C137 171.4 137 187 148 187H${w - 9}Q${w - 5.6} 187 ${w - 5.6} 183V171.4Z`, {
      fill: '#FFFFFF',
      opacity: 0.35,
    }) +
    path('M126 171.4C137 171.4 137 187 148 187', { stroke: '#A9AEB1', sw: 0.35 }) +
    box(5.2, 5, 249.1, 165, { fill: '#17191A', r: 4, stroke: '#000000', sw: 0.4 }) +
    disc(129.5, 11, 1.7, { fill: '#0A0B0C', stroke: '#33393D', sw: 0.35 }) +
    disc(129.5, 11, 0.7, { fill: '#26343F' }) +
    screen(21, 20, 217.6, 136, s.lamps.power) +
    box(15, 175.8, 20, 3, { fill: '#8E9497', r: 1.5 }) +
    each(8, (i) => disc(17.2 + i * 2.23, 177.3, 0.55, { fill: '#2A2E31' })) +
    lamp(52.8, 'POWER', 'yellow', s.lamps.power) +
    lamp(62.7, 'USER', 'red') +
    lamp(72.7, 'ACT', 'green') +
    box(148.5, 174.8, 98.5, 5.4, { fill: '#C4C8CA', r: 2.7, stroke: '#9EA4A7', sw: 0.25 }) +
    box(149.8, 176.1, 21.7, 2.8, { fill: '#1F2325', r: 1.4 }) +
    [186.7, 223.6]
      .map(
        (x) =>
          box(x, 176.1, 21.8, 2.8, { fill: '#8E9497', r: 1.4 }) +
          each(9, (i) => disc(x + 2.1 + i * 2.2, 177.5, 0.55, { fill: '#2A2E31' })),
      )
      .join('')
  )
}

// OnLogic

/** Plug-in terminal below the housing: screws to the front, wires from below. */
function hanging(
  pins: Contact[],
  x: number,
  y: number,
  w: number,
  h: number,
  first: number,
  pitch: number,
  color: string,
  name = '',
) {
  const r = pitch * 0.3
  const hole = (cx: number) => [cx - pitch * 0.3, y + h - 1.3, pitch * 0.6, 1.3] as const
  return (
    box(x, y - 0.8, w, h + 0.8, { fill: color, r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(x, y - 0.8, w, 1.4, { fill: '#000000', opacity: 0.3 }) +
    contacts(
      pins.map(nameOf),
      pins.map((_, i) => {
        const cx = first + i * pitch
        return [
          seat(cx, y + h * 0.42, r) + opening(...hole(cx)),
          head(cx, y + h * 0.42, r, i % 2 ? 25 : -30) + dark(...hole(cx)),
        ]
      }),
      name,
    ) +
    each(pins.length - 1, (i) =>
      line(first + (i + 0.5) * pitch, y + 0.8, first + (i + 0.5) * pitch, y + h, '#000000', 0.2, 0.4),
    )
  )
}

const factor: Template = (s) => {
  // Without its plugs the housing is 102.5 mm high.
  const [w, h] = [s.w, 102.5]
  const [power, com] = [rowOf(s, 'power'), rowOf(s, 'COM')]
  const dim = { size: 1.8, color: '#FFFFFF', anchor: 'middle' } as const
  const lit = (name: string) => (name === 'Power' ? s.lamps.power : name.startsWith('LAN 1') ? s.lamps.link : false)
  return (
    shadow(s, w, h, 4) +
    hanging(power, 23.3, h, 26.2, 9, 31.32, 5.08, '#22272A') +
    [25.8, 47].map((x) => slotted(x, h + 3.8, 1.3)).join('') +
    hanging(com, 51.9, h, 19.2, 7.5, 54.5, 3.5, '#22272A', 'COM') +
    [12.9, 42.9, 80.8, 111].map((x) => box(x - 3.2, -0.3, 6.4, 1, { fill: '#C96400', r: 0.3 })).join('') +
    mouth('usb_c', 17.9, 0, 9.2, 'up', 'CONFIG (USB-C)', 0.4) +
    mouth('hdmi', 32, 0, 15.2, 'up', 'HDMI', 0.4) +
    mouth('usb_a', 67.8, 0, 13.2, 'up', 'USB 3.0', 0.4) +
    mouth('usb_a', 88, 0, 13.4, 'up', 'USB 2.0', 0.4) +
    part('button', box(114, -0.4, 3, 1, { fill: '#22272A', r: 0.3 }), 'RESET') +
    mouth('ethernet', 74, h, 18, 'down', 'LAN 2', 0.4) +
    mouth('ethernet', 100.2, h, 18, 'down', 'LAN 1 (PoE)', 0.4) +
    box(0, 0, w, h, { fill: '#FF7E0A', r: 4, stroke: '#0B0F12', sw: 0.35 }) +
    box(0.35, 0.35, w - 0.7, h - 0.7, { stroke: '#FFFFFF', sw: 0.4, r: 3.7, opacity: 0.3 }) +
    // Lamps sit in a step of the right edge.
    box(126.4, 11.4, 2.6, 35.2, { fill: '#C95F00', r: 1 }) +
    ['Power', 'ACT', 'LAN 1', 'LAN 2', 'PoE']
      .map((name, i) => led(127.8, 17.6 + i * 5.6, lit(name), 'green', { r: 0.8, off: '#2A2320', name }))
      .join('') +
    box(0.5, 0.8, 90.8, h - 1.2, { fill: '#000000', r: 4, opacity: 0.25 }) +
    path(
      `M4 0.3H86.5Q91 0.3 91 4.8V97.7Q91 102.2 86.5 102.2H4Q0.3 102.2 0.3 98.5V77.5H4Q5.5 77.5 5.5 76V27Q5.5 25.5 4 25.5H0.3V4Q0.3 0.3 4 0.3Z`,
      { fill: '#8B8A8E', stroke: '#4A4A4D', sw: 0.3 },
    ) +
    path('M4 0.8H86.5Q90.5 0.8 90.5 4.8V97.7', { stroke: '#FFFFFF', sw: 0.35, opacity: 0.45 }) +
    // Bracket of the rail clip in the cut-out of the plate.
    box(0, 27, 4, 49, { fill: '#C4CACE', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    screw(2, 40, 1.1) +
    screw(2, 62, 1.1) +
    label(110, 94.2, 'ONLOGIC', { size: 4.2, color: '#FFFFFF', anchor: 'middle', weight: 700, max: 18 }) +
    [
      [22.5, 'CONFIG'],
      [39.6, 'HDMI'],
      [74.4, 'USB 3.0'],
    ]
      .map(([x, t]) => label(x as number, 4.4, t as string, { ...dim, color: '#D3D3D6' }))
      .join('') +
    label(96.6, 4.4, 'USB 2.0', dim) +
    label(115.5, 4.4, 'RESET', dim) +
    [
      [36.4, 'POWER'],
      [61.5, 'COM'],
      [82.8, 'LAN 2'],
    ]
      .map(([x, t]) => label(x as number, 100, t as string, { ...dim, color: '#D3D3D6' }))
      .join('') +
    label(109.2, 100, 'LAN 1', dim)
  )
}

// Sfera Labs

const strato: Template = (s) => {
  const h = 90.5
  const w = s.w
  // The smaller housing is the larger one cut on its left side.
  const at = (x: number) => x - (160.2 - w)
  const slots = s.param('slots', 4)
  const [red, pale, ink] = ['#A8203F', '#F4DDE2', '#7C8286']
  const y = (i: number) => 28.5 + i * 7
  const slotX = (k: number) => at(65.6 - k * 19.45)
  const small = { size: 1.9, color: pale, weight: 600 } as const
  const under = (x: number, text: string) => label(at(x), 88.2, text, { size: 1.9, color: ink, anchor: 'middle' })
  return (
    shadow(s, w, h, 1.5) +
    // Rail clip and the plug of the supply stand out below.
    box(slots > 1 ? 75.3 : 47.6, h - 0.6, 9.5, 3, { fill: '#1D2124', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    hanging(rowOf(s, 'power'), at(85.4), h, 10.4, 10.8, at(88.06), 5.08, '#3E9B3A') +
    mouth('ethernet', at(100.2), h, 15.6, 'down', 'LAN1', 0.3) +
    mouth('ethernet', at(139.4), h, 15.6, 'down', 'LAN2, USB2, USB1', 0.3) +
    // Openings for antennas: one below for the computer module, three above for an LTE board.
    box(at(121.8), h - 0.6, 6.4, 1, { fill: '#8E9599', r: 0.3 }) +
    [125, 107.2, 89].map((x) => box(at(x) - 3.2, -0.4, 6.4, 1, { fill: '#8E9599', r: 0.3 })).join('') +
    housing(0, 0, w, h, '#E3E2DD', 1.5) +
    // Steps of the housing: the middle stands out 45 mm high.
    box(0.4, 0.4, w - 0.8, 15.2, { fill: '#000000', opacity: 0.05 }) +
    seam(0.4, 15.6, w - 0.4, 15.6) +
    box(0.4, 15.6, w - 0.8, 7, { fill: '#FFFFFF', opacity: 0.35 }) +
    seam(0.4, 74.8, w - 0.4, 74.8) +
    box(0.4, 67.9, w - 0.8, 6.9, { fill: '#000000', opacity: 0.09 }) +
    box(1.6, 22.7, w - 3.2, 45.2, { fill: red, r: 0.4, stroke: '#4A0D1C', sw: 0.3 }) +
    // Catches of the front plate.
    [22.7, 66.9].map((cy) => box(w / 2 - 2.7, cy, 5.4, 1, { fill: '#3A1019', r: 0.2 })).join('') +
    [1.6, w - 2.6].map((cx) => box(cx, 43.6, 1, 3.4, { fill: '#3A1019', r: 0.2 })).join('') +
    each(slots, (k) => {
      const x = slotX(k)
      return (
        label(x, 26.1, String(k + 1), { ...small, anchor: 'middle' }) +
        box(x - 1, 26.9, 2, 38.6, { fill: '#2A1A1E', r: 1, stroke: '#4A0D1C', sw: 0.2 }) +
        each(6, (i) => led(x, y(i), false, 'green', { r: 0.7, off: '#6B6466', name: `${k + 1} ${'ABCDEF'[i]}` })) +
        (k < slots - 1 ? each(6, (i) => line(x - 16.2, y(i), x - 2.6, y(i), pale, 0.25)) : '') +
        (k ? '' : each(6, (i) => label(x + 2.4, y(i) + 0.7, 'ABCDEF'[i]!, small)))
      )
    }) +
    label(at(139), 29.2, 'SFERALABS', { size: 2.4, color: pale, anchor: 'end', spacing: 0.6 }) +
    label(at(140.4), 44.6, 'strato', {
      size: 12.4,
      color: '#FFFFFF',
      anchor: 'end',
      weight: 700,
      spacing: 0.4,
      max: 38,
    }) +
    label(at(140.4), 64, 'STRATO PI MAX', { size: 2.5, color: '#FFFFFF', anchor: 'end', weight: 600 }) +
    box(at(151.2), 26.6, 2, 17, { fill: '#2A1A1E', r: 1, stroke: '#4A0D1C', sw: 0.2 }) +
    led(at(152.2), 28.4, s.lamps.power, 'blue', { r: 0.7, off: '#6B6466', name: 'PWR' }) +
    led(at(152.2), 35.1, false, 'green', { r: 0.7, off: '#6B6466', name: 'USR' }) +
    led(at(152.2), 41.8, false, 'green', { r: 0.7, off: '#6B6466', name: 'ACT' }) +
    ['PWR', 'USR', 'ACT'].map((n, i) => label(at(149.6), 29.1 + i * 6.7, n, { ...small, anchor: 'end' })).join('') +
    part(
      'button',
      disc(at(149.5), 57.6, 1.8, { fill: '#17191B', stroke: '#4A0D1C', sw: 0.3 }) +
        disc(at(149.2), 57.3, 0.9, { fill: '#FFFFFF', opacity: 0.12 }),
      'User button',
    ) +
    each(slots, (k) => {
      const x = slotX(k)
      return (
        box(x - 4.7, -0.3, 13.4, 1, { fill: '#B9BAB6', r: 0.2 }) +
        box(x - 4.7, h - 0.7, 13.4, 1, { fill: '#B9BAB6', r: 0.2 }) +
        label(x + 2, 4, `H${k + 1}`, { size: 1.9, color: ink, anchor: 'middle' }) +
        label(x + 2, 88.2, `L${k + 1}`, { size: 1.9, color: ink, anchor: 'middle' })
      )
    }) +
    ['GNSS', 'LTE-1', 'LTE-2']
      .map((t, i) => label(at(125 - i * 18), 4, t, { size: 1.9, color: ink, anchor: 'middle' }))
      .join('') +
    under(90.6, '10-50 V') +
    under(108, 'LAN1') +
    under(125, 'ANT') +
    under(147.2, 'LAN2 USB2 USB1')
  )
}

export const raspberryIndustrial: Record<string, Template> = {
  'kunbus-revpi-connect': connect,
  'kunbus-revpi-core': core,
  'kunbus-revpi-io': revpiIo,
  'kunbus-revpi-flat': flat,
  'kunbus-revpi-compact': compact,
  'seeed-recomputer': recomputer,
  'seeed-reterminal': reterminal,
  'onlogic-factor': factor,
  'sfera-labs-strato-pi': strato,
}
