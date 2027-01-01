/**
 * Switches, plugs and panels on which Tasmota or ESPHome runs: SONOFF, Athom and NOUS. Measured from
 * the front views and wiring drawings of their makers. They switch mains voltage, so the order and
 * the names of the terminals come from those drawings only.
 *
 * The Wi-Fi lamp follows the connection. Nobody reports the lamps of the relays; they stay dark.
 */
import type { Pin } from '../api/types.ts'
import {
  box,
  disc,
  each,
  group,
  LED,
  label,
  led,
  line,
  part,
  path,
  type Scene,
  screw,
  seam,
  type Template,
  type TextStyle,
  usb,
} from './kit.ts'
import { pinTitle } from './pcb.ts'

const WHITE = '#F2F3F2'
const INK = '#4C5358'
const HOLE = '#0F1315'
const n = (v: number) => String(Math.round(v * 100) / 100)

/** Contacts of a row of the model. */
const rowOf = (s: Scene, id: string): Pin[] => s.model.pins.find((r) => r.id === id)?.pins ?? []
const contact = (p: Pin | undefined, art: string) => part('pin', art, p ? pinTitle(p) : '')
const middle = (x: number, y: number, text: string, size: number, s: TextStyle = {}) =>
  label(x, y, text, { size, color: INK, anchor: 'middle', ...s })

// --- Bodies -----------------------------------------------------------------

/** Outline of a rectangle with round corners. */
const rounded = (x: number, y: number, w: number, h: number, r: number) =>
  `M${n(x + r)} ${n(y)}H${n(x + w - r)}A${r} ${r} 0 0 1 ${n(x + w)} ${n(y + r)}V${n(y + h - r)}A${r} ${r} 0 0 1 ${n(x + w - r)} ${n(y + h)}H${n(x + r)}A${r} ${r} 0 0 1 ${n(x)} ${n(y + h - r)}V${n(y + r)}A${r} ${r} 0 0 1 ${n(x + r)} ${n(y)}Z`

/** A moulded body of any outline that throws its own shadow. */
function body(s: Scene, d: string, fill: string) {
  s.shadow = { top: s.h, r: 0 }
  return (
    group(0.8, 1.4, path(d, { fill: '#000000', opacity: 0.18 })) +
    path(d, { fill }) +
    path(d, { stroke: '#FFFFFF', sw: 0.6, opacity: 0.45 }) +
    path(d, { stroke: '#0B0F12', sw: 0.35, opacity: 0.6 })
  )
}

/** A lower or raised area of the same plastic. */
const area = (d: string, fill = 'none', sw = 0.25) =>
  path(d, { fill }) + path(d, { stroke: '#20272C', sw, opacity: 0.45 })

const brand = (x: number, y: number, text: string, size: number, color = INK) =>
  label(x, y, text, { size, color, weight: 700, spacing: size * 0.06 })

// --- Printed signs ----------------------------------------------------------

/** Wi-Fi sign; the dot is at the bottom. */
const wifi = (cx: number, y: number, r: number, color = INK) => {
  const arc = (k: number) => {
    const d = r * k * 0.72
    return path(`M${n(cx - d)} ${n(y - d)}A${n(r * k)} ${n(r * k)} 0 0 1 ${n(cx + d)} ${n(y - d)}`, {
      stroke: color,
      sw: r * 0.2,
    })
  }
  return disc(cx, y - r * 0.12, r * 0.16, { fill: color }) + arc(0.62) + arc(1.1)
}

/** On/off sign. */
const power = (cx: number, cy: number, r: number, color = INK, sw = r * 0.3) =>
  path(`M${n(cx - r * 0.6)} ${n(cy - r * 0.8)}A${n(r)} ${n(r)} 0 1 0 ${n(cx + r * 0.6)} ${n(cy - r * 0.8)}`, {
    stroke: color,
    sw,
  }) + line(cx, cy - r * 1.15, cx, cy - r * 0.1, color, sw)

/** The small signs that SONOFF prints under a terminal name: live, neutral, switch. */
const sign = (cx: number, cy: number, kind: 'live' | 'neutral' | 'switch', k = 1) => {
  const at = (x: number, y: number) => `${n(cx + x * k)} ${n(cy + y * k)}`
  if (kind === 'live')
    return path(`M${at(0, -1)}L${at(-0.55, 0.1)}H${n(cx + 0.55 * k)}L${at(0, 1.1)}`, { stroke: INK, sw: 0.22 * k })
  if (kind === 'neutral')
    return path(`M${at(-0.9, 0.8)}L${at(-0.2, -0.6)}H${n(cx + 0.9 * k)}M${at(0.7, -0.6)}L${at(0.1, 0.8)}`, {
      stroke: INK,
      sw: 0.22 * k,
    })
  return box(cx - 0.5 * k, cy - 0.9 * k, k, 1.8 * k, { stroke: INK, sw: 0.22 * k, r: 0.2 * k })
}

/** Protection class II, indoor use and mains voltage, as printed on a rating plate. */
const marks = (x: number, y: number, h: number, gap = h * 1.45) => {
  const pen = { stroke: INK, sw: h * 0.05 }
  const [a, b, c] = [x + gap, x + gap * 2, x + gap * 3]
  return (
    label(x - h * 0.1, y + h, 'CE', { size: h * 1.25, color: INK, weight: 600, max: h * 1.1 }) +
    box(a, y, h, h, pen) +
    box(a + h * 0.25, y + h * 0.25, h * 0.5, h * 0.5, pen) +
    path(
      `M${n(b)} ${n(y + h * 0.5)}L${n(b + h * 0.5)} ${n(y)}L${n(b + h)} ${n(y + h * 0.5)}H${n(b + h * 0.87)}V${n(y + h)}H${n(b + h * 0.13)}V${n(y + h * 0.5)}Z`,
      pen,
    ) +
    path(`M${n(c + h * 0.55)} ${n(y)}L${n(c + h * 1.1)} ${n(y + h)}H${n(c)}Z`, pen) +
    sign(c + h * 0.55, y + h * 0.65, 'live', h * 0.24)
  )
}

/** Double arrow head next to a name; `turn` is 0 for one that points to the right. */
const arrows = (cx: number, cy: number, turn = 0, k = 1) =>
  group(
    cx,
    cy,
    path(`M${n(-0.6 * k)} ${n(-0.65 * k)}L${n(0.1 * k)} 0L${n(-0.6 * k)} ${n(0.65 * k)}Z`, { fill: INK }) +
      path(`M${n(0.2 * k)} ${n(-0.65 * k)}L${n(0.85 * k)} 0L${n(0.2 * k)} ${n(0.65 * k)}`, {
        stroke: INK,
        sw: 0.2 * k,
      }),
    turn,
  )

// --- Parts ------------------------------------------------------------------

/** Cross-head screw of a terminal at the bottom of its round opening. */
const clamp = (cx: number, cy: number, r: number, p?: Pin, turn = 45) =>
  contact(
    p,
    disc(cx, cy, r, { fill: HOLE, stroke: '#20272C', sw: 0.2 }) +
      screw(cx, cy + r * 0.06, r * 0.78, turn) +
      path(
        `M${n(cx - r * 0.95)} ${n(cy)}A${n(r * 0.95)} ${n(r * 0.95)} 0 0 1 ${n(cx + r * 0.95)} ${n(cy)}A${n(r * 1.15)} ${n(r * 1.05)} 0 0 0 ${n(cx - r * 0.95)} ${n(cy)}Z`,
        { fill: '#000000', opacity: 0.4 },
      ),
  )

/** Push button that is moulded into the body. */
const key = (cx: number, cy: number, r: number, fill = WHITE) =>
  part(
    'button',
    disc(cx, cy, r, { fill, stroke: '#20272C', sw: 0.25 }) +
      path(
        `M${n(cx - r * 0.7)} ${n(cy + r * 0.45)}A${n(r * 0.84)} ${n(r * 0.84)} 0 0 0 ${n(cx + r * 0.7)} ${n(cy + r * 0.45)}`,
        {
          stroke: '#000000',
          sw: 0.25,
          opacity: 0.25,
        },
      ),
  )

/** A ring that lights up blue. */
const ring = (cx: number, cy: number, outer: number, inner: number, lit: boolean, name: string, off: string) => {
  const [r, sw] = [(outer + inner) / 2, outer - inner]
  return part(
    'lamp',
    (lit ? disc(cx, cy, r, { stroke: LED.blue, sw: sw + 1.6, opacity: 0.3 }) : '') +
      disc(cx, cy, r, { stroke: lit ? LED.blue : off, sw }) +
      disc(cx, cy, outer, { stroke: '#20272C', sw: 0.2, opacity: 0.5 }) +
      disc(cx, cy, inner, { stroke: '#20272C', sw: 0.2, opacity: 0.5 }),
    name,
    lit,
  )
}

/** Two lamps of different colours behind one window or ring: the left half stands for the first, the right half for the second. */
const twin = (cx: number, cy: number, outer: number, inner: number, lamps: [string, boolean, keyof typeof LED][]) => {
  const [r, sw] = [(outer + inner) / 2, outer - inner]
  const arc = (i: number) => `M${n(cx)} ${n(cy - r)}A${n(r)} ${n(r)} 0 0 ${i} ${n(cx)} ${n(cy + r)}`
  return (
    lamps
      .map(([name, lit, color], i) =>
        part(
          'lamp',
          (lit ? path(arc(i), { stroke: LED[color], sw: sw + 1.6, opacity: 0.3 }) : '') +
            path(arc(i), { stroke: lit ? LED[color] : '#C9CFD2', sw }),
          name,
          lit,
        ),
      )
      .join('') +
    disc(cx, cy, outer, { stroke: '#20272C', sw: 0.2, opacity: 0.5 }) +
    (inner ? disc(cx, cy, inner, { stroke: '#20272C', sw: 0.2, opacity: 0.5 }) : '')
  )
}

/**
 * Socket for a plug with earth clips (CEE 7/3). With `turn` 0 its two holes lie side by side and the
 * clips stand above and below them. `dark` is for a socket with a grey inside.
 */
const socket = (cx: number, cy: number, outer: number, inner: number, turn = 0, print = '', dark = false) => {
  const edge = inner * 0.88
  const y = Math.sqrt(inner * inner - edge * edge)
  const x = Math.sqrt(inner * inner - 4.8)
  const guide = (sx: number, sy: number) =>
    path(
      `M${n(sx * edge)} ${n(sy * 2.2)}H${n(sx * x)}A${n(inner)} ${n(inner)} 0 0 ${sx * sy > 0 ? 1 : 0} ${n(sx * edge)} ${n(sy * y)}Z`,
      { fill: dark ? '#7C8387' : '#FAFBFB', stroke: '#20272C', sw: 0.2, opacity: 0.85 },
    )
  const clip = (sy: number) =>
    box(-2.1, sy > 0 ? inner - 5 : -inner - 0.2, 4.2, 5.2, { fill: '#23282B', r: 0.3 }) +
    box(-1.3, sy > 0 ? inner - 4.6 : -inner + 0.4, 2.6, 4.2, { fill: '#C3C9CD', r: 0.3, stroke: '#000000', sw: 0.15 }) +
    box(-0.9, sy > 0 ? inner - 4.4 : -inner + 0.6, 0.6, 3.8, { fill: '#FFFFFF', opacity: 0.7 })
  return (
    disc(cx, cy, outer, { fill: dark ? '#565C5F' : '#DDE0E1', stroke: '#20272C', sw: 0.25 }) +
    disc(cx, cy, inner, { fill: dark ? '#2E3336' : '#CDD2D4' }) +
    disc(cx, cy + 0.7, inner - 0.7, { fill: dark ? '#43494C' : '#E9EBEB' }) +
    disc(cx, cy, inner, { stroke: '#20272C', sw: 0.25, opacity: 0.7 }) +
    print +
    group(
      cx,
      cy,
      guide(1, 1) +
        guide(1, -1) +
        guide(-1, 1) +
        guide(-1, -1) +
        clip(1) +
        clip(-1) +
        each(2, (i) => disc(i ? 9.5 : -9.5, 0, 2.75, { fill: HOLE, stroke: '#8C9499', sw: 0.35 })),
      turn,
    )
  )
}

// --- SONOFF -----------------------------------------------------------------

/** BASIC: the terminals lie under the two screwed covers, their names stand at the edges of the label. */
const basic: Template = (s) => {
  const { model } = s
  const [input, output] = [rowOf(s, 'input'), rowOf(s, 'output')]
  const lines = s.param<string[]>('lines', [])
  const color = s.param<keyof typeof LED>('wifi', 'blue')
  const lid = (x: number, y: number, toward: 1 | -1) =>
    path(
      `M${n(x)} ${n(y - 3.4)}A3.4 3.4 0 0 ${toward > 0 ? 0 : 1} ${n(x)} ${n(y + 3.4)}A4.4 3.4 0 0 ${toward > 0 ? 0 : 1} ${n(x)} ${n(y - 3.4)}Z`,
      {
        fill: '#D3D7D8',
        stroke: '#20272C',
        sw: 0.25,
      },
    ) + screw(x, y, 2.4, 45)
  const name = (p: Pin | undefined, x: number, y: number, turn: number) =>
    contact(p, middle(x, y, p?.name.charAt(0) ?? '', 1.9, { rotate: turn, weight: 700 }))
  return (
    body(s, rounded(0, 0, 88, 39, 3.4), WHITE) +
    box(21.7, 0.2, 44.6, 38.6, { fill: '#E9EBEB' }) +
    seam(21.7, 3.8, 66.3, 3.8) +
    seam(21.7, 35.6, 66.3, 35.6) +
    ['M20.5 0.2Q21.7 1.6 21.7 4V35Q21.7 37.4 20.5 38.8', 'M67.5 0.2Q66.3 1.6 66.3 4V35Q66.3 37.4 67.5 38.8']
      .map((d) => path(d, { stroke: '#20272C', sw: 0.35, opacity: 0.6 }))
      .join('') +
    area('M0.4 3.8H3.9A2.7 2.7 0 0 1 8.5 3.8H18.5V35.7H0.4Z', '#F8F9F8') +
    area('M87.6 4.1H69.6V35.4H79.5A2.7 2.7 0 0 0 84.1 35.4H87.6Z', '#F8F9F8') +
    lid(6.3, 10.3, 1) +
    lid(6.3, 29, 1) +
    lid(81.7, 10.3, -1) +
    lid(81.7, 29, -1) +
    box(23.4, 5.4, 41.2, 28.7, { fill: '#F7F8F8', stroke: '#8D969B', sw: 0.2, r: 0.6 }) +
    name(input[0], 24.8, 9.2, 90) +
    middle(24.8, 19.7, 'Input', 1.7, { rotate: 90 }) +
    name(input[1], 24.8, 30.2, 90) +
    arrows(25.4, 14, 180, 0.8) +
    arrows(25.4, 25.4, 180, 0.8) +
    name(output[0], 63.3, 9.2, -90) +
    middle(63.3, 19.7, 'Output', 1.7, { rotate: -90 }) +
    name(output[1], 63.3, 30.2, -90) +
    arrows(62.6, 14, 0, 0.8) +
    arrows(62.6, 25.4, 0, 0.8) +
    brand(27.6, 10.8, 'SONOFF', 3.6) +
    label(27.6, 14.6, 'Wi-Fi Smart Switch', { size: 1.9, color: INK }) +
    label(27.6, 17.4, `Model: ${model.name}`, { size: 1.6, color: INK }) +
    lines.map((t, i) => label(27.6, 19.9 + i * 2.3, t, { size: 1.6, color: INK })).join('') +
    marks(27.8, 28.4, 3, 4.2) +
    part(
      'button',
      disc(48.5, 30.2, 1.8, { fill: '#23282B', stroke: '#000000', sw: 0.2 }) +
        disc(48, 29.7, 0.5, { fill: '#FFFFFF', opacity: 0.25 }),
    ) +
    wifi(58.4, 26.6, 1.1) +
    (s.param('onoff', false)
      ? twin(58.4, 30.1, 1.45, 0, [
          ['Wi-Fi', s.lamps.link, color],
          ['ON/OFF', false, 'red'],
        ])
      : led(58.4, 30.1, s.lamps.link, color, { r: 1.45, off: '#C9CFD2', name: 'Wi-Fi' }))
  )
}

/** MINIR2: two terminal blocks at the lower edge and a button shaped like a keyhole. */
const miniR2 = (s: Scene) => {
  const pins = rowOf(s, 'terminals')
  const slot = (d: string) => path(d, { stroke: '#20272C', sw: 0.35, opacity: 0.75 })
  return (
    body(s, rounded(0, 0, 42.6, 42.6, 2.3), '#E4E5E4') +
    path(rounded(1.6, 1.6, 39.4, 39.4, 1.6), { stroke: '#000000', sw: 0.25, opacity: 0.14 }) +
    brand(7.5, 17.7, 'SONOFF', 4.5, '#8C9499') +
    part(
      'button',
      path('M34.95 10.7V14.5A2.05 2.05 0 1 0 37.05 14.5V10.7Z', { fill: '#E4E5E4' }) +
        slot('M34.95 10.7V14.5A2.05 2.05 0 1 0 37.05 14.5V10.7') +
        slot('M34.3 10.7V14.1A2.7 2.7 0 1 0 37.7 14.1V10.7'),
    ) +
    led(36, 12.4, s.lamps.link, 'blue', { r: 0.55, off: '#B9C0C4', name: 'Wi-Fi' }) +
    led(36, 16.4, false, 'red', { r: 0.7, off: '#B9C0C4', name: 'ON/OFF' }) +
    box(6.5, 36.4, 20, 5.9, { fill: '#50565A', stroke: '#20272C', sw: 0.2 }) +
    box(26.5, 36.4, 9.6, 5.9, { fill: '#A9ADAF', stroke: '#20272C', sw: 0.2 }) +
    pins
      .map((p, i) => {
        const x = 9 + i * 4.92
        return (
          middle(x, 34, p.name, 1.75, { weight: 700, max: 4.5 }) +
          path(`M${n(x - 0.5)} 34.7H${n(x + 0.5)}L${n(x)} 35.7Z`, { fill: INK }) +
          clamp(x, 39.3, 1.75, p)
        )
      })
      .join('')
  )
}

/** MINIR4: the orange strip at the bottom holds six terminals. */
const miniR4 = (s: Scene) => {
  const pins = rowOf(s, 'terminals')
  return (
    body(s, rounded(0, 0, 39.5, 33, 5), WHITE) +
    path('M0.2 24.8H39.3V28A4.8 4.8 0 0 1 34.5 32.8H5A4.8 4.8 0 0 1 0.2 28Z', { fill: '#F0782B' }) +
    path('M0.4 30.2A4.8 4.8 0 0 0 5 32.7H34.5A4.8 4.8 0 0 0 39.1 30.2', { stroke: '#000000', sw: 0.5, opacity: 0.2 }) +
    seam(0.2, 24.8, 39.3, 24.8) +
    brand(4.1, 8, 'SONOFF', 3.5) +
    key(34.3, 7, 2.6) +
    wifi(34.3, 13.5, 0.9) +
    led(34.3, 15.1, s.lamps.link, 'blue', { r: 0.5, off: '#AEB5B9', name: 'Wi-Fi' }) +
    pins
      .map((p, i) => {
        const x = 7.2 + i * 5
        return (
          middle(x, 21.4, p.name, 1.75, { weight: 700, max: 4.5 }) +
          sign(x, 23, p.name.startsWith('S') ? 'switch' : 'live', 0.75) +
          clamp(x, 28.6, 2, p)
        )
      })
      .join('')
  )
}

const mini: Template = (s) => (s.param<string>('shape', 'r4') === 'r2' ? miniR2(s) : miniR4(s))

/** 4CH: a housing on a flange, buttons on the left, lamps on the right, terminals along the bottom. */
const fourChannel: Template = (s) => {
  const dry = s.param<string>('contacts', 'live') === 'dry'
  const letter = dry ? 'R' : 'L'
  const [supply, relays] = [rowOf(s, 'supply'), rowOf(s, 'relays')]
  const well = (x: number, p?: Pin) => clamp(x, 83, 2, p)
  const names = dry
    ? label(27.3, 74.6, 'Input:', { size: 1.4, color: INK, anchor: 'middle' }) +
      middle(27.3, 76.5, '9-23V DC', 1.4) +
      arrows(27.2, 82.6, 90, 1.1) +
      middle(40.5, 72.4, 'Input:', 1.4) +
      middle(40.5, 74.3, '100-240V~', 1.4) +
      supply
        .map((p, i) => {
          const x = 38 + i * 5.1
          return (
            disc(x, 77.6, 1.6, { stroke: INK, sw: 0.18 }) + middle(x, 78.2, p.name, 1.6, { weight: 700 }) + well(x, p)
          )
        })
        .join('') +
      relays
        .map((p, i) => {
          const start = 52.1 + Math.floor(i / 3) * 19
          const x = start + (i % 3) * 5
          const kind = p.name.split(' ')[1] ?? ''
          return (
            (i % 3 === 0
              ? middle(start + 5, 72.4, p.name.split(' ')[0] ?? '', 1.7, { weight: 700 }) +
                line(start - 0.4, 72.7, start + 10.4, 74.4, INK, 0.2) +
                line(start + 5, 73.6, start + 5, 76, INK, 0.2)
              : '') +
            (i % 3 === 1 ? '' : disc(x, 74.9, 0.3, { stroke: INK, sw: 0.15 }) + line(x, 75.2, x, 76, INK, 0.2)) +
            disc(x, 77.6, 1.65, { stroke: INK, sw: 0.18 }) +
            middle(x, 78.1, kind, 1.35, { weight: 700, max: 2.9 }) +
            well(x, p)
          )
        })
        .join('')
    : supply
        .map((p, i) => {
          const x = i < 5 ? 28.8 + i * 5.03 : 96
          return (
            middle(x, 78.8, p.name.replace(' In', ''), 2, { weight: 700 }) +
            (i < 5 ? '' : middle(x, 76.2, 'In', 1.5)) +
            well(x, p)
          )
        })
        .join('') +
      relays
        .map((p, i) => {
          const x = 101 + i * 5.03
          return (
            middle(x, 78.8, p.name.replace(' Out', ''), 2, { weight: 700 }) + middle(x, 76.2, 'Out', 1.5) + well(x, p)
          )
        })
        .join('')
  const print = s.param<string[]>('lines', [])
  const top = dry ? 31.2 : 35.9
  const [left, badge] = dry ? [45.7, 84] : [47.4, 85.3]
  return (
    each(
      2,
      (i) =>
        box(30.2 + i * 73.2, -2.8, 11.4, 3.6, { fill: '#2F55C4', r: 0.8, stroke: '#12294D', sw: 0.2 }) +
        box(33.6 + i * 73.2, -1.3, 4.6, 2, { fill: '#E9ECEE', r: 0.7, stroke: '#12294D', sw: 0.2 }),
    ) +
    body(s, rounded(0, 0, 145, 90, 3.4), '#E7E9E9') +
    [4.9, 140.1]
      .flatMap((x) => [10, 80.2].map((y) => disc(x, y, 2.5, { fill: '#3B4247', stroke: '#20272C', sw: 0.25 })))
      .join('') +
    area(
      'M17.4 0.2H127.4A7.6 7.6 0 0 1 135 7.8V16.9L133.4 17.3V73.1L135 73.5V82.2A7.6 7.6 0 0 1 127.4 89.8H17.4A7.6 7.6 0 0 1 9.8 82.2V73.5L11.4 73.1V17.3L9.8 16.9V7.8A7.6 7.6 0 0 1 17.4 0.2Z',
      WHITE,
      0.4,
    ) +
    path(
      'M15.7 17V8Q15.7 6.3 17.4 6.3H127.4Q129.1 6.3 129.1 8V17M15.7 73.2V81.8Q15.7 83.3 17.2 83.3H19.9M129.1 73.2V81.8Q129.1 83.3 127.6 83.3H124.8',
      {
        stroke: '#20272C',
        sw: 0.25,
        opacity: 0.45,
      },
    ) +
    area('M11.4 17.3L23.3 20.6Q26.2 21.6 26.2 24.6V65.8Q26.2 68.8 23.3 69.8L11.4 73.1Z', '#DFE2E3') +
    area('M133.4 17.3L121.6 20.6Q118.8 21.6 118.8 24.6V65.8Q118.8 68.8 121.6 69.8L133.4 73.1Z', '#DFE2E3') +
    area(
      'M19.9 83.3Q22.6 79.9 24.8 79.9H120Q122.2 79.9 124.8 83.3Q122.2 86 120 86H24.8Q22.6 86 19.9 83.3Z',
      '#D5D9DA',
    ) +
    each(
      4,
      (i) =>
        key(18.5, 29 + i * 10.75, 3.3) +
        arrows(28.2, 29 + i * 10.75, 180) +
        label(29.8, 29.8 + i * 10.75, `${letter}${i + 1}`, { size: 2.2, color: INK, weight: 700 }),
    ) +
    each(
      4,
      (i) =>
        label(115.2, 31.9 + i * 7, `${letter}${i + 1}`, { size: 2.2, color: INK, weight: 700, anchor: 'end' }) +
        arrows(116.6, 31.1 + i * 7) +
        led(126.5, 31.1 + i * 7, false, 'red', { r: 1.6, name: `${letter}${i + 1}` }),
    ) +
    wifi(114, 60, 1.3) +
    arrows(116.6, 59.1) +
    led(126.5, 59.1, s.lamps.link, 'blue', { r: 1.6, name: 'Wi-Fi' }) +
    brand(left, top, 'SONOFF', dry ? 6.4 : 6.8) +
    box(badge, top - 4.2, dry ? 15.6 : 12, 4.4, { fill: '#33393D' }) +
    middle(badge + (dry ? 7.8 : 6), top - 0.8, dry ? '4CHPRO' : '4CH', 3.4, {
      color: '#FFFFFF',
      weight: 700,
      max: 13.6,
    }) +
    label(left, top + 5.6, `4-gang Wi-Fi Smart Switch${dry ? ' with RF Control' : ''}`, {
      size: 2.6,
      color: INK,
      weight: 600,
    }) +
    print.map((t, i) => label(left, top + 9 + i * 2.6, t, { size: 1.85, color: INK })).join('') +
    marks(left + 0.2, dry ? 58 : 57.6, 4.6) +
    names
  )
}

/** DUALR3: eight-sided body with two switch terminals above and five load terminals below. */
const dual: Template = (s) => {
  const [inputs, load] = [rowOf(s, 'switches'), rowOf(s, 'terminals')]
  const pill = (y: number, name: string, lit: boolean, color: keyof typeof LED) =>
    led(47.7, y, lit, color, { w: 2.8, h: 1.2, off: '#C9CFD2', name })
  return (
    body(
      s,
      'M12.2 0H41.8Q43 0 43.9 0.9L53.1 10.1Q54 11 54 12.3V42.3Q54 43.6 53.1 44.5L49.5 48.1Q48.6 49 47.3 49H6.7Q5.4 49 4.5 48.1L0.9 44.5Q0 43.6 0 42.3V12.3Q0 11 0.9 10.1L10.1 0.9Q11 0 12.2 0Z',
      WHITE,
    ) +
    path(
      'M12.3 1H41.7Q42.6 1 43.3 1.7L52.3 10.7Q53 11.4 53 12.4V38.8Q53 40 51.8 40H2.2Q1 40 1 38.8V12.4Q1 11.4 1.7 10.7L10.7 1.7Q11.4 1 12.3 1Z',
      {
        stroke: '#20272C',
        sw: 0.2,
        opacity: 0.4,
      },
    ) +
    path('M0.2 39.4Q0.9 40.6 2.2 40.6H51.8Q53.1 40.6 53.8 39.4', { stroke: '#20272C', sw: 0.3, opacity: 0.6 }) +
    [0.3, 52.6].map((x) => each(5, (i) => box(x, 19.2 + i * 2.9, 1.1, 1.6, { fill: '#454C51', r: 0.2 }))).join('') +
    inputs
      .map((p, i) => clamp(26.5 + i * 6.6, 5.2, 2.8, p) + middle(26.5 + i * 6.6, 10.2, p.name, 1.8, { weight: 700 }))
      .join('') +
    brand(5.4, 17, 'SONOFF', 5.4) +
    label(5.6, 20.2, '2-Gang Wi-Fi Smart Switch', { size: 1.7, color: INK }) +
    label(5.6, 22.5, `Model: ${s.model.name}`, { size: 1.5, color: INK }) +
    label(5.6, 24.6, 'Input: 100-240V~ 50/60Hz 15A Max', { size: 1.5, color: INK }) +
    label(5.6, 26.7, 'Output: 10A/Gang 15A/Total', { size: 1.5, color: INK }) +
    marks(5.7, 29, 3) +
    path('M40.7 13.8A3.5 3.5 0 1 0 40.7 17.2H49.3M40.7 13.8H49.3', { stroke: '#20272C', sw: 0.45, opacity: 0.8 }) +
    key(37.7, 15.5, 2) +
    pill(19.7, '1', false, 'red') +
    pill(22.7, '2', false, 'red') +
    pill(25.8, 'Wi-Fi', s.lamps.link, 'blue') +
    middle(44.4, 20.4, '1', 1.8) +
    middle(44.4, 23.4, '2', 1.8) +
    wifi(44.4, 26.5, 0.9) +
    load
      .map((p, i) => {
        const x = 9 + i * 9
        return (
          middle(x, 36.8, p.name, 1.75, { weight: 700 }) +
          sign(x, 38.5, p.name.startsWith('N') ? 'neutral' : 'live', 0.75) +
          clamp(x, 44.3, 2.8, p)
        )
      })
      .join('')
  )
}

/** POW and TH: 98 mm high housing for the rail, shown without the cover of its terminals. */
const meter: Template = (s) => {
  const pins = rowOf(s, 'terminals')
  const auto = s.param('auto', false)
  const on = s.lamps.power
  return (
    body(s, rounded(0, 0, 54, 98, 3.6), WHITE) +
    key(12.5, 15.1, 4.5) +
    power(28.5, 11, 1) +
    wifi(35, 12, 1.2) +
    led(28.5, 15.1, false, 'red', { r: 0.75, off: '#8D969B', name: 'ON/OFF' }) +
    led(35, 15.1, s.lamps.link, 'blue', { r: 0.75, off: '#8D969B', name: 'Wi-Fi' }) +
    (auto
      ? disc(41.5, 10.9, 1.35, { stroke: INK, sw: 0.18 }) +
        middle(41.5, 11.3, 'Auto', 0.95, { weight: 700 }) +
        led(41.5, 15.1, false, 'green', { r: 0.75, off: '#8D969B', name: 'Auto' })
      : disc(41.5, 15.1, 0.7, { fill: '#8D969B', stroke: '#000000', sw: 0.15 })) +
    seam(0.2, 27.4, 53.8, 27.4) +
    box(0.9, 28.3, 52.3, 41.3, { fill: '#FAFBFB', stroke: '#20272C', sw: 0.25, r: 0.4 }) +
    box(2.1, 29.5, 49.9, 38.9, { fill: '#E3E5E6', stroke: '#8D969B', sw: 0.15 }) +
    part(
      'display',
      box(5.6, 32.5, 42.9, 33, { fill: '#2B3034', stroke: '#101416', sw: 0.3 }) +
        path('M29 32.5H40L26 65.5H15Z', { fill: '#FFFFFF', opacity: 0.05 }) +
        // The digits are not known, so only their places light up.
        [44, 58]
          .map((y) => each(3, (i) => box(16.9 + i * 7.6, y, 5, 1, { fill: on ? '#DCE6EA' : '#3E454A', r: 0.4 })))
          .join(''),
    ) +
    each(
      5,
      (i) =>
        box(0.2, 42.2 + i * 2.9, 0.6, 1.8, { fill: '#454C51' }) +
        box(53.3, 42.2 + i * 2.9, 0.5, 1.8, { fill: '#454C51' }),
    ) +
    area('M0.9 70.6H53.1V94A3 3 0 0 1 50.1 97.1H3.9A3 3 0 0 1 0.9 94Z', '#DEE1E2') +
    path(
      'M1.8 70.6V81.5L4.2 82.5V86.6L1.8 87.6V94A2.2 2.2 0 0 0 4 96.2H50A2.2 2.2 0 0 0 52.2 94V87.6L49.8 86.6V82.5L52.2 81.5V70.6',
      {
        stroke: '#20272C',
        sw: 0.3,
        opacity: 0.6,
      },
    ) +
    seam(0.2, 70.6, 53.8, 70.6) +
    pins
      .map((p, i) => {
        const x = 10.4 + i * 11
        return (
          middle(x, 79.9, p.name, 2.3, { weight: 700 }) +
          sign(x, 82.3, p.name.startsWith('N') ? 'neutral' : 'live', 1) +
          clamp(x, 89, 3.5, p, 0)
        )
      })
      .join('')
  )
}

/** S26: egg-shaped plug with its socket above and the button below. */
const s26: Template = (s) =>
  body(
    s,
    'M28 0C15 0 6.6 7.8 3 18.3C0.7 25 0 31 0 38.3C0 47 0.8 55 2 62.4C3 68.6 3.9 73 5.4 77.6C9.4 90.6 16.4 97.5 28 97.5C39.6 97.5 46.6 90.6 50.6 77.6C52.1 73 53 68.6 54 62.4C55.2 55 56 47 56 38.3C56 31 55.3 25 53 18.3C49.4 7.8 41 0 28 0Z',
    WHITE,
  ) +
  socket(28, 28.1, 22.5, 20.5) +
  middle(28, 63.6, 'SONOFF', 4.4, { color: '#8C9499', weight: 700, spacing: 0.3 }) +
  part('button', disc(28, 75.4, 4.8, { fill: '#FAFBFB' }) + power(28, 75.6, 2.7, '#8C9499')) +
  twin(28, 75.4, 5.8, 4.7, [
    ['Wi-Fi', s.lamps.link, 'blue'],
    ['ON/OFF', false, 'red'],
  ])

/** NSPanel: glass with the display above two wide buttons in one frame. */
const nspanel: Template = (s) => {
  const on = s.lamps.power
  const [frame, keys] = ['#4A4D50', '#54585B']
  return (
    body(s, rounded(0, 0, 86, 86, 2.1), frame) +
    box(2.4, 2.5, 81.3, 62, { fill: '#121517', r: 0.7, stroke: '#000000', sw: 0.25 }) +
    path('M50 2.6H66L46 64.4H30Z', { fill: '#FFFFFF', opacity: 0.035 }) +
    part(
      'screen',
      box(8.5, 8.6, 69.1, 49.7, { fill: on ? '#1B2733' : '#181C1F', stroke: '#2C3236', sw: 0.3 }) +
        (on
          ? wifi(13.4, 14.4, 1.4, '#DCE6EA') +
            box(37.5, 12.4, 11, 1.7, { fill: '#DCE6EA', r: 0.5 }) +
            each(2, (line) =>
              each(4, (i) => {
                const [x, y] = [12.6 + i * 15.7, 18.6 + line * 18.6]
                return (
                  box(x, y, 13.7, 14.8, { fill: (i + line) % 3 ? '#2A3946' : '#2F7DA8', r: 1.6 }) +
                  disc(x + 6.85, y + 5.6, 2.6, { stroke: '#DCE6EA', sw: 0.5 }) +
                  box(x + 3.4, y + 11, 6.9, 1, { fill: '#DCE6EA', r: 0.4, opacity: 0.75 })
                )
              }),
            )
          : ''),
    ) +
    each(2, (i) => {
      const x = 2.4 + i * 40.8
      return part(
        'button',
        box(x, 66.2, 40.5, 17.4, { fill: keys, r: 0.7, stroke: '#000000', sw: 0.25 }) +
          box(x + 0.5, 66.7, 39.5, 0.5, { fill: '#FFFFFF', opacity: 0.16 }) +
          box(x + 0.5, 82.5, 39.5, 0.7, { fill: '#000000', opacity: 0.12 }),
      )
    })
  )
}

// --- Athom ------------------------------------------------------------------

/** Relay module in its case for the rail; the top opening shows the board. */
const relayModule: Template = (s) => {
  const [supply, gpio, relays] = [rowOf(s, 'supply'), rowOf(s, 'gpio'), rowOf(s, 'relays')]
  const cells = (x: number, y: number, h: number, names: string[]) =>
    names
      .map((t, i) =>
        t
          ? box(x + i * 5.23, y, 5.23, h, { stroke: '#A9B3CC', sw: 0.2 }) +
            middle(x + i * 5.23 + 3.3, y + h / 2, t, 2, { rotate: -90, color: '#262C33' })
          : '',
      )
      .join('')
  const block = (x: number, y: number, w: number, h: number, pins: Pin[], first: number, pitch: number) =>
    box(x, y, w, h, { fill: '#3FA262', r: 0.4, stroke: '#1C5B35', sw: 0.25 }) +
    box(x + 0.4, y + 0.4, w - 0.8, 0.8, { fill: '#FFFFFF', opacity: 0.22 }) +
    pins
      .map((p, i) =>
        contact(
          p,
          disc(first + i * pitch, y + h * 0.48, 2.05, { fill: '#1C5B35' }) +
            disc(first + i * pitch, y + h * 0.48, 1.75, { fill: '#A9B1B6', stroke: '#000000', sw: 0.15 }) +
            group(first + i * pitch, y + h * 0.48, box(-1.5, -0.25, 3, 0.5, { fill: '#39424A' }), -40),
        ),
      )
      .join('')
  const push = (i: number) =>
    box(108.6 + i * 4.82, 1.8, 3.4, 4.6, { fill: '#C3C9CD', r: 0.3, stroke: '#000000', sw: 0.15 }) +
    box(109.4 + i * 4.82, 2.8, 1.8, 2.6, { fill: '#D8C489', r: 0.3, stroke: '#000000', sw: 0.12 })
  const posts = [12, 163]
  return (
    each(2, (i) =>
      path(`M${36 + i * 93} 89.5H${46 + i * 93}L${n(44 + i * 93)} 92.7H${n(38 + i * 93)}Z`, {
        fill: '#D8372B',
        stroke: '#7A1710',
        sw: 0.2,
      }),
    ) +
    body(s, rounded(0, 0, 175, 90, 0.8), '#E5E7E7') +
    [4.4, 171.4]
      .flatMap((x) => [9.9, 80].map((y) => disc(x, y, 2, { fill: '#3B4247', stroke: '#20272C', sw: 0.25 })))
      .join('') +
    box(7.2, 0.2, 161.3, 89.6, { fill: '#F4F5F4', stroke: '#20272C', sw: 0.3, r: 0.8 }) +
    seam(18.6, 0.3, 18.6, 89.7) +
    seam(157.2, 0.3, 157.2, 89.7) +
    posts
      .flatMap((x) =>
        [5.6, 84.4].map(
          (y) => disc(x, y, 3, { fill: '#6B7276', stroke: '#20272C', sw: 0.25 }) + disc(x, y, 1.9, { fill: HOLE }),
        ),
      )
      .join('') +
    // Top opening: supply, USB-C, free pins, lamps and buttons.
    box(20.2, 0.3, 136, 7.1, { fill: '#17325A' }) +
    each(
      2,
      (i) => disc(24.2 + i * 5.3, 4.4, 1.9, { fill: '#C7CDD0' }) + disc(24.2 + i * 5.3, 4.4, 1.1, { fill: '#17325A' }),
    ) +
    block(38.8, 0.4, 15.8, 6.6, supply, 41.5, 5.05) +
    usb(60.2, 1.4, 'c') +
    block(71.8, 0.4, 21, 6.6, gpio, 74.4, 5.2) +
    each(
      8,
      (i) =>
        box(94.6 + i * 1.75, 2.2, 1.1, 2.6, { fill: '#D9DEE0', r: 0.2 }) +
        box(94.6 + i * 1.75, 3, 1.1, 1, { fill: '#8C959B' }),
    ) +
    part('button', each(8, push), 'Key 1 … Key 8') +
    part('button', push(8), 'RSTR') +
    box(20.2, 7.4, 136, 0.8, { fill: '#000000', opacity: 0.18 }) +
    // Bottom opening: eight relays with three terminals each.
    box(20.2, 80.2, 136, 9.6, { fill: '#17325A' }) +
    each(8, (i) => {
      const x = 20.3 + i * 17.1
      return block(x, 81, 15.9, 8.6, relays.slice(i * 3, i * 3 + 3), x + 2.8, 5.1)
    }) +
    box(20.2, 11.4, 136.4, 64.4, { fill: '#D4DAEC', stroke: '#8D97AE', sw: 0.25, r: 0.5 }) +
    cells(39.9, 15, 13, ['7-30V', 'GND', '5V', '', 'Type C', '', '3.3V', 'IO22', 'IO23', 'GND']) +
    cells(104.4, 15, 13, ['Key 8', 'Key 7', 'Key 6', 'Key 5', 'Key 4', 'Key 3', 'Key 2', 'Key 1', 'RSTR']) +
    label(49.4, 47, '8CH 10A WiFi Relay Module', { size: 6.6, color: '#262C33', weight: 700, max: 87 }) +
    label(49.8, 53.8, 'ESP32', { size: 5, color: '#262C33' }) +
    label(137, 53.8, 'Made in China', { size: 3.4, color: '#262C33', anchor: 'end' }) +
    cells(
      25,
      59,
      13,
      relays.map((p) => p.name),
    )
  )
}

/** Athom plug, seen from the front: the button is on its upper side. */
const athomPlug: Template = (s) =>
  box(19, -0.7, 12, 2, { fill: '#DDE0E1', stroke: '#20272C', sw: 0.2, r: 0.7 }) +
  body(s, rounded(0, 0, 50, 50, 15.5), WHITE) +
  path(rounded(1.4, 1.4, 47.2, 47.2, 14.4), { fill: '#F9FAF9', stroke: '#20272C', sw: 0.2, opacity: 0.7 }) +
  socket(25, 25, 20.7, 19.5, 90) +
  disc(25, 25, 1.9, { fill: '#DDE0E1', stroke: '#20272C', sw: 0.2 })

// --- NOUS -------------------------------------------------------------------

/** One module wide switch for the rail. */
const din: Template = (s) => {
  const [top, bottom] = [rowOf(s, 'power'), rowOf(s, 'load')]
  const grey = '#8B9296'
  return (
    box(5, 90.6, 9, 3.3, { fill: '#D5D9DA', stroke: '#20272C', sw: 0.25, r: 0.8 }) +
    body(s, rounded(0, 0, 19, 92, 0.9), WHITE) +
    [[top, 9.5, 5, 'Power'] as const, [bottom, 82.5, 88.9, 'Load'] as const]
      .map(
        ([pins, y, text, name]) =>
          pins.map((p, i) => clamp(5 + i * 8.9, y, 3.2, p, 20)).join('') +
          middle(2.6, text, pins[0]?.name ?? '', 2.6, { color: grey }) +
          middle(9.6, text, name, 2.2, { color: grey }) +
          middle(16.5, text, pins[1]?.name ?? '', 2.6, { color: grey }),
      )
      .join('') +
    box(-0.1, 21.6, 19.2, 1.4, { fill: '#000000', opacity: 0.1 }) +
    box(0, 22.8, 19, 46.6, { fill: '#FBFCFB', r: 0.8 }) +
    box(0, 22.8, 19, 46.6, { stroke: '#20272C', sw: 0.3, r: 0.8, opacity: 0.55 }) +
    box(0.4, 69.4, 18.2, 1.3, { fill: '#000000', opacity: 0.16 }) +
    middle(9.5, 29.6, 'NOUS', 4.4, { color: grey, weight: 700, spacing: 0.35 }) +
    middle(9.5, 33.8, 'TASMOTA', 2.4, { color: grey }) +
    box(4.9, 35.5, 9.3, 4, { stroke: grey, sw: 0.3, r: 0.6 }) +
    middle(9.55, 38.6, '16A', 3, { color: grey, weight: 700 }) +
    seam(0.2, 41, 18.8, 41) +
    wifi(3.5, 45.2, 1.9, grey) +
    led(9.4, 44, false, 'blue', { r: 1.3, off: '#8D969B', name: 'Status' }) +
    ['ON', 'OFF', 'Pair'].map((t, i) => label(13.2, 42.9 + i * 1.75, t, { size: 1.7, color: grey })).join('') +
    middle(9.5, 48.6, 'Status', 1.9, { color: grey, weight: 700 }) +
    part(
      'button',
      disc(9.5, 55.3, 4.9, { fill: '#0B9FE8', stroke: '#0A6FA3', sw: 0.25 }) + power(9.5, 55.7, 2.8, '#FFFFFF', 0.9),
    ) +
    label(0.7, 60.6, 'Power', { size: 1.2, color: grey, weight: 700 }) +
    label(0.7, 61.9, 'Monitoring', { size: 1.2, color: grey, weight: 700 }) +
    line(15.2, 57.8, 15.2, 61.6, grey, 0.2) +
    path('M17.4 57.8V59L16.6 60.2M17.4 60.4V61.6', { stroke: grey, sw: 0.2 }) +
    each(4, (i) => seam(0.3, 63.1 + i * 1.6, 18.7, 63.1 + i * 1.6))
  )
}

/** Field of the table on a flush module; `dc` is the name for direct current in its white corner. */
interface Field {
  from: number
  to: number
  name: string
  dc?: 'plus' | 'minus'
}

/** Flush module: seven places for terminals along the top edge, the wiring printed on the cover. */
const flush: Template = (s) => {
  const pins = rowOf(s, 'terminals')
  const places = s.param<number[]>('places', [1, 2, 3, 4, 5, 6, 7])
  const y = s.param('table', 7.5)
  const foot = y + 3.8
  // The white corners of the table lie above or below their diagonal.
  const above = s.param<string>('corner', 'below') === 'above'
  const [paper, blue, deep] = ['#FFFFFF', '#3F8BDD', '#2F62AE']
  const pen = { stroke: paper, sw: 0.16 }
  const at = (place: number) => 1 + place * 4.99
  const corner = (x: number, top: number, w: number, h: number) =>
    path(
      above
        ? `M${n(x)} ${n(top)}H${n(x + w)}L${n(x)} ${n(top + h)}Z`
        : `M${n(x)} ${n(top)}L${n(x + w)} ${n(top + h)}H${n(x)}Z`,
      { fill: paper },
    )
  const field = ({ from, to, name, dc }: Field) => {
    const w = to - from
    const [sx, sy] = [from + 1.5, above ? y + 1.7 : y + 2.6]
    return (
      (dc ? corner(from, y, w, 3.8) : '') +
      (dc === 'plus'
        ? line(sx, sy - 0.9, sx, sy + 0.9, blue, 0.35) + line(sx - 0.9, sy, sx + 0.9, sy, blue, 0.35)
        : '') +
      (dc === 'minus'
        ? line(sx, sy - 0.9, sx, sy + 0.6, blue, 0.35) + line(sx - 0.9, sy + 0.6, sx + 0.9, sy + 0.6, blue, 0.35)
        : '') +
      box(from, y, w, 3.8, pen) +
      middle(dc ? to - 1.2 : from + w / 2, y + (dc ? (above ? 3.4 : 2.3) : 2.8), name, dc ? 2.3 : 2.5, {
        color: paper,
        weight: 700,
        max: dc ? 2 : w - 0.8,
      })
    )
  }
  // What the maker prints below the table: loads and switches with the terminal they return to.
  const lamp = (x: number, to: number, down: number) =>
    path(`M${n(x)} ${n(foot)}V13.1M${n(x)} 15.7V${n(down)}${to === x ? '' : `H${n(to)}V${n(foot)}`}`, pen) +
    disc(x, 14.4, 1.3, pen) +
    line(x - 0.92, 13.48, x + 0.92, 15.32, paper, 0.16) +
    line(x - 0.92, 15.32, x + 0.92, 13.48, paper, 0.16)
  const contacts = (x: number, to: number, down: number) =>
    path(
      `M${n(x)} ${n(foot)}V13.2M${n(x - 1.5)} 13.1L${n(x)} 14.6V${n(down)}${to === x ? '' : `H${n(to)}V${n(foot)}`}`,
      pen,
    )
  const wiring = s.param<[kind: string, x: number, to: number, down: number][]>('wiring', [])
  const dashes = (d: string) => path(d, pen)
  const texts = s.param<[x: number, y: number, text: string][]>('texts', [])
  const [wx, wy, ww] = s.param<[number, number, number]>('range', [18, 25, 20])
  const word = s.param('word', 33.8)
  return (
    body(
      s,
      'M2.6 0H39.4Q42 0.2 42 2.8V26.4Q37.8 33 31.4 36.1Q21 37.9 10.6 36.1Q4.2 33 0 26.4V2.8Q0 0.2 2.6 0Z',
      '#4A93E4',
    ) +
    path(
      'M0.2 26.4Q4.4 32.9 10.6 35.9Q21 37.6 31.4 35.9Q37.6 32.9 41.8 26.4L40.8 26Q36.8 32 30.9 34.9Q21 36.5 11.1 34.9Q5.2 32 1.2 26Z',
      {
        fill: '#12305C',
        opacity: 0.3,
      },
    ) +
    box(3.4, 0.2, 35.4, 6.2, { fill: deep, stroke: '#16315E', sw: 0.2 }) +
    box(3.4, 0.2, 35.4, 0.8, { fill: paper, opacity: 0.16 }) +
    [18.5, 28.5].map((x) => line(x, 0.3, x, 6.3, '#16315E', 0.25)).join('') +
    (places.includes(3) ? '' : line(13.5, 0.3, 13.5, 6.3, '#16315E', 0.25)) +
    [8.5, 23.5, 33.5].map((x) => box(x - 0.2, 1.5, 0.4, 3.4, { fill: '#122A52', r: 0.2 })).join('') +
    box(1.1, 6.4, 39.8, 0.8, { fill: '#1C4988', opacity: 0.45 }) +
    line(1.1, 6.4, 40.9, 6.4, '#16315E', 0.2) +
    pins
      .map((p, i) => {
        const x = at(places[i] ?? i + 1)
        return contact(p, disc(x, 3.3, 1.9, { fill: '#122A52' }) + screw(x, 3.3, 1.68, 0))
      })
      .join('') +
    s.param<Field[]>('fields', []).map(field).join('') +
    wiring.map(([kind, x, to, down]) => (kind === 'lamp' ? lamp : contacts)(x, to, down)).join('') +
    s.param<string[]>('lines', []).map(dashes).join('') +
    s
      .param<[number, number][]>('joints', [])
      .map(([x, jy]) => disc(x, jy, 0.28, { fill: paper }))
      .join('') +
    (s.param('motor', false)
      ? disc(18.2, 23.8, 2.1, pen) +
        middle(18.2, 24.7, 'M', 2.4, { color: paper, weight: 600 }) +
        ['M5.9 11.3V26.4H18.2V25.9', 'M11.6 11.3V23.8H16.1', 'M27.5 11.3V23.8H20.3']
          .map((d) => path(d, { stroke: paper, sw: 0.16, opacity: 0.6 }))
          .join('')
      : '') +
    texts.map(([x, ty, t]) => label(x, ty, t, { size: 1.9, color: paper, weight: 600 })).join('') +
    corner(wx, wy, ww, 4.1) +
    label(wx + 0.3, above ? wy + 1.7 : wy + 3.7, s.param('dc', ''), { size: 1.9, color: blue, weight: 600 }) +
    middle(21.4, word, 'NOUS', 4.8, { color: paper, weight: 700, spacing: 0.6 })
  )
}

/** NOUS A1T, seen from the front: a clear ring that lights up around the socket. */
const nousPlug: Template = (s) => {
  const arc = (from: number, to: number, color: string) => {
    const at = (deg: number) => {
      const a = (deg * Math.PI) / 180
      return `${n(23 + 15.4 * Math.cos(a))} ${n(23 + 15.4 * Math.sin(a))}`
    }
    return path(`M${at(from)}A15.4 15.4 0 0 1 ${at(to)}`, { stroke: color, sw: 2.6 })
  }
  const print =
    disc(23, 23, 16.7, { fill: '#F7F8F8' }) +
    ['#3FAE49', '#A9CB3A', '#E9D32F', '#F0A92B', '#E8702A']
      .map((c, i) => arc(205 + i * 26, 231.4 + i * 26, c))
      .join('') +
    middle(23, 18.4, 'TASMOTA', 3.6, { color: '#262C33', spacing: 0.3 })
  return (
    body(s, 'M23 0A23 23 0 0 1 23 46A23 23 0 0 1 23 0Z', '#EEF0F0') +
    socket(23, 23, 20.9, 19.4, 0, print, true) +
    ring(23, 23, 22.7, 21, false, 'LED', '#C6D6DE')
  )
}

export const sonoff: Record<string, Template> = {
  'sonoff-basic': basic,
  'sonoff-mini': mini,
  'sonoff-4ch': fourChannel,
  'sonoff-dual': dual,
  'sonoff-pow': meter,
  'sonoff-th': meter,
  'sonoff-s26': s26,
  'sonoff-nspanel': nspanel,
  'athom-relay': relayModule,
  'athom-plug': athomPlug,
  'nous-din': din,
  'nous-module': flush,
  'nous-plug': nousPlug,
}
