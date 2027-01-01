/**
 * Zigbee devices that Zigbee2MQTT reports: SONOFF, Aqara, IKEA and NOUS, and neutral shapes for the
 * ones that are not in the library. Proportions are measured from the front views of the makers; the
 * order and the names of mains terminals come from their wiring drawings only.
 *
 * Zigbee2MQTT reports no lamps. Only a lamp that shows the connection itself is lit, the others stay
 * dark. A display never shows a value.
 */
import type { Pin } from '../api/types.ts'
import { box, disc, each, group, label, led, line, part, path, type Scene, screw, seam, type Template } from './kit.ts'
import { pinTitle } from './pcb.ts'

const WHITE = '#F2F3F2'
const INK = '#4C5358'
const PRINT = '#8B9296'
const HOLE = '#0F1315'
const EDGE = '#20272C'
const n = (v: number) => String(Math.round(v * 100) / 100)

const rowOf = (s: Scene, id: string): Pin[] => s.model.pins.find((r) => r.id === id)?.pins ?? []
const middle = (x: number, y: number, text: string, size: number, color = INK, weight = 400) =>
  label(x, y, text, { size, color, weight, anchor: 'middle' })

// --- Bodies -----------------------------------------------------------------

/** Outline of a rectangle with round corners whose sides bulge outwards by `b`. */
function pillow(x: number, y: number, w: number, h: number, r: number, b = 0) {
  // Slopes at the ends of the sides, and how far the corners follow them.
  const [sx, sy] = [(2 * b) / (w / 2 - r), (2 * b) / (h / 2 - r)]
  const k = (0.57 * (r - b)) / (1 - sx * sy)
  const [p, q] = [k * (1 - sy), k * (1 - sx)]
  const at = (px: number, py: number) => `${n(x + px)} ${n(y + py)}`
  return (
    `M${at(r, b)}Q${at(w / 2, -b)} ${at(w - r, b)}C${at(w - r + p, b + sx * p)} ${at(w - b - sy * q, r - q)} ${at(w - b, r)}` +
    `Q${at(w + b, h / 2)} ${at(w - b, h - r)}C${at(w - b - sy * q, h - r + q)} ${at(w - r + p, h - b - sx * p)} ${at(w - r, h - b)}` +
    `Q${at(w / 2, h + b)} ${at(r, h - b)}C${at(r - p, h - b - sx * p)} ${at(b + sy * q, h - r + q)} ${at(b, h - r)}` +
    `Q${at(-b, h / 2)} ${at(b, r)}C${at(b + sy * q, r - q)} ${at(r - p, b + sx * p)} ${at(r, b)}Z`
  )
}

const round = (cx: number, cy: number, r: number) =>
  `M${n(cx - r)} ${n(cy)}A${n(r)} ${n(r)} 0 0 1 ${n(cx + r)} ${n(cy)}A${n(r)} ${n(r)} 0 0 1 ${n(cx - r)} ${n(cy)}Z`

/** A moulded part of any outline with its own shadow. */
const moulded = (d: string, fill = WHITE) =>
  group(0.8, 1.4, path(d, { fill: '#000000', opacity: 0.18 })) +
  path(d, { fill }) +
  path(d, { stroke: '#FFFFFF', sw: 0.6, opacity: 0.45 }) +
  path(d, { stroke: '#0B0F12', sw: 0.35, opacity: 0.6 })

/** The parts of a device that does not fill its rectangle. */
function parts(s: Scene, ...art: string[]) {
  s.shadow = { top: s.h, r: 0 }
  return art.join('')
}

/** An edge or a step in the same plastic. */
const ridge = (d: string, fill = 'none', opacity = 0.3) =>
  path(d, { fill }) + path(d, { stroke: EDGE, sw: 0.25, opacity })

/** Darker flanks and a light stripe that make a round body look round. */
const flanks = (x: number, y: number, w: number, h: number) =>
  box(x, y, w * 0.09, h, { fill: '#000000', opacity: 0.07 }) +
  box(x + w * 0.09, y, w * 0.1, h, { fill: '#000000', opacity: 0.035 }) +
  box(x + w * 0.26, y, w * 0.16, h, { fill: '#FFFFFF', opacity: 0.5 }) +
  box(x + w * 0.8, y, w * 0.11, h, { fill: '#000000', opacity: 0.045 }) +
  box(x + w * 0.91, y, w * 0.09, h, { fill: '#000000', opacity: 0.1 })

// --- Printed signs ----------------------------------------------------------

/** Thermometer with its bulb at the bottom; `h` is its whole height. */
const thermometer = (cx: number, cy: number, h: number, color = PRINT) => {
  const [r, t, sw] = [h * 0.23, h * 0.12, h * 0.075]
  const [top, bulb] = [cy - h / 2 + t, cy + h / 2 - r]
  const neck = Math.sqrt(r * r - t * t)
  return (
    path(
      `M${n(cx - t)} ${n(bulb - neck)}V${n(top)}A${n(t)} ${n(t)} 0 0 1 ${n(cx + t)} ${n(top)}V${n(bulb - neck)}A${n(r)} ${n(r)} 0 1 1 ${n(cx - t)} ${n(bulb - neck)}Z`,
      { stroke: color, sw },
    ) +
    line(cx, top + h * 0.16, cx, bulb, color, sw * 1.1) +
    disc(cx, bulb, r * 0.5, { fill: color })
  )
}

const drop = (cx: number, cy: number, h: number) => {
  const r = h * 0.34
  return `M${n(cx)} ${n(cy - h / 2)}C${n(cx + r * 0.5)} ${n(cy - h * 0.2)} ${n(cx + r)} ${n(cy - h * 0.02)} ${n(cx + r)} ${n(cy + h / 2 - r)}A${n(r)} ${n(r)} 0 0 1 ${n(cx - r)} ${n(cy + h / 2 - r)}C${n(cx - r)} ${n(cy - h * 0.02)} ${n(cx - r * 0.5)} ${n(cy - h * 0.2)} ${n(cx)} ${n(cy - h / 2)}Z`
}

/** Waves to both sides of a dot. */
const waves = (cx: number, cy: number, r: number, color: string) =>
  disc(cx, cy, r * 0.2, { fill: color }) +
  [0.45, 0.72, 1]
    .map((k) => {
      const [x, y] = [r * k * 0.76, r * k * 0.65]
      const arc = (side: 1 | -1) =>
        `M${n(cx + side * x)} ${n(cy - y)}A${n(r * k)} ${n(r * k)} 0 0 ${side > 0 ? 1 : 0} ${n(cx + side * x)} ${n(cy + y)}`
      return path(arc(1) + arc(-1), { stroke: color, sw: r * 0.13 })
    })
    .join('')

/** Radio sign with its dot at the bottom. */
const antenna = (cx: number, y: number, r: number, color = INK) => {
  const arc = (k: number) =>
    `M${n(cx - r * k * 0.72)} ${n(y - r * k * 0.72)}A${n(r * k)} ${n(r * k)} 0 0 1 ${n(cx + r * k * 0.72)} ${n(y - r * k * 0.72)}`
  return disc(cx, y - r * 0.12, r * 0.16, { fill: color }) + path(arc(0.62) + arc(1.1), { stroke: color, sw: r * 0.2 })
}

const onOff = (cx: number, cy: number, r: number, color: string, sw: number) =>
  path(`M${n(cx - r * 0.6)} ${n(cy - r * 0.8)}A${n(r)} ${n(r)} 0 1 0 ${n(cx + r * 0.6)} ${n(cy - r * 0.8)}`, {
    stroke: color,
    sw,
  }) + line(cx, cy - r * 1.15, cx, cy - r * 0.1, color, sw)

const flash = (cx: number, cy: number, k: number) =>
  path(
    `M${n(cx + 0.2 * k)} ${n(cy - k)}L${n(cx - 0.55 * k)} ${n(cy + 0.1 * k)}H${n(cx + 0.55 * k)}L${n(cx - 0.2 * k)} ${n(cy + 1.1 * k)}`,
    {
      stroke: INK,
      sw: 0.22 * k,
    },
  )

const wallSwitch = (cx: number, cy: number, k: number) =>
  box(cx - 0.55 * k, cy - k, 1.1 * k, 2 * k, { stroke: INK, sw: 0.22 * k, r: 0.2 * k }) +
  line(cx - 0.3 * k, cy - 0.45 * k, cx + 0.3 * k, cy - 0.45 * k, INK, 0.2 * k)

// --- Displays ---------------------------------------------------------------

const LCD = { glass: '#A8ACAC', ink: '#23282A' }

/**
 * One digit of a glass display that shows nothing: its segments are only faintly there and the
 * middle one is set, as on a display without a reading.
 */
const digit = (x: number, y: number, w: number, h: number, t: number, slant = 0) => {
  const [g, m, b, r] = [t * 0.62, y + h / 2, y + h, x + w]
  const lean = (px: number, py: number) => `${n(px + ((b - py) / h) * slant)} ${n(py)}`
  const bar = (py: number) => `M${lean(x + g, py)}L${lean(r - g, py)}`
  const post = (px: number, from: number, to: number) => `M${lean(px, from + g)}L${lean(px, to - g)}`
  return (
    path(bar(y) + bar(b) + post(x, y, m) + post(r, y, m) + post(x, m, b) + post(r, m, b), {
      stroke: LCD.ink,
      sw: t,
      opacity: 0.09,
    }) + path(bar(m), { stroke: LCD.ink, sw: t })
  )
}

/** Degree sign and a C made of segments. */
const celsius = (x: number, y: number, w: number, h: number, r: number, t: number) =>
  disc(x, y, r, { stroke: LCD.ink, sw: t }) +
  path(`M${n(x + r + t + w)} ${n(y + r)}H${n(x + r + t)}V${n(y + r + h)}H${n(x + r + t + w)}`, {
    stroke: LCD.ink,
    sw: t,
  })

/** Battery sign without a level. */
const battery = (x: number, y: number, w: number, h: number) =>
  box(x, y, w, h, { stroke: LCD.ink, sw: 0.4, r: 0.5 }) +
  box(x + w + 0.2, y + h * 0.28, 0.6, h * 0.44, { fill: LCD.ink })

// --- Parts of relays and plugs ----------------------------------------------

/** Cross-head screw of a terminal at the bottom of its round opening. */
const clamp = (cx: number, cy: number, r: number, p?: Pin, turn = 45) =>
  part(
    'pin',
    disc(cx, cy, r, { fill: HOLE, stroke: EDGE, sw: 0.2 }) +
      screw(cx, cy + r * 0.06, r * 0.78, turn) +
      path(
        `M${n(cx - r * 0.95)} ${n(cy)}A${n(r * 0.95)} ${n(r * 0.95)} 0 0 1 ${n(cx + r * 0.95)} ${n(cy)}A${n(r * 1.15)} ${n(r * 1.05)} 0 0 0 ${n(cx - r * 0.95)} ${n(cy)}Z`,
        { fill: '#000000', opacity: 0.4 },
      ),
    p ? pinTitle(p) : '',
  )

const key = (cx: number, cy: number, r: number, fill = WHITE) =>
  disc(cx, cy, r, { fill, stroke: EDGE, sw: 0.25 }) +
  path(
    `M${n(cx - r * 0.7)} ${n(cy + r * 0.45)}A${n(r * 0.84)} ${n(r * 0.84)} 0 0 0 ${n(cx + r * 0.7)} ${n(cy + r * 0.45)}`,
    { stroke: '#000000', sw: 0.25, opacity: 0.25 },
  )

/**
 * Inside of a socket with earth clips (CEE 7/3), clips above and below. `print` lies on its ground,
 * under the holes; `shutter` is the colour of the covers that close them.
 */
const socket = (
  cx: number,
  cy: number,
  r: number,
  o: { wall: string; ground: string; guide: string; print?: string; shutter?: string },
) => {
  const [edge, gap] = [r * 0.86, r * 0.13]
  const y = Math.sqrt(r * r - edge * edge)
  const guide = (sx: 1 | -1, sy: 1 | -1) =>
    path(
      `M${n(sx * edge)} ${n(sy * gap)}H${n(sx * Math.sqrt(r * r - gap * gap))}A${n(r)} ${n(r)} 0 0 ${sx * sy > 0 ? 1 : 0} ${n(sx * edge)} ${n(sy * y)}Z`,
      { fill: o.guide, stroke: EDGE, sw: 0.2 },
    )
  const clip = (sy: 1 | -1) =>
    box(-2.4, sy > 0 ? r - 5 : -r - 0.1, 4.8, 5.1, { fill: '#2A2F32', r: 0.3 }) +
    box(-1.4, sy > 0 ? r - 4.5 : -r + 0.4, 2.8, 4.1, { fill: '#C3C9CD', r: 0.3, stroke: '#000000', sw: 0.15 }) +
    box(-0.9, sy > 0 ? r - 4.3 : -r + 0.6, 0.6, 3.7, { fill: '#FFFFFF', opacity: 0.7 })
  return (
    disc(cx, cy, r, { fill: o.wall, stroke: EDGE, sw: 0.3 }) +
    disc(cx, cy + 0.5, r - 1, { fill: o.ground }) +
    (o.print ?? '') +
    group(
      cx,
      cy,
      guide(1, 1) +
        guide(1, -1) +
        guide(-1, 1) +
        guide(-1, -1) +
        clip(1) +
        clip(-1) +
        each(2, (i) => {
          const x = i ? 9.5 : -9.5
          const hole = disc(x, 0, 2.75, { fill: o.shutter ?? HOLE, stroke: '#8C9499', sw: 0.4 })
          if (!o.shutter) return hole
          return (
            hole +
            path(`M${n(x - 2.6)} 0A2.6 2.6 0 0 1 ${n(x + 2.6)} 0A3 3 0 0 0 ${n(x - 2.6)} 0Z`, {
              fill: '#000000',
              opacity: 0.28,
            })
          )
        }),
    )
  )
}

/** Draws each model of a family by the last part of its id. */
const byModel =
  (fronts: Record<string, Template>): Template =>
  (s) =>
    fronts[s.model.id.split('.').at(-1) ?? '']?.(s) ?? ''

// --- SONOFF -----------------------------------------------------------------

/** A lamp under the cover, hardly to be seen while it is off. */
const hidden = (x: number, y: number, art = disc(x, y, 0.7, { fill: '#E4E7E7' })) => part('lamp', art, 'LED', false)

/** Two rows on glass: temperature above, humidity below. */
const snzb02d: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 59.5, 62.5, 13.5, 1.2)),
    ridge(pillow(2.4, 2.4, 54.7, 57.2, 11.5, 1), '#E6E7E8', 0.18),
    part(
      'display',
      path(pillow(4.8, 4.7, 50, 52.4, 8.6, 0.9), { fill: LCD.glass }) +
        path(pillow(4.8, 4.7, 50, 52.4, 8.6, 0.9), { stroke: EDGE, sw: 0.4, opacity: 0.55 }) +
        waves(28.5, 9.2, 1.9, LCD.ink) +
        battery(33.1, 8, 4.1, 2.6) +
        digit(14.7, 14.3, 5.9, 12.6, 1.15) +
        digit(24.7, 14.3, 5.9, 12.6, 1.15) +
        disc(33, 27.1, 0.5, { fill: LCD.ink }) +
        celsius(35.8, 14.2, 1.7, 4, 0.45, 0.35) +
        digit(35.6, 21.3, 3, 5.8, 0.65) +
        line(10.3, 30.5, 49, 30.5, LCD.ink, 0.3) +
        digit(21.6, 35.6, 6.2, 14.2, 1.25) +
        digit(31.7, 35.6, 6.2, 14.2, 1.25) +
        disc(41.2, 49.8, 0.55, { fill: LCD.ink }) +
        digit(44.1, 43.1, 3.1, 6.7, 0.7) +
        line(47.3, 35, 44, 41, LCD.ink, 0.35) +
        each(2, (i) => disc(i ? 47 : 44.2, i ? 40.7 : 35.3, 0.45, { stroke: LCD.ink, sw: 0.3 })),
    ),
  )

/** Sealed housing with an eye to hang it up; the cable of the probe leaves at the bottom. */
const snzb02ld: Template = (s) =>
  parts(
    s,
    box(28, 61, 2.6, 4.8, { fill: '#E6E8E8', stroke: EDGE, sw: 0.2 }),
    box(27.2, 61, 4.2, 3.4, { fill: '#F0F1F1', stroke: EDGE, sw: 0.25, r: 0.4 }),
    moulded('M18 7C23.5 5.8 24.8 0 29.25 0S35 5.8 40.5 7Z'),
    moulded(pillow(0, 4.7, 58.5, 58.1, 13.5, 1.2)),
    path('M20.4 5.6C24.5 4.6 25.4 0.9 29.25 0.9S34 4.6 38.1 5.6Z', { fill: WHITE }),
    disc(29.25, 2.9, 1.45, { fill: '#FFFFFF', stroke: EDGE, sw: 0.3 }),
    ridge(pillow(4.9, 9, 48.9, 46.2, 10.5, 1), '#FAFBFA', 0.3),
    middle(29.25, 60.2, 'SONOFF', 3.4, PRINT, 700),
    part(
      'display',
      path(pillow(8.8, 13.1, 40.8, 37.4, 5.4, 0.7), { fill: '#A6B0AA' }) +
        path(pillow(8.8, 13.1, 40.8, 37.4, 5.4, 0.7), { stroke: EDGE, sw: 0.35, opacity: 0.5 }) +
        waves(13.3, 18.6, 2.4, LCD.ink) +
        battery(33.4, 17, 6.4, 3.2) +
        digit(17.6, 24.8, 5.6, 12, 1.3, 1) +
        digit(26, 24.8, 5.6, 12, 1.3, 1) +
        disc(32.9, 36.7, 0.6, { fill: LCD.ink }) +
        digit(34, 24.8, 5.6, 12, 1.3, 1) +
        celsius(42.8, 27.2, 2.7, 6.2, 0.9, 0.55),
    ),
  )

const snzb02p: Template = (s) =>
  parts(
    s,
    part('button', box(19.4, 43, 6.2, 2.9, { fill: '#E3E6E6', stroke: EDGE, sw: 0.3, r: 0.6 })),
    moulded(round(22.5, 22.5, 22.5)),
    disc(22.5, 22.5, 21.2, { stroke: '#FFFFFF', sw: 0.7, opacity: 0.7 }),
    disc(22.5, 22.5, 20.6, { stroke: EDGE, sw: 0.2, opacity: 0.18 }),
    path('M4 32.6A21 21 0 0 0 41 32.6A24 24 0 0 1 4 32.6Z', { fill: '#000000', opacity: 0.06 }),
    thermometer(22.7, 22.5, 8.6, '#9A9EA1'),
    path(drop(19.7, 22.3, 1.4) + drop(25.5, 19.9, 1.4), { fill: '#9A9EA1' }),
    hidden(22.5, 2.5),
  )

/** Seen from the side: the dome of the detector looks up, the bowl sits on its magnetic foot. */
const snzb03p: Template = (s) => {
  const dome = 'M13.8 7.1C13.8 2.7 17.4 0 22 0S30.2 2.7 30.2 7.1Z'
  const pot = 'M1.9 8Q1.9 6.9 3.2 6.9H40.8Q42.1 6.9 42.1 8V38C42.1 45.6 38 52.2 31.8 57.1H12.2C6 52.2 1.9 45.6 1.9 38Z'
  /** Both sides of the bowl, `w` wide at the top. */
  const bent = (w: number) => {
    const side = (k: 1 | -1) => {
      const x = (v: number) => n(22 + k * v)
      const [out, top, end] = [19.9, 19.9 - w, 9.6 - w * 0.55]
      return `M${x(out)} 7.1V38C${x(out)} 45.6 ${x(16)} 52.2 ${x(9.8)} 57H${x(end)}C${x(16 - w)} 51.6 ${x(top)} 45.2 ${x(top)} 38V7.1Z`
    }
    return side(1) + side(-1)
  }
  const foot = 'M0 62.4C0 58.6 3.4 56.9 8.5 56.9H35.5C40.6 56.9 44 58.6 44 62.4V63.9Q44 65 42.9 65H1.1Q0 65 0 63.9Z'
  return parts(
    s,
    path(dome, { fill: '#DDE1E8' }),
    path('M16.6 7L18.6 2.4M19.9 7L20.8 0.5M24.1 7L23.2 0.5M27.4 7L25.4 2.4M15 4.6H29M17 2.2H27', {
      stroke: '#AEB6C0',
      sw: 0.3,
    }),
    disc(19.3, 3, 0.8, { fill: '#FFFFFF', opacity: 0.8 }),
    path(dome, { stroke: EDGE, sw: 0.3, opacity: 0.5 }),
    group(0.8, 1.4, path(pot, { fill: '#000000', opacity: 0.18 })),
    moulded(foot),
    path('M3.4 59.3Q6 57.9 11 57.8H20Q10 58.4 6.4 60.4Q3.6 61 3.4 59.3Z', { fill: '#FFFFFF', opacity: 0.8 }),
    path('M0.4 62.2H43.6V63.9Q43.6 64.7 42.9 64.7H1.1Q0.4 64.7 0.4 63.9Z', { fill: '#000000', opacity: 0.05 }),
    path('M9.6 57.2H34.4Q31 58.5 22 58.5T9.6 57.2Z', { fill: '#000000', opacity: 0.22 }),
    path(pot, { fill: WHITE }),
    // The shade runs down the sides and follows the bowl.
    ...[
      [2.1, 0.05],
      [4.4, 0.05],
      [7.2, 0.035],
    ].map(([w, opacity]) => path(bent(w!), { fill: '#000000', opacity: opacity! })),
    box(13, 7.3, 6.5, 42, { fill: '#FFFFFF', r: 3.2, opacity: 0.45 }),
    path(pot, { stroke: '#0B0F12', sw: 0.35, opacity: 0.6 }),
    line(2.2, 33.2, 41.8, 33.2, EDGE, 0.2, 0.35),
    part('button', box(18, 12.9, 6.6, 4.6, { fill: '#ECEDED', stroke: EDGE, sw: 0.3, r: 2.3 })),
    box(19.2, 13.4, 4.2, 0.6, { fill: '#FFFFFF', r: 0.3, opacity: 0.8 }),
  )
}

/** Transmitter and magnet, side by side with their marks at the same height. */
const snzb04p: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 32, 50.5, 3)),
    flanks(0.4, 2.6, 31.2, 45.2),
    line(0.3, 2.5, 31.7, 2.5, EDGE, 0.2, 0.35),
    line(0.3, 48.4, 31.7, 48.4, EDGE, 0.2, 0.25),
    box(30.6, 12.4, 1.1, 27, { fill: '#000000', opacity: 0.08, r: 0.5 }),
    line(24.8, 24.6, 27.9, 24.6, '#8D9498', 0.35),
    hidden(16, 38.7),
    moulded(pillow(35.5, 12.4, 12, 27, 1.8)),
    flanks(35.8, 13.6, 11.4, 24.6),
    line(35.8, 13.6, 47.2, 13.6, EDGE, 0.2, 0.3),
    line(35.8, 38.2, 47.2, 38.2, EDGE, 0.2, 0.3),
    line(37.7, 24.6, 39.8, 24.6, '#8D9498', 0.35),
  )

/** The side with the two probes. */
const snzb05p: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 48, 48, 13.5, 1.1)),
    ridge(pillow(5, 4.6, 38, 38.8, 8.4, 0.8), '#FAFBFA', 0.2),
    hidden(24, 9, path(drop(24, 9, 3.2), { fill: '#EDF0F0', stroke: '#D9DDDD', sw: 0.15 })),
    ...[
      [8.2, 8, 45],
      [39.8, 8, 135],
      [39.8, 40, 225],
      [8.2, 40, 315],
    ].map(([x, y, turn]) =>
      group(x!, y!, path('M-1.6 -5.4Q1.8 0 -1.6 5.4', { stroke: '#000000', sw: 1.1, opacity: 0.08 }), turn!),
    ),
    ...[14.9, 32.9].map(
      (x) =>
        disc(x, 24.3, 1.9, { fill: '#000000', opacity: 0.1 }) +
        disc(x, 23.9, 1.2, { fill: '#C6933A', stroke: '#6E4F18', sw: 0.2 }) +
        disc(x, 23.9, 0.65, { fill: '#F0CF86' }),
    ),
  )

const zbminir2: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 39.5, 33, 5)),
    path('M0.2 25H39.3V28A4.8 4.8 0 0 1 34.5 32.8H5A4.8 4.8 0 0 1 0.2 28Z', { fill: '#5B5D62' }),
    path('M0.4 30.2A4.8 4.8 0 0 0 5 32.7H34.5A4.8 4.8 0 0 0 39.1 30.2', { stroke: '#000000', sw: 0.5, opacity: 0.25 }),
    seam(0.2, 25, 39.3, 25),
    label(3.2, 7.6, 'SONOFF', { size: 3.5, color: '#7B8084', weight: 700, spacing: 0.22 }),
    part('button', key(34.6, 6.8, 2.6)),
    antenna(34.6, 13.6, 0.95, '#7B8084'),
    led(34.6, 15, s.lamps.link, 'green', { r: 0.5, off: '#CDD2D4', name: 'LED' }),
    ...rowOf(s, 'terminals').map((p, i) => {
      const x = 7.2 + i * 5.04
      return (
        middle(x, 21.1, p.name, 1.75, INK, 600) +
        (p.name.startsWith('S') ? wallSwitch(x, 22.8, 0.95) : flash(x, 22.7, 0.95)) +
        clamp(x, 28.6, 1.95, p)
      )
    }),
  )

const miniZb2gs: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 45, 39.4, 7)),
    path('M0.2 31H44.8V32.4A6.8 6.8 0 0 1 38 39.2H7A6.8 6.8 0 0 1 0.2 32.4Z', { fill: '#B2DE36' }),
    path('M1 35.2A6.8 6.8 0 0 0 7 39.1H38A6.8 6.8 0 0 0 44 35.2', { stroke: '#000000', sw: 0.5, opacity: 0.2 }),
    seam(0.2, 31, 44.8, 31),
    box(14.5, 1.2, 16.1, 7.4, { fill: '#F5F6F5', stroke: EDGE, sw: 0.2, r: 3.7, opacity: 0.6 }),
    part('button', key(18.1, 4.9, 2.6)),
    part('lamp', disc(27, 4.9, 2.6, { fill: '#EFF0F0', stroke: '#B9BFC2', sw: 0.25 }), 'LED', false),
    label(16, 20.8, 'SONOFF', { size: 3, color: '#9A9EA1', weight: 700, spacing: 0.22 }),
    ...rowOf(s, 'terminals').map((p, i) => {
      const x = 7.5 + i * 5.03
      return middle(x, 29.6, p.name, 2.2, '#8B9094', 600) + clamp(x, 34.5, 1.85, p, [25, 70, 0, 0, 60, 35, 90][i])
    }),
  )

// --- Aqara ------------------------------------------------------------------

const small = (s: Scene, sign: string, lamp: number) =>
  parts(
    s,
    moulded(pillow(0, 0, 36, 36, 9.5, 0.7), '#F7F8F8'),
    path(pillow(1.2, 1.2, 33.6, 33.6, 8.6, 0.6), { stroke: '#FFFFFF', sw: 0.6, opacity: 0.9 }),
    path(pillow(1.7, 1.7, 32.6, 32.6, 8.3, 0.6), { stroke: EDGE, sw: 0.2, opacity: 0.12 }),
    sign,
    led(18, lamp, false, 'blue', { r: 0.45, off: '#B9C0C4', name: 'LED' }),
  )

/** Its thermometer is a thin line around the bulb, with three marks inside the tube. */
const wsdcgq11lm: Template = (s) => {
  const color = '#C2C5CC'
  return small(
    s,
    path('M16.5 18.9V11.8A1.5 1.5 0 0 1 19.5 11.8V18.9A3 3 0 1 1 16.5 18.9Z', { stroke: color, sw: 0.55 }) +
      disc(18, 21.5, 1.6, { fill: color }) +
      line(18, 17.4, 18, 21, color, 0.6) +
      each(3, (i) => line(18.3, 12.7 + i * 1.3, 19.4, 12.7 + i * 1.3, color, 0.45)),
    31.2,
  )
}

const djt11lm: Template = (s) => {
  const wave = (x: number) => `M${n(x)} 13.6${[0, 1, 2, 3, 4].map((i) => `q${i % 2 ? -0.7 : 0.7} 1 0 2`).join('')}`
  return small(s, [15.4, 16.8, 19.2, 20.6].map((x) => path(wave(x), { stroke: '#C6C9CB', sw: 0.5 })).join(''), 28.4)
}

/** Sensor and magnet; the magnet is measured from the maker's picture. */
const mccgq11lm: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 22, 41, 5.2, 0.3), '#F7F8F8'),
    path(pillow(1, 1, 20, 39, 4.4, 0.3), { stroke: EDGE, sw: 0.2, opacity: 0.14 }),
    box(3.4, 3.6, 4, 33.8, { fill: '#FFFFFF', r: 2, opacity: 0.7 }),
    led(11, 31, false, 'blue', { r: 0.45, off: '#8D959A', name: 'LED' }),
    moulded(pillow(25, 7.5, 11.5, 26, 3.6, 0.2), '#F7F8F8'),
    path(pillow(25.9, 8.4, 9.7, 24.2, 2.9, 0.2), { stroke: EDGE, sw: 0.2, opacity: 0.14 }),
    box(27.4, 11, 2.2, 19, { fill: '#FFFFFF', r: 1.1, opacity: 0.7 }),
  )

const sjcgq11lm: Template = (s) =>
  parts(
    s,
    moulded(round(25, 25, 25), '#F7F8F8'),
    disc(25, 25, 23.4, { stroke: '#FFFFFF', sw: 0.9, opacity: 0.8 }),
    disc(25, 25, 21.6, { fill: '#EDEFF0', opacity: 0.6 }),
    disc(24.3, 23.6, 17, { fill: '#F4F5F6' }),
    disc(23.4, 21.8, 11, { fill: '#FBFCFC' }),
    path('M5.4 34.4A21.8 21.8 0 0 0 44.6 34.4A24.6 24.6 0 0 1 5.4 34.4Z', { fill: '#000000', opacity: 0.07 }),
    part('button', path(drop(25, 25.7, 11.1), { fill: '#D3D6D7' }) + path(drop(25, 24.3, 5.4), { fill: '#FBFCFC' })),
  )

/** Upright body with the window of the detector; its foot is not drawn. */
const rtcgq14lm: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 33.1, 41.6, 1.6), '#F7F8F8'),
    flanks(0.4, 0.8, 32.3, 40),
    box(1.5, 7.9, 30.1, 21, { fill: '#C9CCD2', stroke: EDGE, sw: 0.3, r: 1.6 }),
    box(2.2, 8.7, 28.7, 19.4, { fill: '#E4E5EA', r: 1.2 }),
    box(2.2, 8.7, 4.2, 19.4, { fill: '#000000', r: 1.2, opacity: 0.07 }),
    box(26.7, 8.7, 4.2, 19.4, { fill: '#000000', r: 1.2, opacity: 0.09 }),
    box(9, 9.2, 6, 18.4, { fill: '#FFFFFF', r: 1, opacity: 0.45 }),
    box(14.8, 3.5, 3.5, 1.8, { fill: '#D9DBE0', stroke: EDGE, sw: 0.2, r: 0.9 }),
    middle(16.55, 35.8, 'Aqara', 4, '#A6ABAF'),
    line(0.3, 40.4, 32.8, 40.4, EDGE, 0.25, 0.3),
  )

/** Seen from the side of the screws. The names of the terminals are printed on the upper edge. */
const dcmK01: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 48, 45.5, 6.8), '#F1F1F0'),
    path(pillow(0.9, 0.9, 46.2, 43.7, 6), { stroke: '#FFFFFF', sw: 0.5, opacity: 0.8 }),
    ...rowOf(s, 'top').map((p, i) => clamp(6.45 + i * 7.01, 5.4, 2.6, p, [20, 65, 5, 40, 80, 30][i])),
    middle(24, 24, 'Aqara', 5.2, '#AEB1B6'),
    part('button', box(7.1, 37.5, 7.9, 4.3, { fill: '#F8F8F8', stroke: EDGE, sw: 0.25, r: 2.15 })),
    box(8.4, 38, 5.2, 0.6, { fill: '#FFFFFF', r: 0.3, opacity: 0.9 }),
    ...rowOf(s, 'bottom').map((p, i) => clamp(19 + i * 5, 39.6, 2.1, p, [0, 45, 0][i])),
    led(34.9, 39.7, false, 'blue', { r: 0.45, off: '#2D3336', name: 'LED' }),
  )

// --- IKEA -------------------------------------------------------------------

/** Two slim bars; the one with the battery has a dark line, the magnet only a groove. */
const e2013: Template = (s) =>
  parts(
    s,
    ...[0, 22].map(
      (x) =>
        moulded(pillow(x, 0, 18, 88, 5.6, 0.2), '#F1F2F0') +
        path(pillow(x + 1.1, 1.1, 15.8, 85.8, 4.8, 0.2), { stroke: EDGE, sw: 0.2, opacity: 0.13 }) +
        box(x + 3.4, 25, 3.2, 54, { fill: '#FFFFFF', r: 1.6, opacity: 0.65 }) +
        (x
          ? box(x + 3.4, 18.9, 11.2, 1, { fill: '#D7D9D7', stroke: '#B3B8BA', sw: 0.15, r: 0.5 })
          : box(x + 3.4, 18.9, 11.2, 1, { fill: '#7F8A91', stroke: '#5F6A71', sw: 0.15, r: 0.5 })),
    ),
  )

/** Sounder under a field of holes: rows of four and five in turn. */
const e2202: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 40, 70, 9.6, 0.4), '#F1F2F0'),
    path(pillow(1.6, 1.6, 36.8, 66.8, 8.4, 0.4), { stroke: '#FFFFFF', sw: 0.8, opacity: 0.8 }),
    path(pillow(2.3, 2.3, 35.4, 65.4, 8, 0.4), { stroke: EDGE, sw: 0.2, opacity: 0.12 }),
    each(7, (row) =>
      each(row % 2 ? 5 : 4, (i) =>
        disc(27.2 + (i - (row % 2 ? 2 : 1.5)) * 2.66, 44.6 + row * 2.28, 0.76, {
          fill: '#5E6568',
          stroke: '#C5C9CA',
          sw: 0.2,
        }),
      ),
    ),
  )

const e2134: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 70, 70, 16, 1.2), '#EFEFEF'),
    path(pillow(2.2, 2.2, 65.6, 65.6, 14.6, 1.1), { stroke: '#FFFFFF', sw: 0.9, opacity: 0.75 }),
    path(pillow(3.2, 3.2, 63.6, 63.6, 14, 1.1), { stroke: EDGE, sw: 0.2, opacity: 0.1 }),
    disc(35.6, 36.4, 22.9, { fill: '#000000', opacity: 0.1 }),
    disc(35, 35, 22.5, { fill: '#F4F4F4', stroke: EDGE, sw: 0.3 }),
    disc(34, 33.6, 18, { fill: '#F7F7F7' }),
    disc(33, 32, 12.5, { fill: '#FAFAFA' }),
    disc(32, 30.4, 6.5, { fill: '#FEFEFE' }),
    path('M16.4 45A21.2 21.2 0 0 0 53.6 45A23.6 23.6 0 0 1 16.4 45Z', { fill: '#000000', opacity: 0.07 }),
  )

const e2206: Template = (s) =>
  parts(
    s,
    moulded(pillow(0, 0, 56, 56, 13, 1), '#F5F6F5'),
    ridge(pillow(1.7, 1.7, 52.6, 52.6, 11.8, 0.9), '#E0E1E0', 0.35),
    socket(28, 28, 19.8, {
      wall: '#B9BCBB',
      ground: '#D2D4D3',
      guide: '#DCDEDD',
      shutter: '#C9CCCB',
      print: middle(28, 38.4, '16A', 2.6, '#AEB2B1', 600),
    }),
  )

// --- NOUS -------------------------------------------------------------------

/** Contents of a rail housing with a raised middle between `from` and `to`. */
const middlePart = (w: number, from: number, to: number) =>
  box(-0.1, from - 1.2, w + 0.2, 1.4, { fill: '#000000', opacity: 0.1 }) +
  box(0, from, w, to - from, { fill: '#FBFCFB', r: 0.8 }) +
  box(0, from, w, to - from, { stroke: EDGE, sw: 0.3, r: 0.8, opacity: 0.55 }) +
  box(0.4, to, w - 0.8, 1.3, { fill: '#000000', opacity: 0.16 })

const d1z: Template = (s) =>
  parts(
    s,
    box(5, 90.6, 9, 3.3, { fill: '#D5D9DA', stroke: EDGE, sw: 0.25, r: 0.8 }),
    moulded(pillow(0, 0, 19, 92, 0.9)),
    ...[[rowOf(s, 'power'), 9.5, 5, 'Power'] as const, [rowOf(s, 'load'), 82.5, 88.9, 'Load'] as const].map(
      ([pins, y, text, name]) =>
        pins
          .map((p, i) => clamp(5 + i * 8.9, y, 3.2, p, 20) + middle(i ? 16.5 : 2.6, text, p.name, 2.6, PRINT))
          .join('') + middle(9.6, text, name, 2.2, PRINT),
    ),
    middlePart(19, 22.8, 69.4),
    label(9.6, 29.4, 'NOUS', { size: 4.4, color: PRINT, weight: 700, spacing: 0.35, anchor: 'middle' }),
    middle(9.5, 33.6, 'Zigbee', 2.7, PRINT, 600),
    box(4.9, 35.5, 9.3, 4, { stroke: PRINT, sw: 0.3, r: 0.6 }),
    middle(9.55, 38.6, '16A', 3, PRINT, 700),
    seam(0.2, 41, 18.8, 41),
    antenna(3.5, 45.2, 1.9, PRINT),
    led(9.4, 44, false, 'blue', { r: 1.3, off: '#8D969B', name: 'Status' }),
    ...['ON', 'OFF', 'Pair'].map((t, i) => label(13.2, 42.9 + i * 1.75, t, { size: 1.7, color: PRINT })),
    middle(9.5, 48.6, 'Status', 1.9, PRINT, 700),
    part(
      'button',
      disc(9.5, 55.3, 4.9, { fill: '#F0231B', stroke: '#A3140F', sw: 0.25 }) + onOff(9.5, 55.7, 2.8, '#FFFFFF', 0.9),
    ),
    label(0.7, 60.6, 'Power', { size: 1.2, color: PRINT, weight: 700 }),
    label(0.7, 61.9, 'Monitoring', { size: 1.2, color: PRINT, weight: 700 }),
    line(15.2, 57.8, 15.2, 61.6, PRINT, 0.2),
    path('M17.4 57.8V59L16.6 60.2M17.4 60.4V61.6', { stroke: PRINT, sw: 0.2 }),
    each(4, (i) => seam(0.3, 63.1 + i * 1.6, 18.7, 63.1 + i * 1.6)),
  )

/** Three-phase meter: the green plugs stand edge-on, their poles lie behind each other. */
const d4z: Template = (s) => {
  /** Only the end of each terminal is seen: its contacts lie one behind the other, toward the rail. */
  const plug = (x: number, y: number, w: number, h: number, cut: number[]) =>
    box(x + 0.6, y + 0.8, w, h, { fill: '#000000', opacity: 0.18 }) +
    part(
      'terminals',
      box(x, y, w, h, { fill: '#8FD94A', stroke: '#3F6B1B', sw: 0.3, r: 0.4 }) +
        box(x + w - 1.5, y + 0.4, 1.2, h - 0.8, { fill: '#000000', opacity: 0.12 }) +
        cut.map((c) => line(x + 0.2, c, x + w - 0.2, c, '#3F6B1B', 0.3, 0.8)).join(''),
    )
  const lamp = (y: number, name: string, color: 'green' | 'red', off: string) =>
    label(12.4, y + 0.7, name, { size: 1.9, color: INK, weight: 700, anchor: 'end' }) +
    led(15.6, y, false, color, { w: 4.7, h: 1.9, off, name })
  return parts(
    s,
    box(4.6, 0, 2.2, 2.4, { fill: '#E0641E', stroke: '#7E3208', sw: 0.2, r: 0.2 }),
    plug(2.1, 1.8, 10.5, 16.4, [9.8, 16.4]),
    disc(3.4, 4, 0.45, { fill: '#5E9A2C' }) + disc(11.3, 4, 0.45, { fill: '#5E9A2C' }),
    box(6.2, 111.4, 2.4, 2.3, { fill: '#E0641E', stroke: '#7E3208', sw: 0.2, r: 0.2 }),
    plug(4.3, 99, 7.6, 12.8, [109.8]),
    box(0.3, 18, 13.4, 2.4, { fill: '#F7F8F7', stroke: EDGE, sw: 0.3, r: 0.4 }),
    moulded(pillow(0, 19.8, 18, 80.1, 1)),
    middlePart(18, 37.4, 82.4),
    antenna(2.8, 43.4, 1.7, PRINT),
    lamp(41.6, 'status', 'green', '#9DBFA5'),
    lamp(44.2, 'alarm', 'red', '#C79C99'),
    label(8.4, 51.7, 'NOUS', { size: 4.2, color: PRINT, weight: 700, spacing: 0.35, anchor: 'middle' }),
    middle(8.4, 55.6, 'Zigbee', 2.6, PRINT, 600),
    box(3.6, 58.4, 9.2, 3.9, { stroke: PRINT, sw: 0.3, r: 0.6 }),
    middle(8.2, 61.4, '120A', 2.9, PRINT, 700),
    disc(2.9, 75.3, 1.7, { stroke: INK, sw: 0.25 }),
    middle(2.9, 76, 'R', 2, INK, 600),
    path('M4.9 74.4L6 75.3L4.9 76.2Z', { fill: INK }),
    middle(2.9, 79.2, 'reset', 1.6, INK, 600),
    part(
      'button',
      path('M17.7 72.1H11A3.5 3.5 0 0 0 11 79.1H17.7Z', { fill: '#F4F5F4', stroke: EDGE, sw: 0.5 }) +
        disc(10.9, 75.6, 1.9, { fill: '#FFFFFF' }),
    ),
  )
}

/** Clear ring around the socket and a scale of colours on its ground. */
const a1z: Template = (s) => {
  const at = (deg: number, r: number) =>
    `${n(23 + r * Math.cos((deg * Math.PI) / 180))} ${n(23 + r * Math.sin((deg * Math.PI) / 180))}`
  const scale = ['#3C9FC4', '#45B59A', '#6DBE45', '#C4D32F', '#F1D02B', '#F39A24', '#E8432E', '#C52A66', '#7B3A93']
  return parts(
    s,
    moulded(round(23, 23, 23), '#EDF0F2'),
    disc(23, 23, 21.9, { stroke: '#FFFFFF', sw: 1.2, opacity: 0.85 }),
    disc(23, 23, 21.2, { stroke: '#9FAAB1', sw: 0.3, opacity: 0.8 }),
    path(`M${at(200, 22)}A22 22 0 0 1 ${at(250, 22)}`, { stroke: '#FFFFFF', sw: 1.1 }),
    path(`M${at(20, 22)}A22 22 0 0 1 ${at(60, 22)}`, { stroke: '#B8C3C9', sw: 0.9 }),
    socket(23, 23, 19.5, {
      wall: '#CDD2D5',
      ground: '#DFE3E5',
      guide: '#E9ECED',
      shutter: '#D9DDDF',
      print:
        disc(23, 23, 16.6, { fill: '#FAFBFB' }) +
        scale
          .map((c, i) =>
            path(`M${at(182 + i * 19.6, 15.2)}A15.2 15.2 0 0 1 ${at(201 + i * 19.6, 15.2)}`, { stroke: c, sw: 2.6 }),
          )
          .join('') +
        middle(23, 18.6, 'Zigbee', 4.2, '#262C33', 600) +
        middle(23, 27.8, 'max', 2, '#5C6468') +
        middle(23, 30.6, '3680W', 2.5, '#5C6468'),
    }),
  )
}

// --- Devices that are not in the library ------------------------------------

const GREY = '#7E888F'
const SIGN = '#F1F4F6'

/** A plain grey body without a brand and with one lamp for the connection. */
const plain = (s: Scene, d: string, x: number, y: number, ...art: string[]) =>
  parts(
    s,
    moulded(d, GREY),
    led(x, y, s.lamps.link, 'green', { r: 1, off: '#565F66', name: 'Zigbee' }),
    antenna(x, y - 2.2, 1.8, SIGN),
    ...art,
  )

const anyContact: Template = (s) =>
  plain(
    s,
    pillow(0, 0, 28, 60, 4),
    14,
    52,
    path('M8 32V14H20V32M20 14L12.6 17.4V35.4L20 32', { stroke: SIGN, sw: 1.1 }),
    disc(14.6, 25.6, 0.8, { fill: SIGN }),
    line(5.5, 38, 22.5, 38, SIGN, 0.6, 0.5),
    moulded(pillow(32, 12, 13, 36, 3), GREY),
    path('M35.4 25V31.4A3.1 3.1 0 0 0 41.6 31.4V25', { stroke: SIGN, sw: 1.8 }),
    line(34.5, 26.6, 36.3, 26.6, GREY, 0.7) + line(40.7, 26.6, 42.5, 26.6, GREY, 0.7),
  )

const anyTemperature: Template = (s) =>
  plain(
    s,
    pillow(0, 0, 50, 50, 9),
    42,
    42.4,
    thermometer(20, 24.5, 27, SIGN),
    each(3, (i) => line(26, 14.6 + i * 3.8, i % 2 ? 28.6 : 30.4, 14.6 + i * 3.8, SIGN, 0.8)),
    path(drop(37, 23, 8), { stroke: SIGN, sw: 0.9 }),
  )

const anyMotion: Template = (s) =>
  plain(
    s,
    pillow(0, 0, 50, 60, 7),
    25,
    54.4,
    disc(25, 24, 16.4, { fill: '#000000', opacity: 0.16 }),
    disc(25, 23.4, 15.6, { fill: '#D9DEE1', stroke: EDGE, sw: 0.35 }),
    ...[-10, -5, 0, 5, 10].map((d) => {
      const half = Math.sqrt(15.4 * 15.4 - d * d)
      return (
        line(25 + d, 23.4 - half, 25 + d, 23.4 + half, '#8F999F', 0.35, 0.7) +
        line(25 - half, 23.4 + d, 25 + half, 23.4 + d, '#8F999F', 0.35, 0.7)
      )
    }),
    disc(20, 17.4, 3, { fill: '#FFFFFF', opacity: 0.45 }),
  )

const anyLeak: Template = (s) =>
  plain(
    s,
    round(27.5, 27.5, 27.5),
    27.5,
    47.6,
    disc(27.5, 27.5, 25, { stroke: '#FFFFFF', sw: 0.6, opacity: 0.3 }),
    ...[7.4, 47.6].map(
      (x) =>
        disc(x, 27.5, 2.6, { fill: '#5C666D' }) +
        disc(x, 27.5, 1.6, { fill: '#C3C9CD', stroke: EDGE, sw: 0.2 }) +
        disc(x - 0.4, 27.1, 0.5, { fill: '#FFFFFF', opacity: 0.8 }),
    ),
    path(drop(27.5, 21.6, 18), { stroke: SIGN, sw: 1.4 }),
    path('M16.5 34.8q2.75 -2.4 5.5 0t5.5 0t5.5 0t5.5 0', { stroke: SIGN, sw: 1 }),
  )

const anyPlug: Template = (s) =>
  plain(
    s,
    pillow(0, 0, 58, 62, 9),
    51.6,
    56,
    socket(29, 29, 20, { wall: '#4E575D', ground: '#69737A', guide: '#5C666D' }),
    onOff(7, 55, 2.2, SIGN, 0.7),
  )

const anyRelay: Template = (s) =>
  plain(
    s,
    pillow(0, 0, 50, 46, 4),
    43.4,
    8.6,
    box(0.4, 33, 49.2, 0.4, { fill: '#000000', opacity: 0.3 }),
    each(6, (i) => clamp(7.5 + i * 7, 39, 2.5)),
    path('M8 24.5H15L24.6 18.6M27 24.5H34', { stroke: SIGN, sw: 1.1 }),
    each(2, (i) => disc(i ? 26.4 : 15.4, 24.5, 1.1, { fill: GREY, stroke: SIGN, sw: 0.8 })),
    box(15.4, 8.2, 11, 5.4, { stroke: SIGN, sw: 0.9 }),
    line(18.6, 13.6, 23.2, 8.2, SIGN, 0.8),
    path('M20.9 14.6V20', { stroke: SIGN, sw: 0.6, opacity: 0.6 }),
  )

export const zigbeeDevices: Record<string, Template> = {
  'sonoff-zigbee-sensor': byModel({
    'snzb-02d': snzb02d,
    'snzb-02ld': snzb02ld,
    'snzb-02p': snzb02p,
    'snzb-03p': snzb03p,
    'snzb-04p': snzb04p,
    'snzb-05p': snzb05p,
  }),
  'sonoff-zigbee-relay': byModel({ zbminir2, 'mini-zb2gs': miniZb2gs }),
  'aqara-sensor': byModel({ wsdcgq11lm, mccgq11lm, sjcgq11lm, djt11lm, rtcgq14lm }),
  'aqara-relay': byModel({ 'dcm-k01': dcmK01 }),
  'ikea-sensor': byModel({ parasoll: e2013, badring: e2202, vallhorn: e2134 }),
  'ikea-plug': byModel({ inspelning: e2206 }),
  'nous-zigbee-din': byModel({ d1z, d4z }),
  'nous-zigbee-plug': byModel({ a1z }),
  'generic-zigbee': byModel({
    contact: anyContact,
    temperature: anyTemperature,
    motion: anyMotion,
    leak: anyLeak,
    plug: anyPlug,
    relay: anyRelay,
  }),
}
