/**
 * ESP devices with a housing. Bare boards are in `boards.ts`. Measured from the size drawings and
 * pictures of their manufacturers; contacts that point to the back or the side have no place here.
 */
import type { Pin } from '../api/types.ts'
import {
  box,
  button,
  contacts,
  cover,
  disc,
  each,
  group,
  housing,
  type Layers,
  label,
  lcd,
  led,
  line,
  type PartKind,
  part,
  path,
  recess,
  type Scene,
  screen,
  seam,
  type Template,
} from './kit.ts'
import { METAL, pinTitle } from './pcb.ts'

const HOLE = '#0A0D0E'
const GOLD = '#D9B45B'
const n = (v: number) => String(Math.round(v * 100) / 100)

/** Contacts of a row of the model. */
const rowOf = (s: Scene, id: string): Pin[] => s.model.pins.find((r) => r.id === id)?.pins ?? []
const nameOf = (p: Pin | undefined) => (p ? pinTitle(p) : '')
const contact = (p: Pin | undefined, art: string) => part('pin', art, nameOf(p))

/** Slotted screw of a terminal, in its seat. */
const seat = (cx: number, cy: number, r: number) => disc(cx, cy, r + 0.3, { fill: '#000000', opacity: 0.5 })
const head = (cx: number, cy: number, r: number, turn: number) =>
  disc(cx, cy, r, { fill: '#A9B1B6', stroke: '#000000', sw: 0.15 }) +
  group(cx, cy, box(-r * 0.85, -r * 0.14, r * 1.7, r * 0.28, { fill: '#39424A' }), turn)
const slotted = (cx: number, cy: number, r: number, turn = -35) => seat(cx, cy, r) + head(cx, cy, r, turn)

/** Metal shell of a USB-C socket from above, its mouth at the lower edge or, `right`, at the right one. */
const usbShell = (x: number, y: number, w: number, h: number, right = false) =>
  part(
    'usb_c',
    box(x, y, w, h, { fill: METAL, r: 0.5, stroke: '#000000', sw: 0.15 }) +
      box(x + 0.4, y + 0.3, w - 0.8, 0.4, { fill: '#FFFFFF', opacity: 0.5 }) +
      (right
        ? box(x + w * 0.3, y + h * 0.18, 1.1, 0.8, { fill: '#33393D' }) +
          box(x + w * 0.3, y + h * 0.7, 1.1, 0.8, { fill: '#33393D' }) +
          box(x + w - 0.6, y + 0.6, 0.6, h - 1.2, { fill: '#1B2023' })
        : box(x + w * 0.18, y + h * 0.3, 0.8, 1.1, { fill: '#33393D' }) +
          box(x + w * 0.7, y + h * 0.3, 0.8, 1.1, { fill: '#33393D' }) +
          box(x + 0.6, y + h - 0.6, w - 1.2, 0.6, { fill: '#1B2023' })),
  )

/** A socket in the side wall: from the front only its rim shows. */
const rim = (kind: PartKind | '', x: number, y: number, w: number, h: number, fill: string, name = '') => {
  const art = box(x, y, w, h, { fill, r: Math.min(w, h) * 0.3, stroke: '#000000', sw: 0.15 })
  return kind ? part(kind, art, name) : art
}

/** Body with wide round corners; its shading follows them. */
const rounded = (x: number, y: number, w: number, h: number, fill: string, r: number) => {
  const q = r - 0.6
  const [a, b, c, d] = [x + 0.6, x + w - 0.6, y + h - 0.6, y + h - r]
  return (
    box(x, y, w, h, { fill, r }) +
    box(x + 0.4, y + 0.4, w - 0.8, h - 0.8, { stroke: '#FFFFFF', sw: 0.5, r: r - 0.4, opacity: 0.25 }) +
    path(
      `M${n(a)} ${n(d)}A${n(q)} ${n(q)} 0 0 0 ${n(a + q)} ${n(c)}H${n(b - q)}A${n(q)} ${n(q)} 0 0 0 ${n(b)} ${n(d)}V${n(y + r)}`,
      { stroke: '#000000', sw: 1, opacity: 0.16 },
    ) +
    box(x, y, w, h, { stroke: '#0B0F12', sw: 0.35, r, opacity: 0.55 })
  )
}

/** Letters moulded into the housing. */
const moulded = (
  x: number,
  y: number,
  text: string,
  size: number,
  dark: string,
  anchor: 'start' | 'middle' = 'middle',
  light = '#FFFFFF',
) =>
  label(x + size * 0.04, y + size * 0.05, text, { size, anchor, color: light, weight: 700 }) +
  label(x, y, text, { size, anchor, color: dark, weight: 700 })

// ---------------------------------------------------------------- M5Stack

/** Cube of 24 mm: with a push button over the whole front, or with a display that is the button. */
const atom: Template = (s) => {
  s.shadow.r = 3
  const body = s.param('body', '#A3A6A9')
  const white = s.param<string>('face', 'button') === 'screen'
  const front =
    rounded(0, 0, 24, 24, body, 3) + box(1, 1, 22, 22, { stroke: '#FFFFFF', sw: 0.25, r: 2.2, opacity: 0.35 })
  if (white)
    return (
      front +
      box(3.4, 3.4, 17.2, 17.05, { stroke: '#000000', sw: 0.35, r: 1.7, opacity: 0.35 }) +
      box(3.95, 3.95, 16.1, 15.95, { fill: '#0B0E10', r: 1.2 }) +
      screen(4.35, 4.3, 15.3, 15.25, s.lamps.power) +
      box(6, 22.4, 14.5, 1.6, { fill: '#1B1E21', r: 0.3 }) +
      rim('usb_c', 9.9, 22.7, 4.6, 1.3, METAL) +
      [6.2, 14.7].map((x) => box(x, 22.6, 3.4, 1.4, { fill: '#F4F3EC', r: 0.25, stroke: '#000000', sw: 0.1 })).join('')
    )
  return (
    front +
    // Reset button in the side wall.
    box(0, 4.6, 2.5, 5.8, { fill: '#000000', r: 0.5, opacity: 0.16 }) +
    part('button', box(-0.4, 5.6, 1.3, 3.8, { fill: '#6F7376', r: 0.4, stroke: '#000000', sw: 0.15 }), 'RST') +
    part(
      'button',
      box(5.4, 4.6, 13.1, 13, { fill: '#FFFFFF', r: 2.3, opacity: 0.1 }) +
        path('M5.4 17.4V6.9A2.3 2.3 0 0 1 7.7 4.6H16.2A2.3 2.3 0 0 1 18.5 6.9V17.4', { stroke: '#2A2D30', sw: 0.6 }) +
        path('M6.2 17.2V7A1.6 1.6 0 0 1 7.8 5.4H16.1A1.6 1.6 0 0 1 17.7 7V17.2', {
          stroke: '#FFFFFF',
          sw: 0.25,
          opacity: 0.45,
        }),
    ) +
    led(12, 11.95, false, 'white', { w: 2.8, h: 0.7, off: '#E9ECEC', name: 'RGB' }) +
    box(7.7, 15.9, 8.8, 8.1, { fill: '#000000', r: 0.8, opacity: 0.35 }) +
    usbShell(8.5, 16.4, 7.2, 7.6)
  )
}

const stick: Template = (s) => {
  s.shadow.r = 3
  return (
    // Side buttons and the sockets of the narrow sides stand a little out of the body.
    part('button', box(23.4, 13.7, 1.3, 4.5, { fill: '#D98A0B', r: 0.4, stroke: '#000000', sw: 0.15 }), 'B') +
    part('button', box(-0.7, 35.8, 1.3, 5.2, { fill: '#D98A0B', r: 0.4, stroke: '#000000', sw: 0.15 }), 'C') +
    rounded(0, 0, 24, 48, '#FFB31F', 3) +
    box(1, 1, 22, 46, { stroke: '#FFFFFF', sw: 0.25, r: 2.2, opacity: 0.4 }) +
    box(3.3, 2.4, 17.2, 27, { fill: '#D98A0B', r: 1.4, opacity: 0.55 }) +
    box(3.7, 2.8, 16.4, 26.2, { fill: '#0B0E10', r: 1.1 }) +
    screen(4.5, 3.5, 14.9, 24.8, s.lamps.power) +
    part(
      'button',
      path('M4.7 41.5V34.9A1.3 1.3 0 0 1 6 33.6H18A1.3 1.3 0 0 1 19.3 34.9V41.5', { stroke: '#8A5602', sw: 0.5 }) +
        moulded(12.1, 41.4, 'M5', 8, '#DE9614', 'middle', '#FFCE6B'),
      'A',
    ) +
    box(5, 46.7, 14, 1.3, { fill: '#8A5602', r: 0.3, opacity: 0.6 }) +
    rim('usb_c', 7.6, 46.9, 8.8, 1.1, METAL) +
    box(2, 0, 20, 0.8, { fill: '#1B1E21', r: 0.3, opacity: 0.75 })
  )
}

const dial: Template = (s) => {
  s.shadow = { top: 0, r: 25.5 }
  const c = 25.5
  const at = (r: number, deg: number) => {
    const a = (deg * Math.PI) / 180
    return `${n(c + r * Math.sin(a))} ${n(c - r * Math.cos(a))}`
  }
  const glass = s.lamps.power
    ? disc(c, c, 16.2, { fill: '#10243A' }) +
      path(`M${at(13, -135)}A13 13 0 1 1 ${at(13, 135)}`, { stroke: '#2E4A66', sw: 2 }) +
      path(`M${at(13, -135)}A13 13 0 0 1 ${at(13, 40)}`, { stroke: '#3D9BFF', sw: 2 }) +
      each(11, (i) => path(`M${at(10.6, -135 + i * 27)}L${at(9.4, -135 + i * 27)}`, { stroke: '#8FB4D6', sw: 0.35 })) +
      path(`M${at(1, -50)}L${at(9.6, 40)}L${at(1, 130)}Z`, { fill: '#DCE8F5' }) +
      disc(c, c, 1.5, { fill: '#DCE8F5' })
    : disc(c, c, 16.2, { fill: '#14181B' }) +
      path(`M${at(16, 20)}L${at(16, 50)}L${at(16, 200)}L${at(16, 230)}Z`, { fill: '#FFFFFF', opacity: 0.045 })
  return (
    disc(c, c, c, { fill: '#6E7073', stroke: '#0B0F12', sw: 0.3 }) +
    each(32, (i) => path(`M${at(24.1, i * 11.25)}L${at(25.4, i * 11.25)}`, { stroke: '#3A3D40', sw: 0.7 })) +
    disc(c, c, 23.9, { fill: '#15181A' }) +
    disc(c, c, 23.5, { fill: '#FF9210' }) +
    disc(c, c, 23.2, { stroke: '#FFFFFF', sw: 0.35, opacity: 0.35 }) +
    path(`M${n(c - 2.5)} 5.6L${c} 3.3L${n(c + 2.5)} 5.6`, { stroke: '#B45F00', sw: 0.8 }) +
    label(c, 47.4, 'M5', { size: 3.4, anchor: 'middle', color: '#B45F00', weight: 700 }) +
    disc(c, c, 18.1, { fill: '#B45F00', opacity: 0.6 }) +
    disc(c, c, 17.7, { fill: '#0B0E10' }) +
    part('screen', glass)
  )
}

const core: Template = (s) => {
  const face = s.param<string>('face', 'basic')
  const lit = s.lamps.power
  if (face === 'cores3') {
    const top = 7.5
    const body = '#4B4D4F'
    s.shadow = { top: s.h, r: 0 }
    const ear = (cx: number, cy: number) =>
      box(cx - 3.5, Math.min(cy, cy < 30 ? cy : cy - 6), 7, 6, { fill: body }) +
      disc(cx, cy, 3.5, { fill: body, stroke: '#0B0F12', sw: 0.25 }) +
      disc(cx, cy, 1.9, { fill: '#33363A' }) +
      disc(cx, cy, 1.5, { fill: '#D9DDE0', stroke: '#0B0F12', sw: 0.15 })
    return (
      box(0.8, top + 1.4, 54, 54, { fill: 'black', r: 5, opacity: 0.18 }) +
      // Base for the rail: a handle and four ears to screw it to a wall.
      path(`M19 ${top + 0.5}L21 3.5H33L35 ${top + 0.5}Z`, { fill: '#3C3F42', stroke: '#0B0F12', sw: 0.25 }) +
      box(24, 4.4, 6, 1, { fill: '#000000', r: 0.4, opacity: 0.4 }) +
      [12, 42].map((x) => ear(x, 3.6) + ear(x, s.h - 3.6)).join('') +
      rounded(0, top, 54, 54, body, 5) +
      box(1.5, top + 1.5, 51, 51, { fill: '#0B0E10', r: 3.6 }) +
      screen(6.2, top + 11.3, 41.7, 31.4, lit) +
      disc(27, top + 48.1, 2.6, { fill: '#E07A1F' }) +
      disc(27, top + 48.1, 2.1, { fill: '#15181A' }) +
      disc(27, top + 48.1, 1.2, { fill: '#1C3350' }) +
      disc(26.6, top + 47.7, 0.35, { fill: '#FFFFFF', opacity: 0.7 }) +
      [33.6, 36].map((x) => disc(x, top + 48.1, 0.5, { fill: '#3B2A2A' })).join('') +
      [13, 41].map((x) => box(x - 1.2, top + 47, 2.4, 0.6, { fill: '#2B3035', r: 0.3 })).join('') +
      part('button', box(-0.6, top + 9, 1.2, 7, { fill: '#2B2D30', r: 0.4, stroke: '#000000', sw: 0.15 }), 'PWR') +
      rim('usb_c', -0.4, top + 21, 1, 9, METAL) +
      rim('', -0.5, top + 35, 1.1, 10.5, '#C8262D')
    )
  }
  s.shadow.r = 5
  if (face === 'core2')
    return (
      rounded(0, 0, 54, 54, '#EEEFF0', 5) +
      box(1.6, 1.5, 50.8, 50.3, { fill: '#0B0E10', r: 3.5 }) +
      box(2, 1.9, 50, 49.5, { stroke: '#FFFFFF', sw: 0.2, r: 3.2, opacity: 0.12 }) +
      screen(6.1, 11.4, 41.8, 30.5, lit) +
      // Three touch buttons, printed as red rings.
      [13.4, 27, 40.5].map((x) => disc(x, 44.6, 1.1, { stroke: '#D5262D', sw: 0.45 })).join('') +
      part('button', box(-0.6, 9, 1.2, 7, { fill: '#C9CDD0', r: 0.4, stroke: '#000000', sw: 0.15 }), 'PWR') +
      rim('usb_c', -0.4, 21, 1, 9, METAL) +
      rim('', -0.5, 35, 1.1, 10.5, '#C8262D') +
      part('button', box(12, 53.4, 4, 1.1, { fill: '#C9CDD0', r: 0.3, stroke: '#000000', sw: 0.15 }), 'RST') +
      rim('card', 21, 53.3, 12, 0.9, '#1B2023', 'microSD')
    )
  return (
    rounded(0, 0, 54, 54, '#2B2C2E', 5) +
    box(1.2, 1.2, 51.6, 51.6, { stroke: '#000000', sw: 0.5, r: 4, opacity: 0.7 }) +
    box(1.7, 1.7, 50.6, 50.6, { stroke: '#FFFFFF', sw: 0.2, r: 3.6, opacity: 0.18 }) +
    box(5, 10.6, 44, 33, { fill: '#0B0E10', r: 0.8 }) +
    screen(6.5, 11.9, 41.1, 30.6, lit) +
    (
      [
        [11.1, 7.9, 'A'],
        [23.1, 7.9, 'B'],
        [35.1, 7.8, 'C'],
      ] as const
    )
      .map(([x, w, name]) =>
        part(
          'button',
          box(x - 0.4, 45.2, w + 0.8, 5.6, { fill: '#000000', r: 1.1, opacity: 0.7 }) +
            box(x, 45.6, w, 4.8, { fill: '#C6CACD', r: 0.9, stroke: '#000000', sw: 0.15 }) +
            box(x + 0.5, 45.9, w - 1, 0.6, { fill: '#FFFFFF', opacity: 0.7, r: 0.3 }),
          name,
        ),
      )
      .join('') +
    part('button', box(-0.7, 10, 1.3, 8, { fill: '#C8262D', r: 0.4, stroke: '#000000', sw: 0.15 }), 'Power') +
    rim('usb_c', -0.4, 21, 1, 9, METAL) +
    rim('', -0.5, 35, 1.1, 10.5, '#C8262D') +
    rim('card', 21, 53.3, 12, 0.9, '#0B0E10', 'microSD')
  )
}

const tab: Template = (s) => {
  s.shadow.r = 3
  const h = s.h
  return (
    part('button', box(-0.6, 7.9, 1.2, 8, { fill: '#C9CDD0', r: 0.4, stroke: '#000000', sw: 0.15 }), 'Power') +
    rounded(0, 0, s.w, h, '#ECEDEE', 3) +
    box(1.2, 1.2, s.w - 2.4, h - 2.4, { fill: '#0B0E10', r: 2.2 }) +
    box(1.6, 1.6, s.w - 3.2, h - 3.2, { stroke: '#FFFFFF', sw: 0.2, r: 1.9, opacity: 0.12 }) +
    screen(6, 9, 110.4, 62.3, s.lamps.power) +
    disc(123.3, 40, 2.4, { fill: '#1A1E21' }) +
    disc(123.3, 40, 1.75, { fill: '#0B1A2B', stroke: '#3A4247', sw: 0.3 }) +
    disc(123.3, 40, 0.8, { fill: '#1C3350' }) +
    disc(122.9, 39.6, 0.3, { fill: '#FFFFFF', opacity: 0.7 }) +
    [23.5, 57.5].map((x) => disc(x, 3.5, 0.45, { fill: '#3A4247' })).join('') +
    rim('usb_a', -0.3, 18.6, 1, 12.7, METAL) +
    rim('usb_c', -0.3, 35.9, 1, 8.5, METAL) +
    rim('', -0.3, 50.2, 0.9, 5.7, '#1B1E21') +
    rim('', -0.4, 61, 1.1, 10.3, '#C8262D') +
    // Sockets for two antennas; beside the card slot the 5 × 2 socket and the thread of a tripod.
    [16.2, 65].map((x) => rim('', x - 2, -0.4, 4, 0.9, GOLD)).join('') +
    rim('', 19.2, h - 0.5, 13.5, 0.9, '#1B1E21') +
    rim('card', 42, h - 0.5, 13.5, 0.9, '#1B2023', 'microSD') +
    rim('', 59.8, h - 0.5, 8.4, 0.9, GOLD)
  )
}

const poesp32: Template = (s) => {
  s.shadow.r = 4
  const [w, h] = [s.w, s.h]
  const pins = rowOf(s, 'PORT.C')
  const tiles = [
    ['G', '#1D2023', '#FFFFFF'],
    ['5V', '#D5262D', '#FFFFFF'],
    ['Tx', '#F2C230', '#20262B'],
    ['Rx', '#FFFFFF', '#20262B'],
  ] as const
  return (
    rounded(0, 0, w, h, '#5B5E60', 4) +
    box(1, 1, w - 2, h - 2, { stroke: '#FFFFFF', sw: 0.25, r: 3.2, opacity: 0.18 }) +
    [0, w - 1.3].map((x) => box(x, 11, 1.3, 10, { fill: '#000000', r: 0.5, opacity: 0.35 })).join('') +
    // Label with a picture of what is at each end.
    box(3.6, 3, 18.6, 51.8, { fill: '#D9DBDC', r: 1.4 }) +
    label(w / 2, 6.2, 'RJ45', { size: 3, anchor: 'middle', weight: 700, color: '#3A3F43' }) +
    box(8, 7.4, 10, 13.2, { fill: '#F4F5F5', r: 0.6, stroke: '#4B5054', sw: 0.4 }) +
    each(8, (i) => box(8.9 + i * 1.06, 8, 0.6, 3.4, { fill: GOLD })) +
    box(10.7, 13, 4.6, 6.4, { fill: '#E2787C', r: 0.4, stroke: '#4B5054', sw: 0.25 }) +
    label(w / 2, 24.7, 'LAN', { size: 3, anchor: 'middle', weight: 700, color: '#3A3F43' }) +
    box(3.6, 26, 18.6, 7, { fill: '#FFFFFF' }) +
    label(4.5, 30.8, 'PoE', { size: 3.7, weight: 700, color: '#2C6FB7' }) +
    label(11.6, 30.8, 'SP32', { size: 3.7, weight: 700, color: '#D5262D' }) +
    label(w / 2, 35.4, 'IEEE802.3 AF', { size: 1.9, anchor: 'middle', color: '#3A3F43', weight: 600 }) +
    label(w / 2, 37.8, '6W', { size: 2.2, anchor: 'middle', color: '#2C6FB7', weight: 700 }) +
    label(w / 2, 41.4, 'UART', { size: 3, anchor: 'middle', color: '#2C6FB7', weight: 700 }) +
    // The colours of the four wires stand in the order of the contacts.
    tiles
      .map(([name, fill, ink], i) =>
        contact(
          pins[i],
          box(8.4 + i * 2.3, 42.2, 2.2, 2.2, { fill, stroke: '#4B5054', sw: 0.12 }) +
            label(9.5 + i * 2.3, 43.85, name, { size: 1.3, anchor: 'middle', color: ink, weight: 700 }),
        ),
      )
      .join('') +
    box(8.4, 45, 9.2, 8.6, { fill: '#F4F5F5', r: 0.5, stroke: '#4B5054', sw: 0.35 }) +
    box(7.4, 46.6, 11.2, 2.2, { fill: '#F4F5F5', r: 0.4, stroke: '#4B5054', sw: 0.35 }) +
    each(4, (i) => box(9.4 + i * 2, 49.6, 1.2, 3.4, { fill: '#B9BEC1' })) +
    [5, 20.9]
      .map(
        (x) => disc(x, 60, 3, { fill: '#44474A' }) + disc(x, 60, 1.6, { fill: '#D9DDE0', stroke: '#1B1E21', sw: 0.2 }),
      )
      .join('') +
    // Both sockets open to the narrow sides: the network one at the upper end, the serial one at the lower.
    box(4.8, -0.6, 16.4, 1.6, { fill: METAL, r: 0.3, stroke: '#000000', sw: 0.15 }) +
    box(7.6, h - 1.1, 10.8, 1.8, { fill: '#2C6FB7', r: 0.4, stroke: '#000000', sw: 0.15 }) +
    box(8.6, h + 0.1, 8.8, 0.6, { fill: '#123A66' })
  )
}

/** Small socket for four-wire cables, seen from the front. */
const grove = (x: number, y: number, w: number, h: number, fill: string, pins: Pin[], first: number, name: string) =>
  part(
    'connector',
    box(x, y, w, h, { fill, r: 0.5, stroke: '#000000', sw: 0.2 }) +
      box(x + 0.9, y + 0.9, w - 1.8, h - 1.8, { fill: '#000000', r: 0.2, opacity: 0.45 }) +
      box(x + w / 2 - 1.6, y + h - 1, 3.2, 1, { fill, r: 0.2 }),
    name,
  ) +
  each(4, (i) =>
    contact(pins[i], box(first + i * 2 - 0.35, y + h * 0.36, 0.7, 1.5, { fill: GOLD, stroke: '#6E5A26', sw: 0.1 })),
  )

const stamplc: Template = (s) => {
  s.shadow = { top: s.h, r: 0 }
  const H = 77
  const body = '#ECECEE'
  const ink = '#3A3F43'
  const inputs = rowOf(s, 'inputs')
  const relays = rowOf(s, 'relays')
  const shape = `M2 2H11.4L14.6 0H70A2 2 0 0 1 72 2V${H - 2}A2 2 0 0 1 70 ${H}H2A2 2 0 0 1 0 ${H - 2}V4A2 2 0 0 1 2 2Z`
  const cells = (y: number, list: [string, string, number][]) => {
    let x = 2.5
    return list
      .map(([text, fill, w]) => {
        const art =
          box(x, y, w - 0.5, 3.4, { fill, r: 0.4 }) +
          label(x + (w - 0.5) / 2, y + 2.3, text, {
            size: 1.55,
            anchor: 'middle',
            color: fill === '#FFFFFF' ? ink : '#FFFFFF',
            weight: 600,
            max: w - 1.1,
          })
        x += w
        return art
      })
      .join('')
  }
  const badge = (x: number, fill: string, name: string, first: number, row: Pin[]) =>
    box(x, 50.3, 10, 2.7, { fill, r: 0.4 }) +
    label(x + 5, 52.4, name, { size: 2, anchor: 'middle', color: '#FFFFFF', weight: 700 }) +
    row
      .map((p, i) =>
        label(first + i * 2.2 - 0.3, 55, p.name, { size: 1.05, anchor: 'middle', color: ink, weight: 600 }),
      )
      .join('')
  return (
    path(shape, { fill: '#000000', opacity: 0.18 }).replace('<path', '<path transform="translate(0.8 1.4)"') +
    // Foot of the rail clip below the housing.
    box(29, H - 1, 14, 4, { fill: '#D3D5D8', r: 0.8, stroke: '#0B0F12', sw: 0.25 }) +
    box(33, H + 1, 6, 0.9, { fill: '#000000', r: 0.3, opacity: 0.4 }) +
    // Hidden under the outline: gives the sides their colour, see `bodyColor`.
    box(1, 3, 70, H - 4, { fill: body }) +
    path(shape, { fill: body, stroke: '#0B0F12', sw: 0.35 }) +
    box(0, H - 1.4, 72, 1.4, { fill: '#000000', r: 1, opacity: 0.1 }) +
    box(2, 4, 7, 5, { fill: '#C9CBCE', r: 2.5, stroke: '#9A9DA1', sw: 0.25 }) +
    box(3.6, 5.3, 3.8, 2.4, { fill: '#8B8F93', r: 1.2 }) +
    // Supply and inputs.
    box(30.3, 1.4, 40.2, 3.4, { fill: '#FFFFFF', r: 0.5 }) +
    inputs
      .map((p, i) => {
        const x = 17 + i * 5
        return contact(
          p,
          slotted(x, 7.6, 1.85, i % 2 ? 25 : -40) +
            label(x, i < 3 ? 4.6 : 3.9, p.name, {
              size: i < 3 ? 2.8 : 1.8,
              anchor: 'middle',
              color: i < 3 ? '#6B7075' : ink,
              weight: 700,
            }),
        )
      })
      .join('') +
    line(29.5, 2, 29.5, 10, '#9A9DA1', 0.3) +
    seam(0.4, 10.8, 71.6, 10.8) +
    // Label beside the display with the lamp and the reset button.
    box(1.4, 12.3, 9.8, 31.7, { fill: '#FFFFFF', r: 0.6, stroke: '#C4C7CA', sw: 0.15 }) +
    label(6.3, 14.6, 'LED', { size: 1.7, anchor: 'middle', color: ink, weight: 700 }) +
    led(6.3, 16.6, false, 'white', { r: 1, off: '#E9ECEC', name: 'RGB' }) +
    label(6.3, 20.4, 'PRESS:RST', { size: 1.4, anchor: 'middle', color: '#D5262D', weight: 700, max: 8.8 }) +
    label(6.3, 22.4, 'HOLD:BOOT', { size: 1.4, anchor: 'middle', color: '#2C6FB7', weight: 700, max: 8.8 }) +
    part(
      'button',
      disc(6.3, 26.2, 2, { fill: '#D5D8DA', stroke: '#8B8F93', sw: 0.25 }) + disc(6.3, 26.2, 1.1, { fill: '#8B8F93' }),
      'RESET/BOOT',
    ) +
    each(5, (i) => box(2.6, 30 + i * 1.7, i === 4 ? 4.6 : 7.4, 0.5, { fill: '#B9BEC1' })) +
    box(1.4, 40.8, 9.8, 3.2, { fill: '#F2C230', r: 0.5 }) +
    label(6.3, 43.2, 'NOTE', { size: 2.1, anchor: 'middle', color: '#20262B', weight: 700 }) +
    // Display.
    box(12.4, 14.8, 28, 18.2, { fill: '#17191C', r: 1 }) +
    screen(13.8, 16.2, 25.2, 15.3, s.lamps.power) +
    moulded(45, 16.4, 'M5', 5, '#C2C5C8') +
    // Processor module in its bay.
    box(51.4, 12.6, 13.2, 7, { stroke: '#17191C', sw: 1.1, r: 2 }) +
    box(45.5, 17.5, 25, 18.7, { fill: '#1B1D20', r: 1.2, stroke: '#000000', sw: 0.2 }) +
    box(47, 19.2, 17.4, 15.4, { fill: '#F4F5F5', r: 0.6 }) +
    label(48.2, 22.6, 'STAMP S3A', { size: 2.4, color: '#20262B', weight: 700 }) +
    label(48.2, 25.4, 'ESP32-S3FN8', { size: 1.8, color: '#20262B', weight: 600 }) +
    each(4, (i) => box(48.2, 27.4 + i * 1.6, i === 3 ? 8 : 14.4, 0.45, { fill: '#B9BEC1' })) +
    box(65, 23.2, 7, 8.1, { fill: '#0B0E10', r: 0.6 }) +
    usbShell(65.6, 23.8, 6.4, 6.9, true) +
    ['A', 'B', 'C'].map((t, i) => part('button', button(12.2 + i * 10.1, 37, 8.1, 5, '#3A3A3C', t), t)).join('') +
    grove(43.7, 37.5, 10.5, 5.7, '#C8262D', rowOf(s, 'PORT.A'), 46, 'PORT.A') +
    grove(55.6, 37.5, 10.5, 5.7, '#2C6FB7', rowOf(s, 'PORT.C'), 57.9, 'PORT.C') +
    seam(0.4, 48, 71.6, 48) +
    // Overview printed on the lower cover.
    box(2.5, 50.3, 18.4, 6.2, { fill: '#17191C', r: 0.5 }) +
    box(20.9, 50.3, 12.1, 6.2, { fill: '#2C6FB7', r: 0.5 }) +
    label(11.7, 55.2, 'STAM', { size: 5, anchor: 'middle', color: '#FFFFFF', weight: 700, max: 16 }) +
    label(26.9, 55.2, 'PLC', { size: 5, anchor: 'middle', color: '#FFFFFF', weight: 700, max: 10 }) +
    box(34.6, 50.3, 7.8, 6.2, { fill: '#17191C', r: 0.5 }) +
    label(38.5, 53, 'STAMP', { size: 1.9, anchor: 'middle', color: '#FFFFFF', weight: 700 }) +
    label(38.5, 55.4, 'S3A', { size: 2, anchor: 'middle', color: '#F2C230', weight: 700 }) +
    badge(44, '#C8262D', 'PORT.A', 46, rowOf(s, 'PORT.A')) +
    badge(56, '#2C6FB7', 'PORT.C', 58, rowOf(s, 'PORT.C')) +
    cells(57.2, [
      ['INPUT x8', '#2F9E58', 9.5],
      ['5~36VDC', '#2F9E58', 9.5],
      ['PWR-CAN', '#FFFFFF', 10],
      ['TF-Card', '#FFFFFF', 9],
      ['GPIO.EXT', '#FFFFFF', 10],
      ['1.14" LCD', '#FFFFFF', 10.5],
      ['RTC', '#FFFFFF', 8],
    ]) +
    cells(61.1, [
      ['RELAY x4', '#C8262D', 11],
      ['PWR-485', '#FFFFFF', 11],
      ['Grove x2', '#FFFFFF', 11],
      ['KEY x3', '#FFFFFF', 11],
      ['BUZZER', '#FFFFFF', 11.5],
      ['LM75', '#FFFFFF', 11],
    ]) +
    // Relays.
    relays
      .map((p, i) => {
        const x = 4.9 + (i % 3) * 5 + Math.floor(i / 3) * 17.4
        return contact(
          p,
          slotted(x, 68.4, 1.8, i % 2 ? 20 : -30) +
            label(x, 72.4, ['N.O', 'COM', 'N.C'][i % 3]!, { size: 1.6, anchor: 'middle', color: ink, weight: 600 }),
        )
      })
      .join('') +
    each(4, (i) => {
      const x = 4.9 + i * 17.4
      return (
        (i ? line(x - 3.7, 65.6, x - 3.7, 75.6, '#9A9DA1', 0.3) : '') +
        label(x + 0.6, 75.1, String(i + 1), { size: 3, color: ink, weight: 700 }) +
        label(x + 3.2, 74.9, 'RELAY', { size: 2, color: '#E07A1F', weight: 700 })
      )
    })
  )
}

// ---------------------------------------------------------------- NORVI

const norvi: Template = (s) => {
  const { lamps } = s
  // The front prints other names than the tables of the manual: here the order and the names of the print.
  const ordered = (row: string, list: [string, string][]) => {
    const pins = rowOf(s, row)
    return list.map(([own, printed]) => ({ pin: pins.find((p) => p.name === own), printed }))
  }
  const count = (from: number, to: number, own: string, printed: string) =>
    Array.from({ length: to - from + 1 }, (_, i): [string, string] => [`${own}${from + i}`, `${printed}${from + i}`])
  const top = ordered('top terminal', [['COM', 'COM'], ...count(0, 7, 'I.', 'I'), ['GND', '−'], ['24+', '+']])
  const bottom = ordered('bottom terminal', [
    ['COM', 'COM'],
    ...count(0, 5, 'Q.', 'R'),
    ['P.1', 'T0.1'],
    ['P.0', 'T0.0'],
    ['A', 'A'],
    ['B', 'B'],
  ])
  const body = '#DCDCE1'
  const ink = '#3A3F43'
  /** Screws of a row from contact `from` on. */
  const terminal = (row: typeof top, y: number, from = 0, name = '') =>
    contacts(
      row.slice(from).map((p) => nameOf(p.pin)),
      row.slice(from).map((_, k) => {
        const [x, i] = [9.6 + 5.08 * (from + k), from + k]
        return [disc(x, y, 2, { fill: '#10241A', stroke: '#6E7378', sw: 0.25 }), slotted(x, y, 1.35, i % 2 ? 30 : -25)]
      }),
      name,
    )
  const name = (p: (typeof top)[number], i: number, y: number) =>
    label(9.6 + 5.08 * i, y, p.printed, { size: 1.9, anchor: 'middle', color: ink, weight: 600, max: 4.7 })
  const bracket = (from: number, to: number, y: number, text: string, ty: number) => {
    const [a, b] = [9.6 + 5.08 * from - 2, 9.6 + 5.08 * to + 2]
    return (
      line(a, y, b, y, ink, 0.2) +
      label((a + b) / 2, ty, text, { size: 1.35, anchor: 'middle', color: ink, weight: 600, max: b - a + 3 })
    )
  }
  const digits = (i: number) => 31.6 + i * 3.7
  const key = (y: number, h: number, art: string, title: string) =>
    part('button', box(50.4, y - 0.6, 10.7, h + 1.2, { fill: '#000000', r: 1 }) + art, title)
  return (
    box(3, -0.6, 64, 91.7, { fill: '#3C3F44', r: 1 }) +
    housing(1.2, 0, 67.6, 13, body, 2.4) +
    housing(1.5, 78, 67, 12.5, body, 1.4) +
    housing(0, 11, 70, 12.5, body, 1) +
    housing(0, 67.6, 70, 12.2, body, 1) +
    housing(0, 22.4, 70, 46.4, body, 1) +
    // The ventilation slots are in the upright faces: from the front only the reset hole is seen.
    part('button', disc(18.6, 73.4, 0.6, { fill: '#17191C', stroke: '#9A9CA2', sw: 0.15 }), 'RESET') +
    top.map((p, i) => name(p, i, 5.5)).join('') +
    terminal(top, 8.4) +
    bracket(0, 8, 3.7, 'DIGITAL INPUTS 24V SINK/SOURCE', 2.9) +
    bracket(9, 10, 3.7, 'POWER', 2.9) +
    terminal(bottom.slice(0, 9), 82.6) +
    terminal(bottom, 82.6, 9, 'RS-485') +
    bottom.map((p, i) => name(p, i, 86.9)).join('') +
    bracket(0, 6, 87.6, 'RELAY 5A MAX', 89.3) +
    bracket(7, 8, 87.6, 'TRANSISTOR OUT', 89.3) +
    bracket(9, 10, 87.6, 'RS-485', 89.3) +
    // Black front with the display behind it.
    box(2.4, 23.2, 64.6, 45.4, { fill: '#17191C', r: 1.6 }) +
    box(2.9, 23.7, 63.6, 44.4, { stroke: '#FFFFFF', sw: 0.2, r: 1.3, opacity: 0.15 }) +
    label(13, 29.4, 'norvi', { size: 5, color: '#F2F4F5', weight: 700 }) +
    label(13.2, 32.4, 'iiot', { size: 2.6, color: '#F2F4F5' }) +
    lcd(9.2, 38.4, 21.7, 10.9, ['NORVI IIOT', lamps.link ? 'ONLINE' : ''], lamps.power, {
      back: '#050A12',
      ink: '#7FD8FF',
    }) +
    // An OLED without power is black.
    (lamps.power ? '' : box(9.2, 38.4, 21.7, 10.9, { fill: '#050A12', r: 0.4 })) +
    label(5, 66.6, 'industrial controller', { size: 2.5, color: '#F2F4F5' }) +
    label(43.4, 27.6, 'outputs', { size: 2.1, anchor: 'end', color: '#F2F4F5' }) +
    label(45.4, 27.6, 'inputs', { size: 2.1, color: '#F2F4F5' }) +
    line(44.4, 25.8, 44.4, 28.2, '#F2F4F5', 0.2) +
    each(8, (i) => {
      const y = digits(i)
      return (
        label(44.4, y + 0.75, String(i), { size: 2.1, anchor: 'middle', color: '#F2F4F5' }) +
        led(41.3, y, false, 'green', { r: 0.7, name: i < 6 ? `R${i}` : `T0.${i - 6}` }) +
        led(47.5, y, false, 'green', { r: 0.7, name: `I${i}` })
      )
    }) +
    (['tx', 'rx', 'power'] as const)
      .map((t, i) => {
        const y = 61 + i * 2.6
        return (
          label(45.6, y + 0.7, t, { size: 2, anchor: 'end', color: '#F2F4F5' }) +
          led(47.5, y, t === 'power' && lamps.power, 'green', { r: 0.7, name: t })
        )
      })
      .join('') +
    key(32.4, 7, path('M55.75 32.8L60.4 39.2H51.1Z', { fill: '#D5D8DA', stroke: '#8B8F93', sw: 0.3 }), '1') +
    key(44, 7, path('M55.75 50.6L60.4 44.2H51.1Z', { fill: '#D5D8DA', stroke: '#8B8F93', sw: 0.3 }), '2') +
    key(56, 7.5, box(51.2, 56.4, 9.1, 6.7, { fill: '#D5D8DA', r: 1.2, stroke: '#8B8F93', sw: 0.3 }), '3') +
    // USB and antenna on the lower step.
    part(
      'usb_mini',
      box(6.3, 71, 9, 5.2, { fill: '#17191C', r: 0.6 }) +
        box(6.9, 71.6, 7.8, 4, { fill: METAL, r: 0.5, stroke: '#000000', sw: 0.15 }) +
        box(7.6, 72.3, 6.4, 2.6, { fill: HOLE, r: 0.3 }) +
        box(8.8, 73.1, 4, 0.8, { fill: '#DDE2E5' }),
    ) +
    disc(47, 73.8, 3.6, { fill: '#C89B3C', stroke: '#6E5A26', sw: 0.2 }) +
    disc(47, 73.8, 2.7, { fill: GOLD, stroke: '#8A6E2C', sw: 0.25 }) +
    disc(47, 73.8, 1.9, { fill: '#22282C' }) +
    disc(47, 73.8, 0.5, { fill: '#F3DFA2' })
  )
}

// ---------------------------------------------------------------- Industrial Shields

const SLOT_GREEN = '#3C8F55'
const LEVER = '#E8792B'

/** Upright plug with spring contacts: wire holes, orange levers, test holes. `blocks` are parts of it with a name of their own. */
function springPlug(x: number, y: number, pins: Pin[], blocks: [from: number, to: number, name: string][] = []) {
  const h = pins.length * 2.5
  const art = pins.map((p, i): Layers => {
    const cy = y + i * 2.5 + 0.1
    // As wide for a short name as for a long one: the page puts its coloured dot in the middle of a contact.
    const room = box(x + 0.9, cy - 0.7, 17, 1.9, {})
    const all =
      room +
      line(x + 0.4, cy + 1.25, x + 11.1, cy + 1.25, '#000000', 0.12, 0.35) +
      label(x + 12.3, cy + 0.6, p.name, { size: 1.65, color: '#20262B', weight: 600, max: 7.6 }) +
      box(x + 0.9, cy - 0.85, 2.5, 1.7, { fill: HOLE, r: 0.85 }) +
      box(x + 3.8, cy - 0.8, 2, 1.6, { fill: LEVER, r: 0.2, stroke: '#7A3A0C', sw: 0.12 }) +
      disc(x + 9.6, cy, 0.5, { fill: HOLE })
    // A block is always smaller than the whole plug, so the printed names can belong to it. The pin only keeps its place, unseen.
    return [room, all]
  })
  return (
    box(x, y - 1.25, 11.5, h + 0.6, { fill: SLOT_GREEN, r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(x + 0.3, y - 1, 10.9, 0.3, { fill: '#FFFFFF', opacity: 0.25 }) +
    pins
      .map((p, i) => (blocks.some(([from, to]) => i >= from && i < to) ? '' : contacts([nameOf(p)], [art[i]!])))
      .join('') +
    blocks.map(([from, to, name]) => contacts(pins.slice(from, to).map(nameOf), art.slice(from, to), name)).join('')
  )
}

/** Distance of two relays: each has two terminals of 5.08 mm. */
const RELAY = 10.16

/** Upright pair of screw terminals of a relay. */
function relayPlug(x: number, y: number, name: string, pins: Pin[]) {
  const at = (i: number) => y + (i - 0.5) * (RELAY / 2)
  return (
    box(x, y - RELAY / 2, 11.5, RELAY, { fill: SLOT_GREEN, r: 0.4, stroke: '#000000', sw: 0.2 }) +
    pins
      .map((p, i) =>
        contact(
          p,
          disc(x + 3.4, at(i), 2, { fill: HOLE, stroke: '#24603A', sw: 0.3 }) +
            slotted(x + 8.6, at(i), 1.5, i ? 20 : -30),
        ),
      )
      .join('') +
    label(x + 12.3, y + 0.8, name, { size: 1.9, color: '#20262B', weight: 700, max: 5 }) +
    path(
      `M${n(x + 12.4)} ${n(y - 4)}H${n(x + 18.8)}V${n(y - 2.4)}M${n(x + 12.4)} ${n(y + 4)}H${n(x + 18.8)}V${n(y + 2.4)}L${n(x + 20.8)} ${n(y - 1.6)}`,
      { stroke: '#20262B', sw: 0.25 },
    )
  )
}

const plc: Template = (s) => {
  s.shadow = { top: s.h, r: 0 }
  const [w, h] = [s.w, s.h]
  const zones = s.param<string[]>('zones', ['A'])
  const body = '#E6E7EA'
  const ink = '#20262B'
  // The lid stands out a little over the body.
  const shape = `M2.4 0H${n(w - 2.4)}Q${w} 0 ${w} 2.4V5.4L${n(w - 0.7)} 8.4V${h - 1}Q${n(w - 0.7)} ${h} ${n(w - 1.7)} ${h}H1.7Q0.7 ${h} 0.7 ${h - 1}V8.4L0 5.4V2.4Q0 0 2.4 0Z`
  const slot = (x: number, y0: number, y1: number) =>
    box(x, y0, 9.4, y1 - y0, { fill: '#1B1D20', r: 0.4 }) +
    each(Math.floor((y1 - y0) / 3.8), (i) => box(x + 0.6, y0 + 1.2 + i * 3.8, 8.2, 1.7, { fill: '#F4F5F6', r: 0.3 }))
  /** Printed frame beside a plug: lines between the groups, the bus of a group at its right. */
  const frame = (y: number, count: number, groups: [from: number, to: number, bus?: string][]) =>
    box(17.2, y - 1.3, 9.6, count * 2.5 + 0.2, { stroke: '#8B949A', sw: 0.15, r: 0.4 }) +
    groups
      .map(
        ([from, to, bus]) =>
          (to < count ? line(17.2, y + to * 2.5 - 1.2, 26.8, y + to * 2.5 - 1.2, '#8B949A', 0.15) : '') +
          (bus
            ? label(26.4, y + ((from + to - 1) / 2) * 2.5 + 0.5, bus, {
                size: 1.2,
                color: '#4B5359',
                anchor: 'end',
                weight: 600,
              })
            : ''),
      )
      .join('')
  const first = (
    [
      ['3.3 V, 5 V', 25.6, []],
      ['I2C, TTL, VN, VP', 42.5, []],
      [
        'RS485, SPI, RS232',
        70,
        [
          [0, 3, 'RS485'],
          [8, 10, 'RS232'],
        ],
      ],
    ] as [string, number, [number, number, string][]][]
  )
    .map(([id, y, blocks]) => springPlug(5.2, y, rowOf(s, id), blocks))
    .join('')
  const zone = (kind: string, i: number) => {
    const x = 5.2 + 24.6 * (i + 1)
    const dc = (y: number, text: string) => label(x + 12.3, y, text, { size: 1.5, color: ink, weight: 600, max: 9.4 })
    if (kind === 'R')
      return (
        slot(x + 1.1, 18.8, 21) +
        [8, 7, 6, 5, 4]
          .map((r, k) => {
            const pins = rowOf(s, `R${i}.4-R${i}.8`).slice(k * 2, k * 2 + 2)
            return relayPlug(x, 27.2 + k * RELAY, `R${i}.${r}`, pins)
          })
          .join('') +
        springPlug(x, 84.4, rowOf(s, `Q${i}, A${i}`))
      )
    return (
      slot(x + 1.1, 18.8, 51.2) +
      dc(27.6, 'Analog:') +
      dc(29.8, '0 to 10Vdc') +
      dc(33, 'Digital:') +
      dc(35.2, '5 to 24Vdc') +
      box(x + 12, 25.6, 10, 10.6, { stroke: '#8B949A', sw: 0.15, r: 0.4 }) +
      dc(41.6, 'Digital:') +
      dc(43.8, '5 to 24Vdc') +
      box(x + 12, 39.6, 10, 5.2, { stroke: '#8B949A', sw: 0.15, r: 0.4 }) +
      springPlug(x, 53.2, rowOf(s, `I${i}.5-I${i}.12`)) +
      springPlug(x, 81, rowOf(s, `I${i}.0-I${i}.4`))
    )
  }
  return (
    path(shape, { fill: '#000000', opacity: 0.18 }).replace('<path', '<path transform="translate(0.8 1.4)"') +
    box(1.2, 9, w - 2.4, h - 11, { fill: body }) +
    path(shape, { fill: body, stroke: '#0B0F12', sw: 0.35 }) +
    box(0.8, 0.5, w - 1.6, 4.4, { fill: '#FFFFFF', r: 1.6, opacity: 0.5 }) +
    seam(0.2, 5.4, w - 0.2, 5.4) +
    label(w / 2, 13, 'ESP32 PLC', { size: 3, anchor: 'middle', color: '#6B747A', weight: 700 }) +
    // Interfaces.
    slot(6.3, 18.8, 23.6) +
    first +
    frame(25.6, 6, []) +
    frame(42.5, 10, [
      [0, 2, 'I2C'],
      [2, 3],
      [3, 5, 'TTL'],
      [5, 6],
      [6, 8, 'TTL'],
    ]) +
    frame(70, 10, [
      [0, 2, 'RS485'],
      [2, 3],
      [3, 6, 'SPI'],
      [6, 8],
      [8, 10, 'RS232'],
    ]) +
    part(
      'switch',
      box(6.4, 96.6, 9.2, 10.6, { fill: '#C4262D', r: 0.4, stroke: '#000000', sw: 0.2 }) +
        each(
          4,
          (i) =>
            box(8.6, 97.8 + i * 2.4, 4.6, 1.5, { fill: '#7C1519', r: 0.2 }) +
            box(8.7, 97.9 + i * 2.4, 1.9, 1.3, { fill: '#F4F5F6', r: 0.15 }) +
            label(14, 99 + i * 2.4, String(i + 1), { size: 1.5, color: '#FFFFFF' }),
        ),
      'Communication',
    ) +
    box(17.2, 97.4, 9.6, 9.6, { stroke: '#8B949A', sw: 0.15, r: 0.4 }) +
    each(4, (i) => label(22, 99.2 + i * 2.4, String(i + 1), { size: 1.6, color: ink, anchor: 'middle', weight: 600 })) +
    [96.7, 109]
      .map(
        (y) =>
          label(17.4, y, 'ON', { size: 1.3, color: ink, weight: 600 }) +
          label(26.6, y, 'OFF', { size: 1.3, color: ink, anchor: 'end', weight: 600 }),
      )
      .join('') +
    zones
      .map((kind, i) => line(24.6 * (i + 1) + 2.9, 20, 24.6 * (i + 1) + 2.9, 108, '#9AA1A7', 0.2, 0.7) + zone(kind, i))
      .join('') +
    // Openings for the foot on the rail.
    [3.4, ...zones.map((_, i) => 27.4 + 24.6 * i)]
      .map((x) => box(x, 113, 10.8, 6.5, { fill: '#4B4F54', r: 0.6 }))
      .join('') +
    box(28.6, 114.8, 8.4, 4.7, { fill: '#7C1519', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    box(30.6, 116.6, 4.4, 1, { fill: '#000000', opacity: 0.4, r: 0.3 })
  )
}

// ---------------------------------------------------------------- Waveshare

interface Group {
  /** Row of the model whose contacts sit here. */
  row: string
  from: number
  to: number
  /** Place of the first contact and the distance to the next. */
  first: number
  pitch: number
  /** Contacts of the row that belong to this block. */
  skip?: number
  count?: number
}

const CASE = '#1F2225'

/** Terminals at an edge of the case, seen from above: screws, and wire openings at the outside. */
const strip = (s: Scene, g: Group, edge: 'top' | 'bottom', name = '') => {
  const y = edge === 'top' ? 0.6 : 81
  const h = 8.4
  const screwY = edge === 'top' ? 4.6 : 85.4
  const pins = rowOf(s, g.row).slice(g.skip ?? 0, (g.skip ?? 0) + (g.count ?? 99))
  return (
    box(g.from, y, g.to - g.from, h, { fill: '#3E9F5C', r: 0.4, stroke: '#000000', sw: 0.2 }) +
    box(g.from, edge === 'top' ? y : y + h - 1.2, g.to - g.from, 1.2, { fill: '#000000', opacity: 0.2 }) +
    contacts(
      pins.map(nameOf),
      pins.map((_, i) => {
        const x = g.first + i * g.pitch
        const hole = edge === 'top' ? y : y + h - 0.7
        return [
          seat(x, screwY, 1.65) + box(x - 1.3, hole, 2.6, 0.7, { fill: HOLE }),
          head(x, screwY, 1.65, i % 2 ? 25 : -35) + box(x - 1.1, hole + 0.1, 2.2, 0.5, { fill: HOLE }),
        ]
      }),
      name,
    )
  )
}

/** Antenna socket that stands out at the upper edge. */
const antenna = (cx: number) =>
  part(
    'connector',
    box(cx - 3.2, 6, 6.4, 2.6, { fill: '#C89B3C', r: 0.3, stroke: '#6E5A26', sw: 0.2 }) +
      box(cx - 2.6, -2.7, 5.2, 8.9, { fill: GOLD, r: 0.4, stroke: '#6E5A26', sw: 0.2 }) +
      each(8, (i) => line(cx - 2.6, -1.8 + i, cx + 2.6, -1.8 + i, '#8A6E2C', 0.2)),
    'ANT',
  )

/** White signs on the label of a Waveshare case, drawn around the middle of a dark field. */
const SIGNS: Record<string, string> = {
  up: 'M0 1.1V-1M-0.8 -0.2L0 -1.1L0.8 -0.2',
  ground: 'M0 1.3V-0.1M-1.2 -0.1H1.2M-0.8 -0.7H0.8M-0.4 -1.3H0.4',
  down: 'M0 -1.1V1M-0.8 0.2L0 1.1L0.8 0.2',
  power: 'M0.4 -1.2L-0.6 0.2H0.6L-0.4 1.2',
  buzzer: 'M-0.9 -0.4V0.4H-0.3L0.5 1.1V-1.1L-0.3 -0.4ZM1.2 -0.6V0.6',
  reset: 'M0.9 -0.5A1.1 1.1 0 1 0 1 0.5M1 -1.2V-0.4H0.2',
  boot: 'M-1 -1H1V1H-1M-1.4 0H0.2M-0.4 -0.6L0.2 0L-0.4 0.6',
  antenna:
    'M0 -0.2V1.2M-0.7 0.5A1 1 0 0 1 -0.7 -0.9M0.7 0.5A1 1 0 0 0 0.7 -0.9M-1.3 0.9A1.7 1.7 0 0 1 -1.3 -1.3M1.3 0.9A1.7 1.7 0 0 0 1.3 -1.3',
}

const waveshare: Template = (s) => {
  const face = s.param<string>('face', 'relay-6ch')
  const six = face === 'relay-6ch'
  const digital = face === '8di-8do'
  const w = s.w
  const green = s.param('accent', '#6FE82E')
  const white = '#F2F4F5'
  const [x0, x1, y0, y1] = six ? [21.7, 115.8, 13.7, 76.3] : [22.5, 152.2, 13.6, 76.5]
  const dark = '#0F1113'
  const sign = (x: number, y: number, name: string) => group(x, y, path(SIGNS[name] ?? '', { stroke: white, sw: 0.35 }))
  const word = (x: number, y: number, text: string, size: number, max: number) =>
    label(x, y, text, { size, anchor: 'middle', color: white, weight: 700, rotate: 180, max })
  /** Coloured field beside a part at the upper edge, printed to be read from above: its contacts or a sign, and its name. */
  const flag = (a: number, b: number, text: string, size: number, marks: string[] | string) => {
    const m = (a + b) / 2
    const step = (b - a) / (Array.isArray(marks) ? marks.length : 1)
    return (
      box(a, 14.1, b - a, 10.6, { fill: green, r: 0.4 }) +
      (Array.isArray(marks)
        ? marks
            .map((t, i) => {
              const x = m + (i - (marks.length - 1) / 2) * Math.min(step, 5)
              return (
                disc(x, 17.4, Math.min(step, 5) * 0.41, { fill: dark }) +
                (t === '⏚'
                  ? sign(x, 17.4, 'ground')
                  : word(x, t.length > 1 ? 16.8 : 16.4, t, t.length > 1 ? 1.7 : 2.7, 3.4))
              )
            })
            .join('')
        : marks === 'usb'
          ? box(m - 3, 15.6, 6, 3.4, { fill: dark, r: 1.7 }) + box(m - 1.9, 16.9, 3.8, 0.8, { fill: white, r: 0.4 })
          : marks === 'net'
            ? path(
                `M${n(m - 2.6)} 19.8V16.6H${n(m - 1.5)}V15.7H${n(m - 0.8)}V15H${n(m + 0.8)}V15.7H${n(m + 1.5)}V16.6H${n(m + 2.6)}V19.8Z`,
                { fill: dark },
              ) + each(5, (i) => line(m - 1.6 + i * 0.8, 18.6, m - 1.6 + i * 0.8, 19.5, white, 0.3))
            : box(m - 1.9, 15.4, 3.8, 3.9, { fill: dark, r: 0.6 }) +
              (marks === 'rgb'
                ? disc(m, 16.7, 0.7, { stroke: white, sw: 0.25 }) +
                  disc(m - 0.6, 17.8, 0.7, { stroke: white, sw: 0.25 }) +
                  disc(m + 0.6, 17.8, 0.7, { stroke: white, sw: 0.25 })
                : sign(m, 17.35, marks))) +
      word(m, 21.2, text, size, b - a - 0.5)
    )
  }
  /** A printed row of terminals: an open frame for every contact. */
  const frames = (x: number, y: number, count: number, pitch: number) =>
    box(x - pitch / 2, y, count * pitch, 4.5, { stroke: white, sw: 0.25 }) +
    each(count - 1, (i) => line(x + (i + 0.5) * pitch, y, x + (i + 0.5) * pitch, y + 4.5, white, 0.25)) +
    each(count, (i) => disc(x + i * pitch, y + 2.25, 0.9, { stroke: white, sw: 0.25 }))
  /** The same at the upper edge, with the names of the contacts. */
  const names = (g: Group) => {
    const pins = rowOf(s, g.row)
    return (
      frames(g.first, 14.1, pins.length, g.pitch) +
      pins.map((p, i) => word(g.first + i * g.pitch, 19.9, p.name, 1.75, g.pitch - 0.5)).join('')
    )
  }
  /** Small coloured sign of the button, and of a lamp. */
  const bootSign = (x: number, y: number) =>
    box(x - 2.9, y - 1.4, 5.8, 2.8, { fill: green, r: 0.7 }) + box(x - 1.4, y - 0.7, 2.8, 1.4, { fill: white, r: 0.2 })
  const lampSign = (x: number, y: number, text: string) =>
    disc(x, y, 1.5, { fill: green }) +
    label(x, y - 0.4, text, { size: 1.15, anchor: 'middle', color: dark, weight: 700, rotate: 180, max: 2.6 })
  const rgbSign = (x: number, y: number) =>
    disc(x, y - 0.5, 0.75, { stroke: white, sw: 0.25 }) +
    disc(x - 0.6, y + 0.5, 0.75, { stroke: white, sw: 0.25 }) +
    disc(x + 0.6, y + 0.5, 0.75, { stroke: white, sw: 0.25 })
  const post = (x: number, y: number) =>
    disc(x, y, 3.4, { fill: '#2B2F33', stroke: '#000000', sw: 0.2 }) +
    disc(x, y, 2.7, { fill: '#0E1012' }) +
    disc(x, y, 1.5, { fill: '#23272A' })
  /** Terminals of a relay: open contact, arm and closed contact, left to right. */
  const channel = (x: number, pitch: number, name: string) => {
    const y = y1 - 5.2
    return (
      label(x + pitch, y - 5.6, name, { size: 2.4, anchor: 'middle', color: white, weight: 700 }) +
      path(
        `M${n(x)} ${n(y - 0.4)}V${n(y - 2)}H${n(x + 2)}M${n(x + pitch)} ${n(y - 0.4)}V${n(y - 1.4)}L${n(x + 2 * pitch)} ${n(y - 3.2)}M${n(x + 2 * pitch)} ${n(y - 0.4)}V${n(y - 2.2)}H${n(x + 2 * pitch - 1.4)}`,
        { stroke: green, sw: 0.35 },
      ) +
      disc(x + 2.4, y - 2, 0.4, { stroke: green, sw: 0.25 }) +
      frames(x, y, 3, pitch)
    )
  }
  const arrows = (y: number) => {
    const [a, b] = six ? [38.5, 100] : [55, 118.4]
    return (
      path(`M${a + 4} ${y}H${n(b - 4.4)}V${n(y - 1)}L${b} ${n(y + 1)}H${n(a + 5)}Z`, { fill: green }) +
      path(`M${b - 4} ${n(y + 2.9)}H${n(a + 4.4)}V${n(y + 3.9)}L${a} ${n(y + 1.9)}H${n(b - 5)}Z`, { fill: green })
    )
  }
  const middle = six ? 69.2 : 86.7
  const base = six ? 0 : -3
  const title = (sub = '') =>
    label(middle, 36.2 + base, 'WAVESHARE', { size: 6.4, anchor: 'middle', color: white, weight: 700, max: 43 }) +
    label(middle, 41 + base, 'share awesome hardware', { size: 2.6, anchor: 'middle', color: white }) +
    arrows(43.6 + base) +
    label(middle, (six ? 54 : 53) + base, s.model.order_code ?? s.model.name, {
      size: six ? 4.8 : 5,
      anchor: 'middle',
      color: white,
      weight: 700,
      max: 78,
    }) +
    label(middle, 58.8 + base, sub, { size: 2.7, anchor: 'middle', color: white, max: 76 })

  const lamp = (x: number, y: number, name: string, lit: boolean, color: 'green' | 'red' = 'green') =>
    led(x, y, lit, color, { w: 1, h: 1.6, off: '#DDE2DA', name })
  const push = (x: number, y: number, width: number, height: number, name: string) =>
    part(
      'button',
      box(x, y, width, height, { fill: METAL, r: 0.3, stroke: '#000000', sw: 0.15 }) +
        disc(x + width / 2, y + height / 2, Math.min(width, height) * 0.3, { fill: '#17191C' }),
      name,
    )
  const usbTop = (x: number, y: number, width: number, height: number) =>
    part(
      'usb_c',
      box(x, y, width, height, { fill: METAL, r: 0.5, stroke: '#000000', sw: 0.15 }) +
        box(x + 0.5, y, width - 1, 0.6, { fill: '#1B2023' }) +
        box(x + width * 0.24, y + height * 0.5, width * 0.16, 0.9, { fill: '#33393D' }) +
        box(x + width * 0.6, y + height * 0.5, width * 0.16, 0.9, { fill: '#33393D' }),
    )
  const network = (x: number, width: number) =>
    part(
      'ethernet',
      box(x, 0.6, width, 9.2, { fill: METAL, r: 0.4, stroke: '#000000', sw: 0.2 }) +
        box(x + 1, 0.6, width - 2, 0.9, { fill: '#1B2023' }) +
        line(x + 0.5, 7.4, x + width - 0.5, 7.4, '#8B949A', 0.2) +
        box(x + 1.2, 2, 1.5, 0.9, { fill: s.lamps.link ? '#2FE06B' : '#8B949A' }) +
        box(x + width - 2.7, 2, 1.5, 0.9, { fill: s.lamps.link ? '#FFC21A' : '#8B949A' }),
    )
  const rgb = (x: number, y: number) => led(x, y, false, 'white', { w: 2, h: 2, off: '#EEF0EC', name: 'RGB' })

  const posts = six
    ? [post(14.1, 4.6), post(131.2, 4.6), post(14.3, 85.5), post(130.7, 85.5)]
    : [post(14.6, 4.5), post(160.5, 4.5), post(14.3, 85.7), post(160.7, 85.7)]
  const shell =
    // The clips for the rail look out behind the case.
    [w * 0.3, w * 0.64]
      .map((x) => box(x, -1.8, 9, 3, { fill: '#D9542B', r: 0.5, stroke: '#000000', sw: 0.15 }))
      .join('') +
    housing(0, 0, w, 90, '#2A2D31', 2) +
    [5, w - 5]
      .flatMap((x) => [10, 80].map((y) => disc(x, y, 2.1, { fill: '#D9DDE0', stroke: '#000000', sw: 0.25 })))
      .join('') +
    housing(10, 0, w - 20, 90, CASE, 2) +
    recess(x0 - 0.7, 0, (six ? 124 : 154) - x0 + 0.7, 10.2, '#0E1012', 0.4) +
    recess(x0 - 0.7, 79.8, (six ? 124 : 154) - x0 + 0.7, 10.2, '#0E1012', 0.4) +
    posts.join('') +
    box(x0, y0, x1 - x0, y1 - y0, { fill: '#0F1113', r: 1.2, stroke: '#3A4145', sw: 0.2 })

  if (six) {
    const rs485: Group = { row: 'RS485', from: 28.1, to: 43.5, first: 30.6, pitch: 5 }
    const supply: Group = { row: 'supply', from: 45.5, to: 55.9, first: 47.9, pitch: 4.95 }
    return (
      shell +
      cover(120.7, 17.2, 9.7, 55.7, '#26292D', 1.2) +
      strip(s, rs485, 'top', 'RS485') +
      strip(s, supply, 'top') +
      lamp(58.5, 3.8, 'TXD', false) +
      lamp(61.5, 3.8, 'RXD', false) +
      lamp(64.7, 3.8, 'PWR', s.lamps.power, 'red') +
      rgb(67.9, 3.8) +
      usbTop(70.5, 0.8, 9, 7.8) +
      box(80.9, 0.8, 8.4, 8.4, { fill: '#17191C', r: 0.6, stroke: '#3A4145', sw: 0.2 }) +
      disc(85.1, 5, 1.1, { fill: '#000000', stroke: '#4B5359', sw: 0.2 }) +
      push(90.7, 1.6, 5.8, 5, 'RESET') +
      push(98.3, 1.6, 6.1, 5, 'BOOT') +
      antenna(112.4) +
      flag(22.8, 39.7, 'RS485', 2.6, ['⏚', 'B-', 'A+']) +
      flag(40.2, 51.2, 'DC 7~36V', 2, ['−', '+']) +
      flag(51.6, 56.5, 'TXD', 1.9, 'up') +
      flag(56.9, 61.9, 'RXD', 1.9, 'down') +
      flag(62.4, 67.3, 'PWR', 1.9, 'power') +
      flag(67.7, 72.5, 'RGB', 1.9, 'rgb') +
      flag(73, 80.2, 'USB', 2.1, 'usb') +
      flag(80.7, 90.2, 'BUZZER', 2, 'buzzer') +
      flag(90.7, 98.3, 'RESET', 2, 'reset') +
      flag(98.8, 106.7, 'BOOT', 2, 'boot') +
      flag(107.1, 114.7, 'ANT', 2.1, 'antenna') +
      title() +
      each(6, (i) => channel(24.2 + i * 15.56, 4.9, `CH${6 - i}`)) +
      strip(s, { row: 'relays', from: 26, to: 117.8, first: 28.7, pitch: 5.08 }, 'bottom')
    )
  }
  if (digital) {
    const rs485: Group = { row: 'RS485', from: 25.2, to: 39.8, first: 27.5, pitch: 5 }
    const can: Group = { row: 'CAN', from: 41.5, to: 56.3, first: 43.9, pitch: 5 }
    const head: Group = { row: 'I2C, UART, GPIO', from: 58.3, to: 97.7, first: 60.4, pitch: 4.96 }
    const outs: Group = { row: 'digital outputs', from: 27.6, to: 77.2, first: 30.1, pitch: 4.95 }
    const ins: Group = { row: 'digital inputs', from: 81.4, to: 131, first: 83.8, pitch: 4.97 }
    const below = (g: Group, x: number, text: string) => {
      const pins = rowOf(s, g.row)
      return (
        label(x + 22.3, 63.6, text, { size: 2.6, anchor: 'middle', color: white, weight: 600 }) +
        line(x, 65, x + (pins.length - 1) * 4.94, 65, white, 0.25) +
        pins
          .map(
            (p, i) =>
              line(x + i * 4.94, 65, x + i * 4.94, 66.4, white, 0.25) +
              label(x + i * 4.94, 69.3, p.name, { size: 2, anchor: 'middle', color: white, weight: 600, max: 4.5 }),
          )
          .join('') +
        frames(x, 71.2, pins.length, 4.94)
      )
    }
    return (
      shell +
      strip(s, rs485, 'top', 'RS485') +
      strip(s, can, 'top', 'CAN') +
      strip(s, head, 'top') +
      push(100, 1.4, 6.2, 5, 'BOOT') +
      ['TX', 'RX', 'TX', 'RX']
        .map((t, i) => lamp(99.6 + i * 2, 8.6, `${i < 2 ? 'RS485' : 'CAN'} ${t}`, false))
        .join('') +
      lamp(108, 8.6, 'PWR', s.lamps.power, 'red') +
      rgb(110, 4.6) +
      usbTop(112.6, 0.9, 3.4, 8.8) +
      network(121.5, 16.2) +
      antenna(143.5) +
      flag(24, 39.4, 'RS485', 2.6, ['PE', 'B-', 'A+']) +
      flag(40.4, 55.4, 'CAN', 2.6, ['⏚', 'L', 'H']) +
      names({ ...head, first: 59, pitch: 4.94 }) +
      ['TX', 'RX', 'TX', 'RX'].map((t, i) => lampSign(98.6 + i * 3.4 + (i > 1 ? 0.8 : 0), 18.9, t)).join('') +
      box(96.6, 14.1, 7.4, 6.7, { stroke: white, sw: 0.2, r: 0.5 }) +
      box(104.2, 14.1, 7.4, 6.7, { stroke: white, sw: 0.2, r: 0.5 }) +
      word(100.3, 14.9, 'RS485', 1.7, 6.6) +
      word(107.9, 14.9, 'CAN', 1.7, 6.6) +
      lampSign(113.3, 18.9, 'PWR') +
      bootSign(102.6, 23.2) +
      word(102.6, 25.6, 'BOOT', 2, 8) +
      rgbSign(110.8, 23.2) +
      word(110.8, 25.6, 'RGB', 2, 6) +
      flag(115.4, 124.9, 'USB', 2.4, 'usb') +
      flag(126.9, 138.3, 'POE', 2.6, 'net') +
      flag(140.4, 150.6, 'ANT', 2.4, 'antenna') +
      title('8CH Digital Inputs and 8CH Digital Outputs') +
      below(outs, 30.3, 'Digital Outputs') +
      below(ins, 84.6, 'Digital Inputs') +
      box(135.6, 65.4, 14.4, 10.6, { fill: green, r: 0.4 }) +
      label(142.8, 68.7, '7~36V', { size: 2.6, anchor: 'middle', color: white, weight: 700 }) +
      ['+', '−']
        .map(
          (t, i) =>
            disc(139.9 + i * 5.8, 72.6, 2, { fill: dark }) +
            label(139.9 + i * 5.8, 73.6, t, { size: 2.8, anchor: 'middle', color: white, weight: 700 }),
        )
        .join('') +
      strip(s, outs, 'bottom', 'Digital Outputs') +
      strip(s, ins, 'bottom', 'Digital Inputs') +
      strip(s, { row: 'supply', from: 136.5, to: 147.2, first: 139.2, pitch: 5.2 }, 'bottom')
    )
  }
  const rs485: Group = { row: 'RS485', from: 28.3, to: 43.6, first: 30.6, pitch: 4.9 }
  const supply: Group = { row: 'supply', from: 45.4, to: 55.9, first: 47.6, pitch: 4.9 }
  const ins: Group = { row: 'inputs', from: 57.4, to: 105.9, first: 59.5, pitch: 4.9 }
  return (
    shell +
    strip(s, rs485, 'top', 'RS485') +
    strip(s, supply, 'top') +
    strip(s, ins, 'top') +
    push(107.3, 1.4, 6.4, 5, 'BOOT') +
    lamp(107.8, 8.7, 'TX', false) +
    lamp(110.3, 8.7, 'RX', false) +
    lamp(112.7, 8.7, 'PWR', s.lamps.power, 'red') +
    usbTop(115.2, 0.9, 3.2, 9) +
    rgb(120, 4.8) +
    network(122, 15.6) +
    antenna(143.3) +
    flag(24.6, 39.6, 'RS485', 2.6, ['PE', 'B-', 'A+']) +
    flag(40.6, 53.6, '7~36V', 2.6, ['−', '+']) +
    names({ ...ins, first: 58.9, pitch: 4.94 }) +
    bootSign(110.4, 16.6) +
    word(110.4, 19.9, 'BOOT', 1.9, 6.4) +
    ['TX', 'RX', 'PWR'].map((t, i) => lampSign(102.8 + i * 4, 25.2, t)).join('') +
    flag(114.6, 124.4, 'USB', 2.4, 'usb') +
    rgbSign(126.2, 16.4) +
    label(125.5, 18.6, 'RGB', { size: 1.9, color: white, weight: 700, rotate: 90 }) +
    flag(128.2, 139.6, 'ETH', 2.6, 'net') +
    flag(140.8, 150.8, 'ANT', 2.4, 'antenna') +
    title('8CH Relay Outputs and 8CH Digital Inputs') +
    each(8, (i) => channel(28.9 + i * 15.57, 4.94, `CH${8 - i}`)) +
    strip(s, { row: 'relays', from: 26.4, to: 148.6, first: 29.1, pitch: 5.08 }, 'bottom')
  )
}

export const esp: Record<string, Template> = {
  'm5stack-atom': atom,
  'm5stack-stick': stick,
  'm5stack-dial': dial,
  'm5stack-core': core,
  'm5stack-tab': tab,
  'm5stack-unit-poesp32': poesp32,
  'm5stack-stamplc': stamplc,
  'norvi-iiot': norvi,
  'industrial-shields-esp32-plc': plc,
  'waveshare-esp32-s3-relay': waveshare,
  'waveshare-esp32-s3-industrial': waveshare,
}
