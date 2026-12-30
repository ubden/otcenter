/**
 * What makes a Zigbee network: the program Zigbee2MQTT and the radio sticks and gateways it works
 * with. Measured from the dimension drawings, manuals and product views of their makers.
 *
 * Sticks with an antenna lie with their lettering readable and the antenna bent up, as their makers
 * show them. OTCenter reads none of the lamps of a coordinator, so they stay dark.
 */
import {
  box,
  disc,
  each,
  group,
  housing,
  label,
  led,
  line,
  part,
  path,
  recess,
  type Scene,
  type Style,
  seam,
  type Template,
  usb,
} from './kit.ts'

const BLACK = '#24282B'
const HOLE = '#0A0D0E'
const n = (v: number) => String(Math.round(v * 100) / 100)

// --- Shared parts -----------------------------------------------------------

/** Outline of a rectangle with its own radius at each corner, clockwise from the top left. */
const rounded = (x: number, y: number, w: number, h: number, [a, b, c, d]: [number, number, number, number]) =>
  `M${n(x + a)} ${n(y)}H${n(x + w - b)}A${b} ${b} 0 0 1 ${n(x + w)} ${n(y + b)}V${n(y + h - c)}A${c} ${c} 0 0 1 ${n(x + w - c)} ${n(y + h)}H${n(x + d)}A${d} ${d} 0 0 1 ${n(x)} ${n(y + h - d)}V${n(y + a)}A${a} ${a} 0 0 1 ${n(x + a)} ${n(y)}Z`

const SHADOW: Style = { fill: '#000000', opacity: 0.18 }

/** A body of any outline that throws its own shadow; the light edge makes black plastic readable. */
const solid = (d: string, fill: string, light = 0.24) =>
  group(0.8, 1.4, path(d, SHADOW)) +
  path(d, { fill }) +
  path(d, { stroke: '#FFFFFF', sw: 0.7, opacity: light }) +
  path(d, { stroke: '#0B0F12', sw: 0.35, opacity: 0.7 })

/** USB plug type A from its flat side, tip to the left. `y` is its middle. */
function plug(x: number, y: number, length: number, s: { w?: number; fill?: string; teeth?: boolean } = {}) {
  const { w = 12, fill = '#B9BFC4', teeth } = s
  const d = rounded(x, y - w / 2, length, w, [0.4, 0, 0, 0.4])
  const window = (side: number) =>
    box(x + length * 0.42, y + side * w * 0.27 - 1.25, 2.5, 2.5, { fill: '#15191C', r: 0.2 }) +
    box(x + length * 0.42 + 0.3, y + side * w * 0.27 - 0.6, 1.4, 1.2, { fill: '#C9A24A', opacity: 0.75 }) +
    (teeth ? box(x + length * 0.7, y + side * w * 0.27 - 0.6, 0.9, 1.2, { fill: '#8C959B', r: 0.4 }) : '')
  return part(
    'usb_a',
    group(0.8, 1.4, path(d, SHADOW)) +
      path(d, { fill }) +
      box(x + 0.5, y - w / 2 + 0.4, length - 0.5, 0.9, { fill: '#FFFFFF', opacity: 0.4 }) +
      box(x + 0.5, y + w / 2 - 1.2, length - 0.5, 0.9, { fill: '#000000', opacity: 0.14 }) +
      window(-1) +
      window(1) +
      path(d, { stroke: '#0B0F12', sw: 0.3, opacity: 0.6 }),
    'USB',
  )
}

interface Whip {
  /** Length of the knurled nut and of the smooth part behind it. */
  nut: number
  bar: number
  /** Thickness at the foot and at the tip. */
  rod: number
  tip: number
  /** From the tip: where the thin part ends and where the full thickness begins. */
  taper: [number, number]
  /** Rings below the tip. */
  ring: number
  /** How far the foot reaches below the axis of the nut. */
  foot: number
}

/** Rod antenna on its screw socket, bent up to the height `top`. `x` is the end of the body. */
function whip(x: number, cy: number, dir: 1 | -1, top: number, s: Whip) {
  const { nut, bar, rod, tip, taper, ring, foot } = s
  const across = (u: number, y: number, w: number, h: number, st: Style) =>
    box(dir > 0 ? x + u : x - u - w, y, w, h, st)
  const cx = x + dir * (nut + bar + rod / 2)
  const [a, b] = [rod / 2, tip / 2]
  const base = cy + foot
  const d =
    `M${n(cx - a)} ${n(base - 2)}V${n(top + taper[1])}L${n(cx - b)} ${n(top + taper[0])}V${n(top + b)}` +
    `A${n(b)} ${n(b)} 0 0 1 ${n(cx + b)} ${n(top + b)}V${n(top + taper[0])}L${n(cx + a)} ${n(top + taper[1])}V${n(base - 2)}` +
    `A2 2 0 0 1 ${n(cx + a - 2)} ${n(base)}H${n(cx - a + 2)}A2 2 0 0 1 ${n(cx - a)} ${n(base - 2)}Z`
  const r = Math.min(rod * 0.47, 4.8)
  return (
    // Tongue of the hinge, smooth part, nut.
    across(nut + bar - 1, cy - r * 0.62, 3, r * 1.24, { fill: '#15181A' }) +
    (bar
      ? group(0.8, 1.4, across(nut, cy - r * 0.92, bar, r * 1.84, SHADOW)) +
        across(nut, cy - r * 0.92, bar, r * 1.84, { fill: BLACK, r: 0.5, stroke: '#0B0F12', sw: 0.3 }) +
        across(nut + 0.6, cy - r * 0.6, bar - 1.2, 1, { fill: '#FFFFFF', opacity: 0.16, r: 0.5 })
      : '') +
    across(0, cy - r, nut, r * 2, { fill: '#1B1F22', r: 0.5, stroke: '#0B0F12', sw: 0.3 }) +
    each(7, (i) =>
      across(0.5, cy - r + 0.55 + i * ((2 * r - 1.4) / 6), nut - 1, 0.3, { fill: '#FFFFFF', opacity: 0.2 }),
    ) +
    solid(d, BLACK) +
    line(cx - b * 0.35, top + b + 1, cx - b * 0.35, top + taper[0], '#FFFFFF', 0.9, 0.16) +
    line(cx - a * 0.4, top + taper[1], cx - a * 0.4, base - 17, '#FFFFFF', 1.1, 0.14) +
    seam(cx - b, top + ring, cx + b, top + ring) +
    seam(cx - b, top + ring + 1.5, cx + b, top + ring + 1.5) +
    seam(cx - a, base - 15.5, cx + a, base - 15.5) +
    line(cx - dir * a * 0.25, base - 13, cx - dir * a * 0.25, base - 1.5, '#000000', 0.5, 0.45) +
    disc(cx + dir * a * 0.3, cy, 1.1, { fill: '#0F1214', stroke: '#5A6369', sw: 0.25 })
  )
}

// --- SONOFF -----------------------------------------------------------------

/** Zigbee 3.0 USB Dongle Plus: ribbed black profile with a flat strip for the lettering. */
const zbdongle: Template = (s: Scene) => {
  const { h } = s
  s.shadow = { top: h, r: 0 }
  const tip = s.param('plug', 14.7)
  const long = s.param('body', 64.8)
  const [brand, bar] = [s.param('brand', 6.1), s.param('bar', 32.5)]
  const top = h - 25.5
  const cy = h - 12.75
  // Grooves and the strip, measured from the lower edge.
  const up = (from: number, to: number, st: Style) => box(tip, h - to, long, to - from, st)
  const grooves: [number, number][] = [
    [1.4, 2.8],
    [3.7, 5.1],
    [12.9, 14.2],
    [15.1, 16.5],
    [17.4, 18.8],
    [19.6, 21],
    [21.8, 23.3],
  ]
  const ink = '#C9CFD3'
  return (
    plug(0, cy, tip + 0.5) +
    // Gold socket of the antenna, seen between body and nut.
    box(tip + long, cy - 3, 1.4, 6, { fill: '#C9A24A', stroke: '#6E5517', sw: 0.2 }) +
    whip(tip + long + 1.2, cy, 1, 0, { nut: 7.6, bar: 11, rod: 9.8, tip: 8.2, taper: [52, 70], ring: 11.5, foot: 5 }) +
    solid(`M${n(tip)} ${n(top)}H${n(tip + long)}V${n(h)}H${n(tip)}Z`, '#23272A') +
    grooves
      .map(
        ([a, b]) =>
          up(a, b, { fill: HOLE }) + box(tip + 0.3, h - a, long - 0.6, 0.3, { fill: '#FFFFFF', opacity: 0.22 }),
      )
      .join('') +
    up(5.1, 12.9, { fill: '#282D30' }) +
    box(tip, top, 0.6, 25.5, { fill: '#FFFFFF', opacity: 0.1 }) +
    label(tip + brand, h - 6.9, 'SONOFF', { size: 3.3, color: ink, weight: 700, spacing: 0.55, max: 16 }) +
    box(tip + bar, h - 9.3, 21.8, 2.5, { fill: ink }) +
    label(tip + bar + 10.9, h - 7.35, 'Zigbee 3.0 USB Dongle Plus', {
      size: 1.8,
      color: '#1B1F22',
      anchor: 'middle',
      weight: 600,
      max: 20.6,
    }) +
    each(3, (i) => box(tip + bar + 22.4 + i * 1, h - 9.3, 0.5, 2.5, { fill: ink }))
  )
}

/** Dongle Plus MG24: smooth blue-grey profile between black end caps, long antenna. */
const donglePlusMg24: Template = (s: Scene) => {
  const { h } = s
  s.shadow = { top: h, r: 0 }
  const [x, long] = [13, 49.5]
  const top = h - 18
  const cy = h - 9
  const metal = '#5B6177'
  const ink = '#C3C8D2'
  return (
    `<g transform="translate(${n(x + long + 12.3)} 0) scale(-1 1)">${plug(0, cy, 12.8, { w: 12.3, teeth: true })}</g>` +
    whip(x, cy, -1, 0, { nut: 3.6, bar: 0, rod: 9.4, tip: 6.6, taper: [19, 53], ring: 15, foot: 5.6 }) +
    solid(rounded(x, top + 0.4, long, 17.2, [1.2, 1.2, 1.2, 1.2]), '#1D2124') +
    solid(rounded(x + 1.6, top, long - 3.2, 18, [0.5, 0.5, 0.5, 0.5]), metal, 0.3) +
    box(x + 1.8, top + 1.2, long - 3.6, 2.6, { fill: '#FFFFFF', opacity: 0.16 }) +
    box(x + 1.8, top + 14.2, long - 3.6, 3.4, { fill: '#000000', opacity: 0.2 }) +
    seam(x + 1.8, top + 4.6, x + long - 1.8, top + 4.6) +
    label(x + long / 2, cy + 2.1, 'SONOFF', {
      size: 3.2,
      color: ink,
      weight: 700,
      spacing: 0.5,
      anchor: 'middle',
      max: 16,
    })
  )
}

/** Dongle Max: metal bar with a black strip and two flat antennas. */
const dongleMax: Template = (s: Scene) => {
  const { w, h } = s
  s.shadow = { top: h, r: 0 }
  const x = (w - 169) / 2
  const top = h - 32.5
  const cy = h - 15.8
  const metal = '#5D6379'
  const antenna = (dir: 1 | -1) => {
    // Distances from the outer end of the antenna inwards.
    const at = (u: number) => (dir < 0 ? u : w - u)
    const from = (u: number, y: number, wide: number, high: number, st: Style) =>
      box(dir < 0 ? u : w - u - wide, y, wide, high, st)
    const foot = cy + 5.2
    const blade = `M${n(at(0.2))} ${n(foot - 1.4)}V1.2L${n(at(1.2))} 0.2L${n(at(11.2))} 9.6V${n(foot - 15.6)}H${n(at(11.2))}L${n(at(9.4))} ${n(foot - 11)}V${n(foot - 2)}L${n(at(7.6))} ${n(foot)}H${n(at(1.6))}Z`
    return (
      from(9, cy - 3.4, 4, 6.8, { fill: '#15181A' }) +
      from(11.6, cy - 5, 14.6, 10.4, { fill: BLACK, r: 0.5, stroke: '#0B0F12', sw: 0.3 }) +
      from(12.4, cy - 3.2, 13, 1.1, { fill: '#FFFFFF', opacity: 0.16, r: 0.5 }) +
      from(26.2, cy - 5.2, x - 26, 10.8, { fill: '#1B1F22', r: 0.4, stroke: '#0B0F12', sw: 0.3 }) +
      each(8, (i) => from(27, cy - 4.5 + i * 1.3, x - 27.6, 0.35, { fill: '#FFFFFF', opacity: 0.2 })) +
      solid(blade, BLACK) +
      line(at(8.6), 12, at(8.6), foot - 18, '#FFFFFF', 0.6, 0.16) +
      line(at(2.4), 6, at(2.4), foot - 18, '#000000', 0.8, 0.3) +
      seam(Math.min(at(0.3), at(11.2)), foot - 15.6, Math.max(at(0.3), at(11.2)), foot - 15.6) +
      disc(at(4.6), cy, 1.2, { fill: '#0F1214', stroke: '#5A6369', sw: 0.3 })
    )
  }
  return (
    antenna(-1) +
    antenna(1) +
    solid(rounded(x, top, 169, 32.5, [0.8, 0.8, 0.8, 0.8]), metal, 0.3) +
    box(x + 0.4, top + 0.6, 168.2, 1.8, { fill: '#FFFFFF', opacity: 0.22 }) +
    box(x + 0.4, h - 3, 168.2, 2.6, { fill: '#000000', opacity: 0.22 }) +
    box(x, top + 7.2, 169, 18, { fill: '#272B31' }) +
    seam(x, top + 7.2, x + 169, top + 7.2) +
    seam(x, top + 25.2, x + 169, top + 25.2) +
    part(
      'button',
      box(x + 28, cy - 3.5, 12, 7, { fill: '#1A1D21', r: 3, stroke: '#6B737A', sw: 0.35 }) +
        box(x + 29.2, cy - 2.7, 9.6, 1.2, { fill: '#FFFFFF', opacity: 0.14, r: 0.6 }),
    ) +
    led(x + 58.1, cy, false, 'blue', { w: 3, h: 0.9, off: '#59626A', name: 'LED' }) +
    label(x + 151.4, cy + 1.4, 'SONOFF', {
      size: 3.6,
      color: '#A9B0B8',
      weight: 700,
      spacing: 0.5,
      anchor: 'end',
      max: 15.8,
    })
  )
}

// --- SMLIGHT ----------------------------------------------------------------

/** SLZB-06: long black bar that is higher at the Ethernet end, seen from the side with USB-C. */
const slzb06: Template = (s: Scene) => {
  const { w, h } = s
  s.shadow = { top: h, r: 0 }
  const x = w - 160
  const [high, low] = [h - 28, h - 21.5]
  const [from, to] = [x + 89, x + 107]
  const top = (dy: number) =>
    `${n(low + dy)}H${n(from)}C${n(from + 7)} ${n(low + dy)} ${n(to - 7)} ${n(high + dy)} ${n(to)} ${n(high + dy)}`
  // Slots begin at the upper edge and cut through the bevel; `start` follows the slope.
  const slots = (count: number, at: number, pitch: number, edge: number, end: number, start: number[] = []) =>
    each(count, (i) => {
      const y = edge + (start[i] ?? 0.3)
      return box(x + at + i * pitch, y, 1.4, end - y, { fill: HOLE, r: 0.5 })
    })
  // Small arched openings above the lower edge.
  const arches = (count: number, at: number, pitch: number) =>
    each(count, (i) => path(rounded(x + at + i * pitch, h - 5, 1.9, 3.6, [0.9, 0.9, 0.2, 0.2]), { fill: HOLE }))
  return (
    whip(x, h - 14.5, -1, 0, { nut: 7, bar: 11.4, rod: 11.6, tip: 5.6, taper: [44, 78], ring: 10.5, foot: 5 }) +
    solid(`M${n(x)} ${top(0)}H${n(w)}V${n(h)}H${n(x)}Z`, BLACK) +
    // Bevel along the upper edge.
    path(`M${n(x + 0.4)} ${top(2.4)}H${n(w - 0.4)}`, { stroke: '#000000', sw: 0.35, opacity: 0.5 }) +
    path(`M${n(x + 0.4)} ${top(1.3)}H${n(w - 0.4)}`, { stroke: '#FFFFFF', sw: 1.7, opacity: 0.1 }) +
    box(x + 0.4, h - 1.1, 159.2, 0.7, { fill: '#000000', opacity: 0.3 }) +
    slots(17, 8, 3.25, low, low + 10.9) +
    slots(5, 79, 3.1, low, low + 10.9) +
    slots(9, 102, 3.1, high, high + 16.6, [1.4, 0.6]) +
    usb(x + 67.4, h - 11.5, 'c') +
    each(4, (i) => led(x + 6 + i * 5, h - 7.2, false, 'green', { w: 2.8, h: 1.5, off: '#4B545A', name: 'LED' })) +
    arches(2, 31, 5) +
    arches(4, 53, 5.6) +
    arches(3, 86, 4.4) +
    arches(4, 109, 4.6)
  )
}

/** SLZB-07: flat black adapter with a bevelled end and grip notches on its narrow sides. */
const slzb07: Template = (s: Scene) => {
  const { h } = s
  s.shadow = { top: h, r: 0 }
  const [x, long] = [12.5, 41.5]
  const end = x + long
  const top = h - 18
  const cy = h - 9
  const slope = `M${n(end - 7)} ${n(top)}L${n(end)} ${n(top + 2.5)}V${n(h - 2.5)}L${n(end - 7)} ${n(h)}`
  const d = `M${n(x + 0.8)} ${n(top)}H${n(end - 7)}L${n(end)} ${n(top + 2.5)}V${n(h - 2.5)}L${n(end - 7)} ${n(h)}H${n(x + 0.8)}L${n(x)} ${n(h - 0.8)}V${n(top + 0.8)}Z`
  const ink = '#6F787E'
  const f = x + 8.3
  return (
    plug(0, cy, x + 0.4) +
    whip(end, cy, 1, 0, { nut: 7, bar: 11, rod: 9, tip: 7.9, taper: [54, 68], ring: 11, foot: 4.8 }) +
    solid(d, BLACK) +
    path(`${slope}Z`, { fill: '#FFFFFF', opacity: 0.05 }) +
    seam(end - 7, top + 0.4, end - 7, h - 0.4) +
    // Sunken field with the USB sign.
    box(f, cy - 5.4, 15.2, 10.8, { fill: '#1C2022', r: 0.8, stroke: '#0B0D0E', sw: 0.4 }) +
    box(f + 0.3, cy + 4.9, 14.6, 0.4, { fill: '#FFFFFF', opacity: 0.18 }) +
    line(f + 2, cy, f + 12, cy, ink, 0.6) +
    disc(f + 2.2, cy, 1, { fill: ink }) +
    path(`M${n(f + 13.2)} ${n(cy)}L${n(f + 11.4)} ${n(cy - 0.9)}V${n(cy + 0.9)}Z`, { fill: ink }) +
    path(`M${n(f + 4)} ${n(cy)}L${n(f + 6)} ${n(cy - 2.4)}H${n(f + 8.4)}`, { stroke: ink, sw: 0.5 }) +
    disc(f + 8.8, cy - 2.4, 0.7, { fill: ink }) +
    path(`M${n(f + 5.6)} ${n(cy)}L${n(f + 7.6)} ${n(cy + 2.4)}H${n(f + 9.6)}`, { stroke: ink, sw: 0.5 }) +
    box(f + 9.4, cy + 1.8, 1.2, 1.2, { fill: ink }) +
    // The notches only show at the two edges.
    [9.5, 13.1, 16.9, 20.8, 24.6]
      .map((u) => box(x + u - 0.6, top, 1.2, 0.7, { fill: HOLE }) + box(x + u - 0.6, h - 0.7, 1.2, 0.7, { fill: HOLE }))
      .join('')
  )
}

// --- dresden elektronik -----------------------------------------------------

/** ConBee II, lying: round end with an eyelet. The black cap is drawn so that the plug shows through. */
function conbee2(s: Scene) {
  const { w, h } = s
  const x = 19.6
  const cy = h / 2
  const d = rounded(x, 0.2, w - x - 0.2, h - 0.4, [0.8, 8.8, 8.8, 0.8])
  const cap = rounded(0.2, 0.2, x - 2.2, h - 0.4, [8.8, 0.4, 0.4, 8.8])
  return (
    plug(5, cy, 13, { teeth: true }) +
    box(x - 2.4, 1.6, 2.8, h - 3.2, { fill: '#1A1D1F', r: 0.4, stroke: '#0B0F12', sw: 0.25 }) +
    solid(d, BLACK) +
    // Flat tongue beside the plug.
    path(`M${n(x + 0.3)} ${n(cy - 4.6)}H${n(x + 10.4)}A4.6 4.6 0 0 1 ${n(x + 10.4)} ${n(cy + 4.6)}H${n(x + 0.3)}`, {
      fill: '#1E2225',
      stroke: '#4D565C',
      sw: 0.3,
    }) +
    label(x + 24.6, cy + 1.2, 'ConBee II', { size: 3.1, color: '#8D979E', weight: 700, anchor: 'middle', max: 16 }) +
    // Eyelet at the end of a recess that runs out to the edge.
    path(
      `M${n(w - 3.1)} ${n(cy + 0.6)}L${n(w - 0.4)} ${n(cy + 1)}A8.6 8.6 0 0 1 ${n(w - 4.8)} ${n(cy + 7.5)}L${n(w - 5.7)} ${n(cy + 3.8)}Q${n(w - 5.4)} ${n(cy + 1.2)} ${n(w - 3.1)} ${n(cy + 0.6)}Z`,
      { fill: '#121517', stroke: '#4D565C', sw: 0.25 },
    ) +
    group(
      w - 3.6,
      h - 5.9,
      path('M-1.35 -0.4A1.35 1.35 0 0 1 1.35 -0.4V0.4A1.35 1.35 0 0 1 -1.35 0.4Z', {
        fill: '#D9DDE0',
        stroke: '#07090A',
        sw: 0.3,
      }),
      25,
    ) +
    // The cap belongs to the length its maker gives.
    path(cap, { fill: '#202427', opacity: 0.8 }) +
    path(`M${n(x - 2)} ${n(cy - 4.8)}H8.3A4.8 4.8 0 0 0 8.3 ${n(cy + 4.8)}H${n(x - 2)}`, {
      stroke: '#8A949A',
      sw: 0.3,
      opacity: 0.6,
    }) +
    path(`M8.8 ${n(cy - 3.9)}A4.2 3.9 0 0 0 8.8 ${n(cy + 3.9)}Z`, { fill: '#0F1214', opacity: 0.6 }) +
    [10, 11.4, 12.9, 14.5].map((u) => line(u + 0.2, cy - 3.85, u + 0.2, cy + 3.85, '#0A0D0E', 0.7)).join('') +
    path(cap, { stroke: '#14181A', sw: 0.45 })
  )
}

/** ConBee III, standing: a glossy field that bends and runs down to the plug. */
function conbee3(s: Scene) {
  const { w, h } = s
  const end = h - 12.2
  const k = end / 50.6
  const at = (px: number, py: number) => `${n((px * 18) / 240)} ${n(((py * 18) / 240) * k)}`
  const field = `M${at(50, 74)}L${at(110, 108)}Q${at(123, 116)} ${at(123, 132)}V${n(((415 * 18) / 240) * k)}L${at(172, 478)}V${n(end)}H${n((118 * 18) / 240)}V${n(((497 * 18) / 240) * k)}L${at(50, 430)}Z`
  return (
    group(w / 2, h, plug(0, 0, 12.6, { w: 12.4, teeth: true }), -90) +
    solid(rounded(0, 0, w, end, [4.4, 4.4, 0.4, 0.4]), '#2A2E31') +
    // The field lies in a wide bevel.
    path(field, { stroke: '#FFFFFF', sw: 2.6, opacity: 0.07 }) +
    path(field, { fill: '#0C0F11', stroke: '#4A5359', sw: 0.35 }) +
    path(`M${at(146, 505)}V${n(end)}H${n((172 * 18) / 240)}V${n(((478 * 18) / 240) * k)}Z`, {
      fill: '#FFFFFF',
      opacity: 0.08,
    }) +
    each(3, (i) => path(`M${at(64, 108 + i * 20)}L${at(108, 137 + i * 20)}`, { stroke: '#5C666C', sw: 0.7 })) +
    label(7.2, 27.6, 'ConBee III', { size: 2.6, color: '#8D979E', weight: 700, rotate: -90, max: 12.5 }) +
    part(
      'button',
      disc((118 * 18) / 240, ((499 * 18) / 240) * k, 0.8, { fill: '#000000', stroke: '#5C666C', sw: 0.25 }),
    )
  )
}

const conbee: Template = (s: Scene) => {
  s.shadow = { top: s.h, r: 0 }
  return s.param<number>('generation', 3) === 2 ? conbee2(s) : conbee3(s)
}

// --- Nabu Casa --------------------------------------------------------------

/** Connect ZBT-1: flat sky-blue stick, plug of the same colour. */
function zbt1(s: Scene) {
  const { w, h } = s
  const end = h - 12.5
  const blue = '#5FBDEB'
  return (
    group(w / 2, h, plug(0, 0, 12.9, { w: 12.3, fill: blue }), -90) +
    solid(rounded(0, 0, w, end, [1.4, 1.4, 0.4, 0.4]), blue, 0.5) +
    // The last part slopes down softly to the end.
    each(4, (i) => box(0.4, 0.4, w - 0.8, 1.9 + i * 1.6, { fill: '#FFFFFF', opacity: 0.05, r: 1.2 })) +
    path(`M${n(w - 0.6)} 5.4V${n(end - 0.6)}H${n(w - 7)}Z`, { fill: '#000000', opacity: 0.05 }) +
    label(w / 2, 13, 'Connect', { size: 3, color: '#FFFFFF', anchor: 'middle', weight: 700, max: 14 }) +
    label(w / 2, 18, 'ZBT-1', { size: 4.2, color: '#FFFFFF', anchor: 'middle', weight: 700, max: 14 })
  )
}

/** Connect ZBT-2: white rod on a square foot of frosted plastic, seen from the side with the USB-C socket. */
function zbt2(s: Scene) {
  const { w, h } = s
  const c = w / 2
  const foot = h - 19.5
  const white = '#EEF0F0'
  const [seat, r] = [foot - 9.6, 13]
  // Rod, trumpet and foot are one outline.
  const down = `V${n(foot - 27)}C${n(c + 12)} ${n(foot - 16)} ${n(c + 14)} ${n(foot - 12)} ${n(c + 17.8)} ${n(seat)}C${n(c + 24)} ${n(foot - 3.4)} ${n(c + 30)} ${n(foot - 0.6)} ${n(c + 37.4)} ${n(foot)}H${n(w - 0.8)}A0.8 0.8 0 0 1 ${w} ${n(foot + 0.8)}V${n(h - r)}A${r} ${r} 0 0 1 ${n(w - r)} ${n(h)}`
  const up = `H${r}A${r} ${r} 0 0 1 0 ${n(h - r)}V${n(foot + 0.8)}A0.8 0.8 0 0 1 0.8 ${n(foot)}H${n(c - 37.4)}C${n(c - 30)} ${n(foot - 0.6)} ${n(c - 24)} ${n(foot - 3.4)} ${n(c - 17.8)} ${n(seat)}C${n(c - 14)} ${n(foot - 12)} ${n(c - 12)} ${n(foot - 16)} ${n(c - 12)} ${n(foot - 27)}V1.6`
  const shade = (x: number, y: number, wide: number, high: number, opacity: number) =>
    box(x, y, wide, high, { fill: '#1D2A33', opacity })
  return (
    solid(`M${n(c - 12)} 1.6A24 3 0 0 1 ${n(c + 12)} 1.6${down}${up}Z`, white, 0.8) +
    path(
      `M${n(c - 37.4)} ${n(foot)}C${n(c - 30)} ${n(foot - 0.6)} ${n(c - 24)} ${n(foot - 3.4)} ${n(c - 17.8)} ${n(seat)}H${n(c + 17.8)}C${n(c + 24)} ${n(foot - 3.4)} ${n(c + 30)} ${n(foot - 0.6)} ${n(c + 37.4)} ${n(foot)}Z`,
      {
        fill: '#1D2A33',
        opacity: 0.05,
      },
    ) +
    line(c - 17.8, seat, c + 17.8, seat, '#8F9AA0', 0.35) +
    line(1, foot, w - 1, foot, '#8F9AA0', 0.35) +
    shade(c + 6, 42, 5.8, foot - 70, 0.06) +
    shade(c + 9, 42, 2.8, foot - 70, 0.06) +
    shade(c - 11.8, 42, 2, foot - 70, 0.04) +
    // The clear upper end carries the status light; it is off in normal operation.
    part(
      'lamp',
      path(`M${n(c - 12)} 1.6A24 3 0 0 1 ${n(c + 12)} 1.6V40.5H${n(c - 12)}Z`, {
        fill: '#C9D1D5',
        stroke: '#7E898F',
        sw: 0.35,
      }) +
        box(c - 9.4, 3, 3.4, 35.5, { fill: '#FFFFFF', opacity: 0.5, r: 1.6 }) +
        box(c + 6, 3, 4.6, 35.5, { fill: '#1D2A33', opacity: 0.08, r: 1.6 }) +
        line(c - 12, 37.6, c + 12, 37.6, '#8F9AA0', 0.3),
      'LED',
      false,
    ) +
    // Frosted lower shell; the recess of the socket is open at the bottom.
    path(rounded(0.3, foot + 1.8, w - 0.6, h - foot - 2.1, [0.4, 0.4, r - 0.3, r - 0.3]), { fill: '#C9D1D5' }) +
    line(0.4, foot + 1.8, w - 0.4, foot + 1.8, '#8F9AA0', 0.35) +
    path(rounded(c - 20.8, foot + 4.1, 41.6, h - foot - 4.3, [2.4, 2.4, 0, 0]), {
      fill: '#B4BEC3',
      stroke: '#7E898F',
      sw: 0.35,
    }) +
    usb(c - 4.5, foot + 9.2, 'c') +
    part('button', disc(c + 12.4, foot + 10.9, 1.5, { fill: '#3A4247', stroke: '#8A939A', sw: 0.3 }), 'Reset')
  )
}

const connect: Template = (s: Scene) => {
  s.shadow = { top: s.h, r: 0 }
  return s.param<number>('generation', 1) === 2 ? zbt2(s) : zbt1(s)
}

// --- Zigbee2MQTT ------------------------------------------------------------

type Kind = 'coordinator' | 'router' | 'end'

const KINDS: Record<Kind, [fill: string, r: number]> = {
  coordinator: ['#E0A100', 3.6],
  router: ['#3C82B8', 2.4],
  end: ['#6E9B5C', 1.7],
}

/** A device of the example network: the coordinator has six corners, the others are round. */
const station = (x: number, y: number, kind: Kind) => {
  const [fill, r] = KINDS[kind]
  if (kind !== 'coordinator') return disc(x, y, r, { fill, stroke: '#FFFFFF', sw: 0.5 })
  const corners = Array.from({ length: 6 }, (_, i) => {
    const a = (Math.PI / 3) * i + Math.PI / 6
    return `${n(x + r * Math.cos(a))} ${n(y + r * Math.sin(a))}`
  })
  return path(`M${corners.join('L')}Z`, { fill, stroke: '#FFFFFF', sw: 0.5 })
}

/** The program in its own window: list of devices, map of an example network, messages. */
const zigbee2mqtt: Template = (s: Scene) => {
  const { w, h, lamps } = s
  s.shadow = { top: 0, r: 2.5 }
  const INK = '#22282C'
  const GREY = '#B4BDC2'
  const bar = 10
  const split = 78
  const foot = h - 17
  const well = lamps.link && !lamps.error && !lamps.warning
  const rows: Kind[] = ['coordinator', 'router', 'end', 'end', 'router', 'end', 'end']
  const c: [number, number] = [113, 42]
  const routers: [number, number][] = [
    [95, 32],
    [132, 31],
    [122, 60],
  ]
  // End devices and the router each one speaks through; the last one goes to the coordinator.
  const ends: [number, number, number][] = [
    [85, 24, 0],
    [84, 42, 0],
    [142, 23, 1],
    [143, 42, 1],
    [109, 66, 2],
    [138, 65, 2],
    [95, 56, 3],
  ]
  const mesh = well ? '#5B8FB0' : '#9AA5AB'
  return (
    housing(0, 0, w, h, '#F4F6F7', 2.5) +
    path(`M0 ${bar}V2.5A2.5 2.5 0 0 1 2.5 0H${w - 2.5}A2.5 2.5 0 0 1 ${w} 2.5V${bar}Z`, { fill: '#2B3238' }) +
    box(0, bar - 0.9, w, 0.9, { fill: '#F2B705' }) +
    led(6.4, 4.7, lamps.link, lamps.error ? 'red' : lamps.warning ? 'yellow' : 'green', {
      r: 1.3,
      off: '#6B757C',
      name: 'Zigbee2MQTT',
    }) +
    label(11, 6.4, 'Zigbee2MQTT', { size: 4.6, color: '#FFFFFF', weight: 600 }) +
    label(w - 41, 6.1, 'Devices', { size: 2.7, color: '#D5DBDE' }) +
    label(w - 27, 6.1, 'Map', { size: 2.7, color: '#D5DBDE' }) +
    each(3, (i) => line(w - 9.5, 3 + i * 1.6, w - 4.5, 3 + i * 1.6, '#FFFFFF', 0.5)) +
    // List of devices; the values are left out.
    box(3, bar + 3, split - 6, foot - bar - 5, { fill: '#FFFFFF', r: 1, stroke: '#CBD3D7', sw: 0.3 }) +
    box(3.2, bar + 3.2, split - 6.4, 6, { fill: '#E4E8EA', r: 0.9 }) +
    label(12, bar + 7.2, 'Friendly name', { size: 2.5, color: INK, weight: 600 }) +
    label(38, bar + 7.2, 'Model', { size: 2.5, color: INK, weight: 600 }) +
    label(61, bar + 7.2, 'LQI', { size: 2.5, color: INK, weight: 600 }) +
    rows
      .map((kind, i) => {
        const y = bar + 13.2 + i * 7
        return (
          group(7.4, y, `<g transform="scale(0.72)">${station(0, 0, kind)}</g>`) +
          box(12, y - 0.8, [17, 20, 14, 19, 16, 21, 15][i]!, 1.6, { fill: '#7C878D', r: 0.7 }) +
          box(38, y - 0.8, [13, 16, 17, 12, 16, 14, 17][i]!, 1.6, { fill: GREY, r: 0.7 }) +
          (i ? box(61, y - 0.8, 8, 1.6, { fill: '#DDE3E6', r: 0.7 }) : '') +
          line(4.4, y + 3.5, split - 4.4, y + 3.5, '#E3E8EA', 0.25)
        )
      })
      .join('') +
    // Map of the network.
    box(split, bar + 3, w - split - 3, foot - bar - 5, { fill: '#FFFFFF', r: 1, stroke: '#CBD3D7', sw: 0.3 }) +
    routers.map(([x, y]) => line(c[0], c[1], x, y, mesh, 0.9)).join('') +
    line(routers[0]![0], routers[0]![1], routers[1]![0], routers[1]![1], mesh, 0.5, 0.55) +
    line(routers[1]![0], routers[1]![1], routers[2]![0], routers[2]![1], mesh, 0.5, 0.55) +
    ends
      .map(([x, y, via]) => {
        const to = routers[via] ?? c
        return line(to[0], to[1], x, y, '#A9B4BA', 0.45)
      })
      .join('') +
    ends.map(([x, y]) => station(x, y, 'end')).join('') +
    routers.map(([x, y]) => station(x, y, 'router')).join('') +
    station(c[0], c[1], 'coordinator') +
    // Messages.
    recess(3, foot + 1, w - 6, h - foot - 4, '#1B2226', 1) +
    each(3, (i) => box(6.5, foot + 3.7 + i * 3.3, 9, 1.2, { fill: well ? '#7FC59B' : '#4C565C', r: 0.6 })) +
    each(3, (i) => box(18, foot + 3.7 + i * 3.3, [74, 52, 88][i]!, 1.2, { fill: well ? '#8E9AA1' : '#4C565C', r: 0.6 }))
  )
}

export const zigbeeCoordinators: Record<string, Template> = {
  'zigbee2mqtt-bridge': zigbee2mqtt,
  'sonoff-zbdongle': zbdongle,
  'sonoff-dongle-plus-mg24': donglePlusMg24,
  'sonoff-dongle-max': dongleMax,
  'smlight-slzb-06': slzb06,
  'smlight-slzb-07': slzb07,
  'dresden-elektronik-conbee': conbee,
  'nabu-casa-connect': connect,
}
