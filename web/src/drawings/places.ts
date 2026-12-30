/**
 * Where the backups and their second copies lie: this computer, a network storage with its
 * disks, a disk on a cable and another computer. Drawn from the front like the devices.
 */
import { box, button, disc, each, group, housing, label, led, line, path, recess, screw, usb, vents } from './kit.ts'

export type Place = 'here' | 'nas' | 'disk' | 'computer'

/** The lamps are lit only while the place was reached. */
interface Lit {
  on: boolean
  /** Something is being written or read there. */
  busy: boolean
}

interface Drawing {
  w: number
  h: number
  draw: (lit: Lit) => string
}

const folder = (x: number, y: number, w: number, fill: string) =>
  group(
    x,
    y,
    path(
      `M0 ${w * 0.1}a${w * 0.05} ${w * 0.05} 0 0 1 ${w * 0.05} ${-w * 0.05}H${w * 0.36}l${w * 0.09} ${w * 0.09}H${w * 0.95}a${w * 0.05} ${w * 0.05} 0 0 1 ${w * 0.05} ${w * 0.05}V${w * 0.7}H0Z`,
      { fill },
    ) + box(0, w * 0.22, w, w * 0.52, { fill: '#FFFFFF', r: w * 0.04, opacity: 0.16 }),
  )

/** The computer with OTCenter: a screen that shows the backup folder. */
const here: Drawing = {
  w: 232,
  h: 178,
  draw: ({ on }) =>
    path('M96 146H136L141 168H91Z', { fill: '#59636B', stroke: '#0B0F12', sw: 0.35 }) +
    housing(66, 167, 100, 8, '#6B757C', 3) +
    housing(0, 0, 232, 148, '#2A3035', 5) +
    box(6, 6, 220, 128, { fill: on ? '#DDE2E6' : '#14181B', r: 1 }) +
    (on
      ? box(6, 6, 220, 13, { fill: '#33556E' }) +
        label(13, 15.4, 'OTCenter', { size: 7.5, color: '#FFFFFF', weight: 700 }) +
        folder(22, 40, 78, '#33556E') +
        each(4, (i) => box(120, 42 + i * 18, 88 - i * 13, 7, { fill: '#47525B', r: 1.5, opacity: i ? 0.35 : 0.8 }))
      : '') +
    led(217, 141, on, 'green', { r: 1.7 }),
}

/** Network storage with four disks behind their own doors. */
const nas: Drawing = {
  w: 199,
  h: 166,
  draw: ({ on, busy }) => {
    const tray = (i: number) =>
      group(
        12 + i * 37,
        14,
        box(0.6, 1, 34, 120, { fill: '#000000', r: 2, opacity: 0.3 }) +
          housing(0, 0, 34, 120, '#3B444B', 2) +
          led(17, 9, on, busy ? 'yellow' : 'green', { r: 1.8 }) +
          vents(7, 18, 20, 66, 13, { color: '#0B0E10' }) +
          recess(9, 91, 16, 21, '#1A1F23', 2) +
          box(11, 93.5, 12, 4, { fill: '#8C979E', r: 1 }),
      )
    return (
      box(18, 162, 24, 4, { fill: '#15191C', r: 1 }) +
      box(157, 162, 24, 4, { fill: '#15191C', r: 1 }) +
      housing(0, 0, 199, 163, '#555F67', 5) +
      recess(8, 9, 153, 131, '#1E2428', 3) +
      each(4, tray) +
      ['LAN', '1', '2'].map((name, i) => led(176, 22 + i * 13, on, 'green', { r: 1.9, name })).join('') +
      disc(180, 120, 8.5, { fill: '#2A3035', stroke: '#0B0F12', sw: 0.4 }) +
      path('M176.6 117.6a4.8 4.8 0 1 0 6.8 0M180 114.4V120', { stroke: on ? '#7FD8FF' : '#8C979E', sw: 1.2 }) +
      usb(173.5, 143, 'a') +
      box(14, 149, 62, 3, { fill: '#000000', r: 1.5, opacity: 0.22 })
    )
  },
}

/** A disk in a soft shell, on its cable. */
const disk: Drawing = {
  w: 84,
  h: 150,
  draw: ({ on, busy }) =>
    path('M42 34V22', { stroke: '#22282C', sw: 5 }) +
    box(33, 0, 18, 9, { fill: '#B4BBC0', r: 0.8, stroke: '#0B0F12', sw: 0.35 }) +
    each(2, (i) => box(37 + i * 6.5, 2.6, 3, 3, { fill: '#30383D' })) +
    housing(31, 8.5, 22, 15, '#2A3035', 2.5) +
    housing(0, 34, 84, 116, '#3C464D', 11) +
    box(7, 41, 70, 102, { fill: '#59646C', r: 6, stroke: '#0B0F12', sw: 0.3 }) +
    each(6, (i) => line(16, 112 + i * 4.2, 68, 112 + i * 4.2, '#0B0F12', 1.3, 0.28)) +
    disc(42, 80, 20, { stroke: '#FFFFFF', sw: 0.8, opacity: 0.16 }) +
    disc(42, 80, 6, { stroke: '#FFFFFF', sw: 0.8, opacity: 0.16 }) +
    led(42, 49.5, on, busy ? 'yellow' : 'blue', { w: 11, h: 2 }),
}

/** A tower as it stands beside a desk. */
const computer: Drawing = {
  w: 150,
  h: 250,
  draw: ({ on, busy }) =>
    box(12, 245, 22, 5, { fill: '#15191C', r: 1 }) +
    box(116, 245, 22, 5, { fill: '#15191C', r: 1 }) +
    housing(0, 0, 150, 246, '#4A545B', 4) +
    recess(12, 14, 126, 26, '#30383E', 2) +
    box(20, 25, 110, 2, { fill: '#0B0E10', r: 1 }) +
    button(116, 30.5, 13, 4, '#59646C') +
    recess(12, 48, 126, 17, '#30383E', 2) +
    group(
      0,
      78,
      button(14, 0, 17, 17, '#39434A') +
        path('M20 6.4a4 4 0 1 0 5 0M22.5 3.6V8.4', { stroke: on ? '#7FD8FF' : '#8C979E', sw: 1.1 }) +
        led(44, 5, on, 'green', { r: 1.8 }) +
        led(44, 12.5, busy, 'yellow', { r: 1.8 }) +
        each(2, (i) => usb(100, i * 10, 'a')),
    ) +
    vents(14, 112, 122, 116, 17) +
    each(2, (i) => screw(8 + i * 134, 238, 2.2)),
}

const PLACES: Record<Place, Drawing> = { here, nas, disk, computer }

const MARGIN = 2

export function drawPlace(place: Place, lit: Lit): string {
  const { w, h, draw } = PLACES[place]
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-MARGIN} ${-MARGIN} ${w + 2 * MARGIN} ${h + 2 * MARGIN}"` +
    ` font-family="Arial,Helvetica,'Liberation Sans',sans-serif">${draw(lit)}</svg>`
  )
}

/** The drawing as an image address, with its size in millimetres. */
export function placeImage(place: Place, lit: Lit) {
  const { w, h } = PLACES[place]
  return {
    src: `data:image/svg+xml,${encodeURIComponent(drawPlace(place, lit))}`,
    w: w + 2 * MARGIN,
    h: h + 2 * MARGIN,
  }
}
