import type { Model } from '../api/types.ts'
import {
  box,
  cardSlot,
  contact,
  cover,
  DARK,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  label,
  led,
  line,
  part,
  path,
  portCount,
  railClip,
  recess,
  rj45,
  type Scene,
  screw,
  seam,
  statusLed,
  type Template,
  type Terminal,
  terminals,
  usb,
  vents,
} from './kit.ts'

/** Print on dark and on light bodies. */
const INK = '#E9EBEC'
const PRINT = '#30363A'
const PIT = '#131517'
const CREAM = '#EEEDE7'
const MINT = '#7BC184'
const CHAR = '#3A3C40'
const PALE = '#DADCD8'
const BLUE = '#1E87C8'
const ORANGE = '#E8762B'
const RED = '#CE2A2E'
/** Unlit lens of an input or output lamp; Delta uses red ones. */
const POINT = '#8B7370'

type Lamp = ReturnType<typeof statusLed>

/**
 * COM, USB and fieldbus lamps follow traffic that OTCenter does not see, and a
 * warning does not prove a low battery. These stay dark.
 */
const lamp = (name: string, on: Lamps): Lamp =>
  /^(COM|USB|CAN|RS-|BAT|FB)/.test(name) ? [name, false, 'orange'] : statusLed(name, on)

interface LampStyle {
  size?: number
  color?: string
  max?: number
  /** The AS series has a blue power lamp. */
  power?: Lamp[2]
  /** The names stand left of the lamps, as on the ES and EC lines. */
  before?: boolean
}

/** Status lamps in a column, each in its own small black window. */
const lampColumn = (x: number, y: number, pitch: number, names: string[], on: Lamps, s: LampStyle = {}) =>
  names
    .map((text, i) => {
      const { size = 1.9, color = PRINT, max, before } = s
      const [name, lit, lens] = lamp(text, on)
      const cy = y + i * pitch
      return (
        box(x - 1.5, cy - 1, 3, 2, { fill: PIT, r: 0.3 }) +
        led(x, cy, lit, s.power && name === 'POWER' ? s.power : lens, { w: 2.2, h: 1.2, name }) +
        label(before ? x - 2.6 : x + 2.4, cy + size * 0.36, name, {
          size,
          color,
          max,
          anchor: before ? 'end' : 'start',
        })
      )
    })
    .join('')

/** RUN/STOP switch. It stands in the middle as long as the mode is not known. */
function modeSwitch(
  x: number,
  y: number,
  on: Lamps,
  s: { w?: number; h?: number; fill?: string; color?: string; size?: number; text?: boolean } = {},
) {
  const { w = 3.8, h = 8.6, fill = RED, color = PRINT, size = 1.8, text = true } = s
  const across = w > h
  const at = on.run ? 0 : on.stop ? 1 : 0.5
  const knob = Math.max(w, h) * 0.4
  const travel = Math.max(w, h) - knob - 0.8
  const word = (cx: number, cy: number, name: string) =>
    text ? label(cx, cy, name, { size, color, anchor: 'middle' }) : ''
  return (
    part(
      'switch',
      box(x, y, w, h, { fill: PIT, r: 0.5, stroke: '#7D868C', sw: 0.2 }) +
        (across
          ? // Lying switches of the ES line carry STOP on the left.
            box(x + 0.4 + (1 - at) * travel, y + 0.4, knob, h - 0.8, { fill, r: 0.3 })
          : box(x + 0.4, y + 0.4 + at * travel, w - 0.8, knob, { fill, r: 0.3 }) +
            box(x + 0.4, y + 0.4 + at * travel + knob * 0.42, w - 0.8, 0.4, { fill: '#000000', opacity: 0.3 })),
    ) +
    (across
      ? word(x + 0.2, y - 0.9, 'STOP') + word(x + w - 0.2, y - 0.9, 'RUN')
      : word(x + w / 2, y - 0.8, 'RUN') + word(x + w / 2, y + h + size * 0.72 + 0.8, 'STOP'))
  )
}

/** Black square around the COM1 socket of the slim series. */
const SOCKET = '#1B1E20'

/** Round 8-pin COM1 socket with its key on top. */
const comSocket = (cx: number, cy: number, s: { r?: number; frame?: string } = {}) => {
  const { r = 5.2, frame } = s
  const pins = [
    [-0.5, -0.18],
    [0.5, -0.18],
    [-0.58, 0.2],
    [0, 0.12],
    [0.58, 0.2],
    [-0.32, 0.54],
    [0, 0.6],
    [0.32, 0.54],
  ] as const
  return (
    (frame
      ? box(cx - r - 1.1, cy - r - 1.1, 2 * r + 2.2, 2 * r + 2.2, { fill: frame, r: 0.6, stroke: '#0B0F12', sw: 0.25 })
      : '') +
    // The sheets do not number the pins, so they are not told apart.
    part(
      'serial',
      disc(cx, cy, r, { fill: '#1A1D1F', stroke: '#000000', sw: 0.2 }) +
        disc(cx, cy, r * 0.84, { fill: '#26292C', stroke: '#8D959A', sw: r * 0.09 }) +
        box(cx - r * 0.18, cy - r * 0.86, r * 0.36, r * 0.34, { fill: '#8D959A' }) +
        pins
          .map(([x, y]) => disc(cx + x * r, cy + y * r, r * 0.09, { fill: '#050606', stroke: '#C9B26A', sw: 0.12 }))
          .join(''),
    )
  )
}

/** Brass trimmer in a round hole under a grey arc, with its number. */
const trimmer = (cx: number, cy: number, name: string, side: 'left' | 'below') =>
  path(`M${cx - 3} ${cy + 1}A3.2 3.2 0 1 1 ${cx + 3} ${cy + 1}`, { stroke: '#7C858B', sw: 0.9 }) +
  part(
    'switch',
    disc(cx, cy, 2.3, { fill: '#1E4A4C', stroke: '#0B0F12', sw: 0.2 }) +
      disc(cx, cy, 1.6, { fill: '#C9A24A', stroke: '#5E4614', sw: 0.2 }) +
      box(cx - 1.2, cy - 0.2, 2.4, 0.4, { fill: '#5E4614' }) +
      box(cx - 0.2, cy - 1.2, 0.4, 2.4, { fill: '#5E4614' }),
  ) +
  label(side === 'left' ? cx - 5.4 : cx, side === 'left' ? cy + 0.7 : cy + 4.8, name, {
    size: 1.8,
    color: PRINT,
    anchor: 'middle',
  })

/** Output type of the model: R relay, T transistor, S PNP or triac. */
const letterTag = (
  x: number,
  y: number,
  text: string,
  s: { fill?: string; color?: string; w?: number; h?: number } = {},
) => {
  const { fill = '#2B2F33', color = '#FFFFFF', w = 4.4, h = 4.6 } = s
  return (
    box(x, y, w, h, { fill, r: 0.4, stroke: '#0B0F12', sw: 0.2 }) +
    label(x + w / 2, y + h * 0.74, text, { size: h * 0.65, color, anchor: 'middle', weight: 700, max: w - 1 })
  )
}

const points = (m: Model) => m.name.match(/\d+/)?.[0] ?? ''
const octal = (letter: string, count: number) => Array.from({ length: count }, (_, i) => letter + i.toString(8))
/** The DVP counts in octal: X10 comes after X7. */
const terminalOf = (name: string): Terminal => [/^[XI]/.test(name) ? 'in' : 'out', Number.parseInt(name.slice(1), 8)]
const chunk = <T>(list: T[], size: number) =>
  Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size))

/** Terminal names from a printed row; X0-17 stands for all points from X0 to X17. */
const terms = (row: string) =>
  row.split(' ').flatMap((name) => {
    const [, letter, from, to] = name.match(/^([XY])(\d+)-(\d+)$/) ?? []
    return letter ? octal(letter, Number.parseInt(to!, 8) + 1).slice(Number.parseInt(from!, 8)) : [name]
  })

const inputNames = (count: number) => chunk(octal('X', count), 8).flatMap((x) => ['S/S', ...x])

/** Relay outputs of the DVP-S stand in threes with one common. */
const relayNames = (count: number) =>
  chunk(octal('Y', count), 3).flatMap((x, i) => [...(i % 2 ? ['•'] : []), `C${i}`, ...x])

/** What the instruction sheets print for the other outputs; a dot is a pole without a function. */
const SLIM_OUTPUTS: Record<string, string> = {
  '14SS2T': 'UP ZP • Y0-5',
  '12SS2S': 'UP ZP • DA PWM Y0-3',
  '12SA2R': 'C0 Y0-3 • SG COM3+ COM3-',
  '12SA2T': 'Y0-3 UP ZP SG COM3+ COM3-',
  '12SER': 'C0 Y0-3 • SG COM3+ COM3-',
  '12SET': 'Y0-3 UP ZP SG COM3+ COM3-',
  '20SX2T': 'UP ZP Y0-5 •',
  '20SX2S': 'UP ZP Y0-5 •',
  '20SX3T': '• C0 Y0-5 •',
  '20SX3S': 'UP0 ZP0 Y0-5 •',
  '28SV2T': 'C0 Y0 Y1 C1 Y2 Y3 C2 Y4 Y5 C3 Y6 Y7 • C4 Y10-13',
  '24SV2T': 'C0 Y0 Y1 C1 Y2 Y3 C2 Y4 Y5 C3 Y6 Y7 • C4 Y10-13',
  '28SV2S': 'UP0 ZP0 Y0-7 • • UP1 ZP1 Y10-13',
  '28SV3T': 'C0 Y0 Y1 C0 Y2 Y3 C1 Y4 Y5 C1 Y6 Y7 • C2 Y10-13',
  '28SV3S': 'UP0 ZP0 Y0-7 • • UP1 ZP1 Y10-13',
  '28SE2T': 'C0 Y0 Y1 C0 Y2 Y3 C1 Y4 Y5 C1 Y6 Y7 • C2 Y10-13',
  '28SE2S': 'UP0 ZP0 Y0-7 • • UP1 ZP1 Y10-13',
}

const analogInputs = (count: number) => Array.from({ length: count }, (_, i) => [`V${i}+`, `I${i}+`, `VI${i}-`]).flat()
const analogOutputs = (count: number) => [...Array.from({ length: count }, (_, i) => [`VO${i}`, `IO${i}`]).flat(), 'AG']

// ---------------------------------------------------------------- DVP-S, slim

/** Distance of two poles, and of two lamps, on every slim body. */
const ROW = 3.5

/** White words on a dark field, as the slim series prints IN and OUT. */
const darkTag = (cx: number, cy: number, text: string) =>
  box(cx - text.length * 0.72 - 0.4, cy - 1.05, text.length * 1.44 + 0.8, 2.1, { fill: '#454D52', r: 0.2 }) +
  label(cx, cy + 0.6, text, { size: 1.7, color: '#FFFFFF', anchor: 'middle', weight: 600 })

const bracket = (x: number, from: number, to: number) =>
  path(`M${x + 1} ${from}H${x}V${to}H${x + 1}`, { stroke: PRINT, sw: 0.2 })

const pointLamp = (cx: number, cy: number, io: Terminal) => led(cx, cy, false, 'red', { w: 1.3, h: 1, off: POINT, io })

/** A hole for a lamp that the type does not use. */
const emptyHole = (cx: number, cy: number) =>
  box(cx - 0.65, cy - 0.5, 1.3, 1, { fill: POINT, r: 0.3, stroke: '#000000', sw: 0.15 })

interface PlugStyle {
  /** Width of the plug. */
  w?: number
  gap?: number
  /** The wires enter near this edge of the plug, the screws are at the other one. */
  open?: 'left' | 'right'
  /** The names stand on a label of the plug and not beside it. */
  tagged?: boolean
  /** Lamps of the points in one line beside the plugs. */
  dots?: number
  /** The names of the points stand below these lamps too. */
  twice?: boolean
  /** A port on some of the poles, counted over all plugs. */
  port?: { name: string; poles: number[] }
}

/** Green pluggable screw terminals, one plug per list of names. */
function plugColumn(x: number, y: number, plugs: string[][], s: PlugStyle = {}) {
  const { w = 11, gap = 2.9, open = 'right', tagged = false, dots, twice, port } = s
  const wire = open === 'right' ? x + w - 5 : x + 1.2
  const screw = open === 'right' ? x + 0.9 : x + w - 0.9
  const middle: number[] = []
  let top = y
  return (
    plugs
      .map((names) => {
        const at = top
        const length = names.length * ROW
        top += length + gap
        const heights = names.map((_, i) => at + (i + 0.5) * ROW)
        middle.push(...heights)
        return (
          box(x + 0.4, at + 0.6, w, length, { fill: '#000000', r: 0.3, opacity: 0.2 }) +
          part(
            'terminals',
            box(x, at, w, length, { fill: MINT, r: 0.3, stroke: '#2E5B35', sw: 0.25 }) +
              box(open === 'right' ? x : x + w - 1.8, at, 1.8, length, { fill: '#2E5B35', opacity: 0.25 }) +
              box(open === 'right' ? x + w - 5.6 : x + 5.4, at, 0.3, length, { fill: '#2E5B35', opacity: 0.45 }) +
              (tagged ? box(x + 1.5, at + 0.3, 3.9, length - 0.6, { fill: '#F4F5F3' }) : '') +
              heights
                .map((cy, i) =>
                  contact(
                    i,
                    box(wire, cy - 1.25, 3.8, 2.5, { fill: '#1F3B25', r: 0.2, stroke: '#4E9A5C', sw: 0.25 }) +
                      disc(screw, cy, 0.6, { fill: '#8D9A92', stroke: '#2E5B35', sw: 0.2 }),
                  ),
                )
                .join(''),
          ) +
          names
            .map(
              (name, i) =>
                label(tagged ? x + 3.45 : x - 0.8, heights[i]! + 0.65, name, {
                  size: 1.8,
                  color: PRINT,
                  anchor: tagged ? 'middle' : 'end',
                }) +
                (dots && /^[XY]/.test(name)
                  ? pointLamp(dots, heights[i]!, terminalOf(name)) +
                    (twice ? label(dots - 0.8, heights[i]! + 2.2, name, { size: 1.5, color: PRINT }) : '')
                  : '') +
                // Every common stands with its outputs in one bracket.
                (!tagged && /^C\d$/.test(name)
                  ? bracket(
                      x - 5.3,
                      heights[i]!,
                      heights[i]! +
                        (names.slice(i + 1).findIndex((n) => !n.startsWith('Y')) + 1 || names.length - i) * ROW -
                        ROW,
                    )
                  : ''),
            )
            .join('')
        )
      })
      .join('') +
    (port
      ? portPoles(
          port.name,
          port.poles.map((i) => [x + 0.3, middle[i]! - ROW * 0.46, w - 0.6, ROW * 0.92]),
        )
      : '')
  )
}

/** A port whose wires go to some poles of a longer strip; it lies over them, so it can be pointed at by itself. */
const portPoles = (name: string, areas: [x: number, y: number, w: number, h: number][]) =>
  part('terminals', areas.map(([x, y, w, h], i) => contact(i, box(x, y, w, h))).join(''), name)

/**
 * Lamps of the points on the bare front: two columns for the inputs, two for the outputs, the octal number beside each.
 * The 20 point types have the same holes, but only the lamps with a number are in use.
 */
function pointMatrix(xs: [number, number, number, number], y: number, di: number, dq: number) {
  const column = (x: number, side: 'in' | 'out', from: number, holes: number, count: number) =>
    each(holes, (i) => {
      const cy = y + i * ROW
      return i < count - from
        ? pointLamp(x, cy, [side, from + i]) +
            label(x + 1.1, cy + 0.65, (from + i).toString(8), { size: 1.8, color: PRINT })
        : di === 8
          ? emptyHole(x, cy)
          : ''
    })
  return (
    darkTag(xs[0] + 1.2, y - 2.7, 'IN') +
    darkTag(xs[2] + 1.6, y - 2.7, 'OUT') +
    column(xs[0], 'in', 0, 8, di) +
    column(xs[1], 'in', 8, 8, di) +
    column(xs[2], 'out', 0, 8, dq) +
    column(xs[3], 'out', 8, 4, dq)
  )
}

const slimBody = (w: number, h: number) =>
  railClip(w * 0.62, -1.6, 7) +
  railClip(w * 0.62, h - 0.6, 7) +
  housing(0, 0, w, h, CREAM, 1.8) +
  box(0.9, 2, 0.35, h - 4, { fill: '#000000', opacity: 0.1 }) +
  box(w - 1.6, 2, 0.35, h - 4, { fill: '#000000', opacity: 0.1 })

/** Fine edge between the front and the slanted strip with the point lamps. */
const parting = (x: number, h: number) => line(x, 1, x, h - 1, '#000000', 0.3, 0.22)

const upright = (x: number, y: number, text: string, size = 3) => label(x, y, text, { size, color: PRINT, rotate: -90 })

const slimTag = (x: number, y: number, letter: string) => letterTag(x, y, letter, { w: 3.2, h: 3 })
/** Only the narrow bodies write a dash behind DVP. */
const slimName = (m: Model, series: string) => `DVP${points(m)}${series}`
/** Plugs have nine poles. */
const plugNames = (m: Model, series: string, letter: string) => {
  const outputs = SLIM_OUTPUTS[`${points(m)}${series}${letter}`]
  return {
    inputs: chunk(inputNames(m.digital_inputs ?? 8), 9),
    outputs: chunk(outputs ? terms(outputs) : relayNames(m.digital_outputs ?? 6), 9),
  }
}

/** The 46 mm bodies: a terminal column for each side and all lamps at the edges, with the name below each lamp. */
function slimDouble(s: Scene, series: string, leds: string[], inputs: string[][]) {
  const { w, h, model, lamps, param } = s
  const letter = param('output_letter', 'R')
  const small = { size: 1.5, color: PRINT }
  const row = (x: number, y: number, side: 'in' | 'out', from: number, to: number) =>
    each(to - from, (i) => {
      const name = (side === 'in' ? 'X' : 'Y') + (from + i).toString(8)
      return pointLamp(x, y + i * ROW, [side, from + i]) + label(x - 0.8, y + i * ROW + 2.2, name, small)
    })
  return (
    slimBody(w, h) +
    label(2, 3.3, slimName(model, series), { size: 2.3, color: PRINT }) +
    leds
      .map((text, i) => {
        const [name, lit, lens] = lamp(text, lamps)
        const cy = 5 + i * ROW
        return (
          led(3.9, cy, lit, lens, { w: 2, h: 1.1, off: PIT, name }) +
          label(2.1, cy + 2.2, name === 'POWER' ? 'PWR' : name, small)
        )
      })
      .join('') +
    row(3.5, 24.9, 'in', 0, 8) +
    row(3.5, 58.2, 'in', 8, model.digital_inputs ?? 16) +
    row(42.9, 20.3, 'out', 0, 6) +
    row(42.9, 47.2, 'out', 6, 12) +
    plugColumn(12.1, 4, inputs, { open: 'left' }) +
    plugColumn(30.6, 4, plugNames(model, series, letter).outputs) +
    modeSwitch(34.2, 76, lamps, { h: 8.2, size: 1.6 }) +
    slimTag(w - 4.2, h - 3.7, letter)
  )
}

/** SS2 and SA2 with 28 points. The sheet shows no trimmers on them. */
const slim28 = (s: Scene, series: string) =>
  slimDouble(s, series, ['POWER', 'RUN', 'ERROR', 'COM1', 'COM2'], plugNames(s.model, series, 'R').inputs) +
  comSocket(21.8, 79.5, { frame: SOCKET }) +
  label(21.8, 88.6, 'COM1', { size: 1.6, color: PRINT, anchor: 'middle' })

/** The last three poles of the small SA2 and SE are the second RS-485 port. */
const COM3 = { name: 'COM3', poles: [15, 16, 17] }

/** The 37.4 mm bodies of the SA2 and the SE. */
function slimSingle(s: Scene, series: string, columns: string[][]) {
  const { w, h, model, lamps, param } = s
  // The sheets show the strip of lamps of the relay types only.
  const relay = columns[1]?.[0] === 'C0'
  return (
    slimBody(w, h) +
    parting(30.7, h) +
    lampColumn(3.4, 5.4, ROW, ['POWER', 'RUN', 'ERROR', 'COM1'], lamps, { size: 1.8 }) +
    modeSwitch(6.8, 25.5, lamps, { h: 8 }) +
    plugColumn(23.3, 4.6, columns, { w: 7.3, dots: 35.8, twice: series === 'SE', port: COM3 }) +
    bracket(18, 5.6, 34.4) +
    darkTag(17, 20.4, 'IN') +
    darkTag(17, 47.8, 'OUT') +
    (series === 'SE' ? darkTag(34.3, 6.35, 'IN') + (relay ? darkTag(34.3, 40.75, 'OUT') : '') : '') +
    (relay ? each(2, (i) => emptyHole(35.8, 58.25 + i * ROW)) : '') +
    // Their names stand upright below them.
    ['COM2', 'COM3']
      .map((name, i) => {
        const cy = 65.25 + i * ROW
        return (
          led(35.8, cy, false, 'orange', { w: 1.3, h: 1, off: POINT, name }) +
          label(34.1 + i * 2, 76, name, { size: 1.6, color: PRINT, rotate: -90 })
        )
      })
      .join('') +
    slimTag(0.9, h - 3.7, param('output_letter', 'R')) +
    label(6.4 - (series === 'SE' ? 1 : 0), series === 'SE' ? 67 : 63.5, `DVP-${points(model)}${series}`, {
      size: 3.4,
      color: PRINT,
      rotate: -90,
    })
  )
}

const ss2: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (param('terminal_columns', 1) > 1) return slim28(s, 'SS2')
  const letter = param('output_letter', 'R')
  const { inputs, outputs } = plugNames(model, 'SS2', letter)
  return (
    slimBody(w, h) +
    parting(18.4, h) +
    lampColumn(2.2, 5.4, ROW, ['POWER', 'RUN', 'ERROR'], lamps, { size: 1.5 }) +
    modeSwitch(2.5, 26.8, lamps, { w: 3.4, h: 8.4, fill: '#E8E8E2' }) +
    upright(6.2, 67.5, `DVP-${points(model)}SS2`, 3.8) +
    plugColumn(11, 4.9, [...inputs, ...outputs], { tagged: true, dots: 23.7 }) +
    comSocket(11.9, 79.5, { frame: SOCKET }) +
    slimTag(w - 3.9, h - 3.9, letter)
  )
}

const sa2: Template = (s) => {
  if (s.param('terminal_columns', 1) > 1) return slim28(s, 'SA2')
  const { inputs, outputs } = plugNames(s.model, 'SA2', s.param('output_letter', 'R'))
  return (
    slimSingle(s, 'SA2', [...inputs, ...outputs]) +
    each(s.param('potentiometers', 2), (i) => trimmer(10.6, 72.7 + i * 9.8, `${i}`, 'left')) +
    comSocket(24, 79.6, { frame: SOCKET }) +
    label(24, 88.7, 'COM1', { size: 1.6, color: PRINT, anchor: 'middle' })
  )
}

const se: Template = (s) => {
  const { model, lamps, param } = s
  // RS-485 and the supply are on the lower side.
  if (param('terminal_columns', 1) > 1) {
    const single = inputNames(8).concat(octal('X', model.digital_inputs ?? 14).slice(8))
    return (
      slimDouble(s, 'SE', ['POWER', 'RUN', 'ERROR', 'USB', 'COM2'], [single]) +
      usb(15.5, 59.6, 'mini', true) +
      label(14.4, 65.6, 'USB', { size: 1.6, color: PRINT, rotate: -90 }) +
      sideJack(15.3, 69.6, 13.9, 17, lamps.link, 'right') +
      label(14.4, 81, 'Ethernet', { size: 1.7, color: PRINT, rotate: -90 })
    )
  }
  const { inputs, outputs } = plugNames(model, 'SE', param('output_letter', 'R'))
  const words = { size: 1.6, color: PRINT, anchor: 'end' } as const
  return (
    // The Ethernet socket leaves no room beside the last two poles.
    slimSingle(
      s,
      'SE',
      [...inputs, ...outputs].map((names) => names.map((n) => (n.startsWith('COM3') ? '' : n))),
    ) +
    label(19.6, 64.4, 'COM3+', words) +
    path('M20 63.8H21.4V65.2H22.8', { stroke: PRINT, sw: 0.2 }) +
    label(19.6, 66.8, 'COM3-', words) +
    path('M20 66.2H20.7V68.7H22.8', { stroke: PRINT, sw: 0.2 }) +
    usb(6.4, 38, 'mini', true) +
    label(8.4, 48.2, 'COM1', { size: 1.6, color: PRINT, anchor: 'middle' }) +
    sideJack(6, 68, 14, 17, lamps.link, 'right') +
    label(13, 87.2, 'Ethernet', { size: 1.7, color: PRINT, anchor: 'middle' })
  )
}

/** The analog column of SX2 and SX3: four inputs, then two outputs. */
const analogPlugs = chunk([...analogInputs(4), 'FE', ...analogOutputs(2)], 9)
const analogGroups = (x: number, y: number, gap: number) => {
  const at = (i: number) => y + (i + 0.5) * ROW + (i > 8 ? gap : 0)
  return (
    bracket(x - 5.8, at(0), at(11)) +
    darkTag(x - 7.4, at(6), 'A/D') +
    bracket(x - 5.8, at(13), at(17)) +
    darkTag(x - 7.4, at(15), 'D/A')
  )
}

/** SX2 and SV2 share the 70 mm body; the SV2 has no USB and no analog column. */
function slim70(s: Scene, o: { series: string; leds: string[]; columns: string[][][] }) {
  const { w, h, model, lamps, param } = s
  const sx = o.series === 'SX2'
  const left = sx ? 35.6 : 31.3
  return (
    slimBody(w, h) +
    label(3.4, 3.9, slimName(model, o.series), { size: 2.8, color: PRINT, weight: 600 }) +
    lampColumn(5.2, 6.4, 3.4, o.leds.slice(0, 4), lamps) +
    lampColumn(5.2, 21.2, 3.4, o.leds.slice(4), lamps) +
    pointMatrix([4.4, 9, 16.6, 21.2], 33.5, model.digital_inputs ?? 8, model.digital_outputs ?? 6) +
    (portCount(model, 'usb_mini')
      ? usb(7.6, 64.6, 'mini', true) + label(6.8, 70.4, 'USB', { size: 1.7, color: PRINT, rotate: -90 })
      : '') +
    modeSwitch(15.7, 65, lamps, { h: 8 }) +
    each(2, (i) => trimmer(9.8 + i * 8, 80.6, `${i}`, 'below')) +
    comSocket(sx ? 36.3 : 32, 79.5, { frame: SOCKET }) +
    (sx ? analogGroups(left, 4.6, 2.9) : darkTag(left - 2.4, 3.2, 'IN')) +
    plugColumn(left, 4.6, o.columns[0]!) +
    darkTag(53.8, 3.2, sx ? 'IN' : 'OUT') +
    (sx ? darkTag(53.8, 37.7, 'OUT') : '') +
    plugColumn(56.2, 4.6, o.columns[1]!) +
    slimTag(3.6, h - 3.9, param('output_letter', 'R'))
  )
}

const sx2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, 'SX2', s.param('output_letter', 'R'))
  return slim70(s, {
    series: 'SX2',
    leds: ['POWER', 'RUN', 'ERROR', 'USB', 'RS-232', 'RS-485'],
    columns: [analogPlugs, [...inputs, ...outputs]],
  })
}

const sv2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, 'SV2', s.param('output_letter', 'R'))
  const analog = s.param('analog_inputs', 0)
  return slim70(s, {
    series: 'SV2',
    leds: ['POWER', 'RUN', 'ERROR', 'BAT.LOW', 'RS-232', 'RS-485'],
    columns: [analog ? [inputs[0]!, ['X10', 'X11', '•', ...analogInputs(analog)]] : inputs, outputs],
  })
}

/** SV3, SX3 and SE2: the 80 mm body with Ethernet. */
function slim80(s: Scene, series: string, columns: string[][][]) {
  const { w, h, model, lamps, param } = s
  const analog = param('analog', false)
  const words = { size: 1.7, color: PRINT }
  return (
    slimBody(w, h) +
    label(4.8, 3.5, slimName(model, series), { size: 2.8, color: PRINT }) +
    lampColumn(6.1, 5.8, 3.4, ['POWER', 'RUN', 'ERROR', 'USB', 'COM1', 'COM2'], lamps) +
    pointMatrix([16, 20.7, 26.6, 31.2], 33.2, model.digital_inputs ?? 16, model.digital_outputs ?? 12) +
    led(31.2, 47.2, false, 'orange', { w: 1.3, h: 1, off: POINT, name: 'CAN' }) +
    line(31.2, 48, 31.2, 48.9, PRINT, 0.2) +
    label(32.2, 50.8, 'CAN', { ...words, anchor: 'middle' }) +
    (portCount(model, 'ethernet') > 1
      ? modeSwitch(7, 33.1, lamps, { h: 8 }) +
        label(8.8, 48.8, 'USB', { ...words, anchor: 'middle' }) +
        usb(6.8, 50.2, 'mini', true) +
        label(19.5, 65.2, 'Ethernet', { ...words, anchor: 'middle' }) +
        box(6.3, 66.2, 26.4, 17.3, { fill: '#B9C0C5', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
        sideJack(6.6, 66.6, 12.8, 16.5, lamps.link, 'left') +
        sideJack(19.6, 66.6, 12.8, 16.5, lamps.link, 'right')
      : modeSwitch(6.9, 28, lamps, { h: 8 }) +
        cardSlot(6.1, 40.2, { w: 14.4, h: 3, vertical: true }) +
        label(11.4, 51.6, 'MICRO SD', { ...words, rotate: -90 }) +
        usb(6.4, 58.2, 'mini', true) +
        label(13.4, 64, 'USB', { ...words, rotate: -90 }) +
        sideJack(6.2, 69.5, 14.4, 17.3, lamps.link, 'right') +
        label(23, 81.4, 'Ethernet', { ...words, rotate: -90 })) +
    (analog ? analogGroups(40.9, 4.5, 4) : darkTag(38.2, 3.1, 'IN')) +
    plugColumn(40.9, 4.5, columns[0]!, { gap: 4 }) +
    darkTag(63.4, 3.1, analog ? 'IN' : 'OUT') +
    (analog ? darkTag(63.4, 38.4, 'OUT') : '') +
    plugColumn(65.9, 4.5, columns[1]!, { gap: 4 }) +
    slimTag(w - 5, h - 5.4, param('output_letter', 'R'))
  )
}

const sv3: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, 'SV3', s.param('output_letter', 'R'))
  return slim80(s, 'SV3', [inputs, outputs])
}

const se2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, 'SE2', s.param('output_letter', 'R'))
  return slim80(s, 'SE2', [inputs, outputs])
}

const sx3: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, 'SX3', s.param('output_letter', 'R'))
  return slim80(s, 'SX3', [analogPlugs, [...inputs, ...outputs]])
}

// ------------------------------------------------------- DVP-E, compact bricks

/** Distance of two point lamps of the ES and EC lines, and the last lamp of a line. */
function pointGrid(x: number, room: number, di: number, dq: number) {
  const last = (Math.ceil(Math.max(di, dq, 8) / 16) - 1) * 8.8 + 7
  const step = Math.min(room / last, 2.9)
  return { step, end: x + last * step }
}

/**
 * Lamps of the points from the first lamp at `x`, `y`: two lines for the inputs and two for the outputs, the octal
 * number above every lamp; 20 stands right of 0. `jump` is the way from the first input line to the first output line.
 */
function pointRows(
  x: number,
  y: number,
  room: number,
  di: number,
  dq: number,
  s: { pitch: number; jump: number; tags?: boolean },
) {
  const { step } = pointGrid(x, room, di, dq)
  const size = Math.min(1.5, step * 0.74)
  const block = (count: number, top: number, side: 'in' | 'out') => {
    const word = side.toUpperCase()
    const wide = word.length * 1.25 + 0.9
    return (
      (s.tags
        ? box(x - 1.5 - wide, top - 2.8, wide, 2, { fill: '#D9DCDD', r: 0.2 }) +
          label(x - 1.5 - wide / 2, top - 1.2, word, { size: 1.7, color: PIT, anchor: 'middle', weight: 600 })
        : label(x - 0.7, top - 4.3, word, { size: 2, color: INK, weight: 700 })) +
      each(count, (i) => {
        const k = Math.floor(i / 8)
        const cx = x + (Math.floor(k / 2) * 8.8 + (i % 8)) * step
        const cy = top + (k % 2) * s.pitch
        return (
          label(cx, cy - 1.3, i.toString(8), { size, color: INK, anchor: 'middle' }) +
          led(cx, cy, false, 'red', { w: Math.min(step * 0.6, 1.5), h: 1.1, off: POINT, io: [side, i] })
        )
      })
    )
  }
  return block(di, y, 'in') + block(dq, y + s.jump, 'out')
}

/** Cuts or fills a list of terminal names to the poles of a strip. */
const fill = (names: string[], count: number) => Array.from({ length: count }, (_, i) => names[i] ?? '•')

/** Relay groups of four as on the bricks. */
const brickOutputs = (count: number) => chunk(octal('Y', count), 4).flatMap((y, i) => [`C${i}`, ...y])

interface Strip {
  x: number
  names: string[]
  color?: string
  /** Poles that are numbered on the body but have no block. */
  empty?: boolean
  /** Drawn after all others: not every model has it, and the other blocks shall keep their number. */
  last?: boolean
}
interface StripPort {
  name: string
  /** Poles counted over all strips of the row, in the order of the wires. */
  poles: number[]
  up?: boolean
}
interface Brick {
  top: Strip[]
  bottom: Strip[]
  ports?: StripPort[]
}

const POLE = 5
/** Charcoal ES body: pale removable strips outside, the numbers and names of the poles on the sloped shoulders. */
function esBody(w: number, h: number, o: Brick) {
  const shoulder = 24.6
  const high = 9
  const edge = (up: boolean) => (up ? 0.8 : h - 0.8 - high)
  const poles = (up: boolean) =>
    (up ? o.top : o.bottom).flatMap((s) => s.names.map((name, i) => ({ name, x: s.x + i * POLE })))
  const blocks = (up: boolean, last: boolean) =>
    (up ? o.top : o.bottom)
      .filter((s) => !s.empty && !!s.last === last)
      .map((s) => terminals(s.x, edge(up), s.names.length, { pitch: POLE, height: high, color: s.color ?? '#C9CBCC' }))
      .join('')
  const row = (up: boolean) => {
    const from = (mm: number) => (up ? mm : h - mm)
    return (
      blocks(up, false) +
      poles(up)
        .map(
          ({ name, x }, i) =>
            disc(x + POLE / 2, from(13), 2, { fill: '#212326', stroke: '#4C5055', sw: 0.2 }) +
            label(x + POLE / 2, from(13) + 0.7, String(i + 1), { size: 1.9, color: '#8F969B', anchor: 'middle' }) +
            label(x + POLE / 2, from(19.4) + 0.7, name, {
              size: name.length > 3 || name === 'GND' ? 1.6 : 1.9,
              color: INK,
              anchor: 'middle',
              max: 4.7,
            }),
        )
        .join('')
    )
  }
  const port = ({ name, poles: own, up = false }: StripPort) => {
    const cells = own.map((i) => poles(up)[i]!.x)
    const [x, y] = [(cells[0]! + cells[1]! + POLE) / 2, up ? 21.4 : h - 23.6]
    return (
      line(cells[0]! + 0.8, y + 1, cells[1]! + POLE - 0.8, y + 1, INK, 0.25) +
      box(x - 2.9, y, 5.8, 2, { fill: '#D9DCDD', r: 0.3 }) +
      label(x, y + 1.6, name, { size: 1.7, color: PIT, anchor: 'middle', weight: 600 }) +
      portPoles(
        name,
        cells.map((left) => [left + 0.2, edge(up) + 0.2, POLE - 0.4, high - 0.4]),
      )
    )
  }
  return (
    housing(0, 0, w, h, CHAR, 1.6) +
    box(0.5, 10.2, w - 1, shoulder - 10.2, { fill: '#2D2F32' }) +
    box(0.5, h - shoulder, w - 1, shoulder - 10.2, { fill: '#2D2F32' }) +
    seam(0.5, shoulder, w - 0.5, shoulder) +
    seam(0.5, h - shoulder, w - 0.5, h - shoulder) +
    screw(5.2, 13, 2.2) +
    screw(w - 5.6, h - 13, 2.2) +
    row(true) +
    row(false) +
    (o.ports ?? []).map(port).join('') +
    blocks(true, true)
  )
}

/** Raised part of the upper shoulder; its network sockets open upwards. */
const topJacks = (x: number, w: number, slots: number[], names: [x: number, text: string][]) =>
  cover(x, 0.4, w, 14.6, '#424449', 0.8) +
  slots.map((cx) => box(cx - 7.6, 0.4, 15.2, 1.7, { fill: '#0C0E0F', stroke: '#5B6166', sw: 0.2 })).join('') +
  names.map(([cx, text]) => label(cx, 20.1, text, { size: 1.9, color: INK, anchor: 'middle' })).join('')

/** Lying RUN/STOP switch in its oval pit; STOP is at the left. */
const ovalSwitch = (cx: number, cy: number, on: Lamps, k = 1) =>
  box(cx - 7.2 * k, cy - 4.6 * k, 14.4 * k, 9.2 * k, { fill: '#25272A', r: 4.6 * k, stroke: '#5B6166', sw: 0.3 }) +
  modeSwitch(cx - 5 * k, cy - 2.25 * k, on, { w: 10 * k, h: 4.5 * k, fill: '#8C949A', text: false })

const runStop = (cx: number, cy: number, on: Lamps) =>
  ovalSwitch(cx, cy, on) +
  label(cx - 8, cy + 0.7, 'STOP', { size: 1.8, color: INK, anchor: 'end' }) +
  label(cx + 8, cy + 0.7, 'RUN', { size: 1.8, color: INK })

/** Glossy black panel whose right edge is an arc, with a ridge along it. */
const gloss = (x: number, y: number, w: number, h: number, stripe = '') => {
  const end = x + w - 5
  const arc = `A41 41 0 0 1 ${end} ${y + h}`
  return (
    path(`M${end - 1} ${y - 1.6}A43 43 0 0 1 ${end - 1} ${y + h + 1.6}L${end} ${y + h}A41 41 0 0 0 ${end} ${y}Z`, {
      fill: '#4A4D52',
      stroke: '#000000',
      sw: 0.25,
    }) +
    path(`M${x} ${y}H${end}${arc}H${x}Z`, { fill: '#15171A', stroke: '#000000', sw: 0.3 }) +
    path(`M${x + 0.4} ${y + 0.4}H${x + w * 0.42}L${x + w * 0.34} ${y + h - 0.4}H${x + 0.4}Z`, {
      fill: '#FFFFFF',
      opacity: 0.05,
    }) +
    (stripe ? path(`M${x} ${y}H${end}L${end + 1.1} ${y + 2.4}H${x}Z`, { fill: stripe }) : '')
  )
}

interface EsPanel {
  /** Left edge of the panel, and of the name on it. */
  x: number
  text: number
  name: string
  /** Lines in the small frame below the name. */
  size: string[]
  leds: string[]
  /** Network lamps right of the lamps of the points. */
  beside?: 'can' | 'link'
  tag: string
  stripe?: string
}

function esPanel(s: Scene, o: EsPanel) {
  const { w, h, model, lamps } = s
  const end = w - 8
  const room = end - o.text
  const y = 25.8
  const ph = h - 2 * y
  const nameW = Math.min(room * 0.34, 30)
  // The names of the lamps end before them; two thirds of the body are left of the lamps.
  const ledX = Math.max(w * 0.67, o.text + nameW + 10)
  const ledY = y + 7
  const rows: [x: number, room: number, di: number, dq: number] = [
    ledX + 6,
    end - ledX - (o.beside ? 17 : 10),
    model.digital_inputs ?? 0,
    model.digital_outputs ?? 0,
  ]
  const past = pointGrid(...rows).end
  const wide = Math.max(...o.size.map((t) => t.length)) * 1.25 + 2.4
  const frame = Math.min(nameW, wide)
  const beside = (cx: number, cy: number, text: string, print: string) => {
    const [name, lit, lens] = lamp(text, lamps)
    return (
      led(cx, cy, lit, lens, { w: 1.5, h: 1.1, off: POINT, name }) +
      label(cx, cy - 1.3, print, { size: 1.6, color: INK, anchor: 'middle' })
    )
  }
  return (
    gloss(o.x, y, end - o.x, ph, o.stripe) +
    label(o.text, y + 9.4, 'DELTA', { size: 2.8, color: '#C3C8CB', weight: 600, spacing: 0.4 }) +
    label(o.text, y + 26, o.name, { size: 2.9, color: '#FFFFFF', weight: 600, max: nameW }) +
    box(o.text, y + 27.4, frame, 1.2 + o.size.length * 2.8, { stroke: '#AEB4B8', sw: 0.3, r: 0.3 }) +
    o.size
      .map((t, i) => label(o.text + 1.1, y + 30 + i * 2.8, t, { size: 2.1, color: INK, max: frame - 2.2 }))
      .join('') +
    lampColumn(ledX, ledY, 24.6 / (o.leds.length - 1), o.leds, lamps, { color: INK, size: 1.8, max: 9, before: true }) +
    pointRows(rows[0], ledY + 5, rows[1], rows[2], rows[3], { pitch: 4.85, jump: 14.75 }) +
    (o.beside === 'can' ? beside(past + 4.7, ledY + 24.6, 'CAN', 'CAN') : '') +
    (o.beside === 'link'
      ? label(past + 6.4, ledY + 16.75, 'LINK/ACT', { size: 1.5, color: INK, anchor: 'middle' }) +
        beside(past + 4.9, ledY + 19.75, 'LINK/ACT E1', 'E1') +
        beside(past + 7.9, ledY + 19.75, 'LINK/ACT E2', 'E2')
      : '') +
    letterTag(w - 7.4, 59.8, o.tag, { fill: '#E3E5E6', color: PIT, w: 5.6 })
  )
}

/** Terminals of the ES2 and EX2 as the instruction sheets print them; both rows begin at the left. */
function es2Names(model: Model, variant: string) {
  const type = model.name.replace(/^DVP/, '')
  const serial = variant === 'can' ? 'CAN+ CAN- SG D+ D-' : 'D+ D- SG D+ D-'
  // Where the 24 V for sensors leave the device differs from size to size.
  const above = /^(16|32|80)ES/.test(type)
  const relay = type.includes('R')
  const mixed: Record<string, [string, string]> = {
    '20EX2': [
      'X0-7 FE V0+ I0+ VI0- V1+ I1+ VI1- V2+ I2+ VI2-',
      `${relay ? 'C0 Y0-3 C1 Y4 Y5' : 'UP ZP Y0-5'} FE V3+ I3+ VI3- VO0 IO0 AG VO1 IO1 AG`,
    ],
    '30EX2': [
      'X0-17 L0+ I0+ L0- AG L1+ I1+ L1- AG',
      `${relay ? 'C0 Y0-3 C1 Y4-11' : 'UP ZP Y0-11'} FE VO+ IO+ AG L2+ I2+ L2- AG`,
    ],
  }
  const points = mixed[type.slice(0, 5)]
  const earth = variant === 'ethernet' || type.startsWith('80') ? '⏚' : '⏚ NC'
  return {
    top: [
      ...terms(`L N ${earth} ${above ? '+24V 24G ' : ''}S/S`),
      ...(points ? terms(points[0]) : octal('X', model.digital_inputs ?? 16)),
    ],
    bottom: [
      ...terms(serial + (above ? '' : ' +24V 24G')),
      ...(points ? terms(points[1]) : brickOutputs(model.digital_outputs ?? 16)),
    ],
  }
}

const es2: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const variant = param<string>('variant', 'standard')
  const analog = param('analog_text', '')
  const letter = param('output_letter', 'R')
  const names = es2Names(model, variant)
  // The Ethernet version is wider at the left, for the card and the socket that opens upwards.
  const net = variant === 'ethernet'
  const cx = net ? 52.2 : 26.9
  return (
    esBody(w, h, {
      top: [{ x: net ? 40.6 : 9.2, names: names.top }],
      bottom: [{ x: 9.2, names: names.bottom }],
      ports: [
        // The CANopen port of the ES2-C is its COM3.
        { name: variant === 'can' ? 'COM3' : 'COM2', poles: [0, 1, 2] },
        variant === 'can' ? { name: 'COM2', poles: [3, 4] } : { name: 'COM3', poles: [3, 4, 2] },
      ],
    }) +
    (net
      ? topJacks(9, 29, [23.4], [[23.4, 'Ethernet']]) +
        cover(1, 25.8, 12, h - 51.6, '#424449', 0.8) +
        label(7, h / 2 + 0.8, 'Card', { size: 2.2, color: INK, anchor: 'middle' })
      : '') +
    esPanel(s, {
      x: net ? 38 : 13,
      text: cx + 13,
      name: `DVP${points(model)}${analog ? 'EX2' : 'ES2'}`,
      size: [`${model.digital_inputs}DI/${model.digital_outputs}DO`, ...(analog ? [analog] : [])],
      leds: ['POWER', 'RUN', 'ERROR', 'COM1', 'COM2', 'COM3'],
      tag: net ? `${letter}E` : letter,
    }) +
    runStop(cx, 35.3, lamps) +
    disc(cx, 50, 7.4, { fill: '#25272A', stroke: '#5B6166', sw: 0.3 }) +
    comSocket(cx, 50, { r: 5.6 }) +
    label(cx, 60.6, 'COM1', { size: 1.8, color: INK, anchor: 'middle' })
  )
}

/** Outputs in eights: a common for relays, a supply of their own for transistors. */
const eights = (count: number, relay: boolean) =>
  chunk(octal('Y', count), 8).flatMap((y, i) => [...(relay ? ['•', `C${i}`] : [`UP${i}`, `ZP${i}`]), ...y])

/** Terminals of ES3 and EX3 as the instruction sheets print them, without the four poles of the mains. */
function es3Names(model: Model): { top: string[]; bottom: string[]; can?: number } {
  const type = model.name.replace(/^DVP/, '')
  const [di, dq] = [model.digital_inputs ?? 16, model.digital_outputs ?? 16]
  const relay = /R$/.test(type)
  const serial = 'D+ D- SG D+ D-'
  const lower = `${serial} CAN+ CAN- GND`
  const analogIn = 'V0+ I0+ VI0- V1+ I1+ VI1-'
  const analogOut = '• • VO0 IO0 AG VO1 IO1 AG'
  if (type.startsWith('22EX'))
    return { top: terms('+24V 24G • S/S X0-13'), bottom: terms(`${lower} • C0 Y0-3 • C1 Y4-7 • • ${analogIn}`), can: 5 }
  if (type.startsWith('28EX'))
    return {
      top: terms(`+24V 24G SG1 X0+ X0- X1+ X1- X2+ X2- X3+ X3- S/S X4-13 ${analogIn}`),
      bottom: terms(`${lower} • • SG0 Y0+ Y0- Y1+ Y1- Y2+ Y2- Y3+ Y3- • UP ZP Y4-13 ${analogOut}`),
      can: 5,
    }
  if (type.startsWith('36EX'))
    return {
      top: terms(`+24V 24G • S/S X0-17 ${analogIn}`),
      bottom: terms(`${lower} • C0 Y0-3 • C1 Y4-7 • C2 Y10-17 ${analogOut}`),
      can: 5,
    }
  if (type.endsWith('TEC'))
    return { top: terms('S/S X0-17'), bottom: [...terms(`+24V 24G • ${serial}`), ...eights(dq, false)] }
  if (/11[A-Z]+$/.test(type))
    return { top: terms('24V 0V ⏚ S/S X0-17'), bottom: [...terms(lower), ...eights(dq, false)], can: 5 }
  const inputs = octal('X', di)
  const points = di > 16 ? ['S/S0', ...inputs.slice(0, 16), 'S/S1', ...inputs.slice(16)] : ['S/S', ...inputs]
  return type.startsWith('80')
    ? { top: [...terms('+24V 24G • CAN+ CAN- GND'), ...points], bottom: [...terms(serial), ...eights(dq, relay)] }
    : { top: [...terms('+24V 24G •'), ...points], bottom: [...terms(lower), ...eights(dq, relay)], can: 5 }
}

const es3: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const tec = param<string>('variant', 'es3') === 'tec'
  const analog = param('analog_text', '')
  const { top, bottom, can } = es3Names(model)
  const two = portCount(model, 'ethernet') > 1
  const dc = /11[A-Z]+$/.test(model.name)
  // The bodies with two network sockets have the switch and the panel further left.
  const at = two
    ? { mains: 10, jacks: 32.5, strip: 73, cx: 15, panel: 43 }
    : { mains: 9.7, jacks: 30.4, strip: 54.7, cx: 25, panel: 52.3 }
  const first = tec ? 3 : 0
  const ports: StripPort[] = [
    { name: 'COM1', poles: [first, first + 1, first + 2] },
    { name: 'COM2', poles: [first + 3, first + 4] },
  ]
  if (!tec)
    ports.push(can ? { name: 'CAN', poles: [can, can + 1, can + 2] } : { name: 'CAN', poles: [7, 8, 9], up: true })
  return (
    esBody(w, h, {
      top: [
        // The model for 24 V has only the numbers of these poles.
        dc
          ? { x: at.mains, names: ['', '', '', ''], empty: true }
          : { x: at.mains, names: ['L', 'N', '•', '⏚'], color: '#C5343A', last: true },
        { x: at.strip, names: top },
      ],
      bottom: [{ x: 7.3, names: bottom }],
      ports,
    }) +
    topJacks(
      at.jacks,
      at.strip - at.jacks,
      two ? [44, 60] : [42.5],
      tec
        ? [
            [43.4, 'EtherCAT'],
            [61, 'Ethernet'],
          ]
        : two
          ? [
              [42, '1'],
              [52.6, 'Ethernet'],
              [63.2, '2'],
            ]
          : [[42.5, 'Ethernet']],
    ) +
    cardSlot(at.strip + 5.6, 15.4, { w: 12, h: 1.5 }) +
    esPanel(s, {
      x: at.panel,
      text: at.panel + 4,
      name: `DVP${points(model)}${model.name.includes('EX') ? 'EX3' : 'ES3'}`,
      size: [`${model.digital_inputs}DI/${model.digital_outputs}DO`, ...(analog ? [analog] : [])],
      leds: ['POWER', 'RUN', 'ERROR', 'USB', 'COM1', 'COM2', two && !tec ? 'CAN' : 'LINK/ACT'],
      ...(tec ? {} : { beside: two ? 'link' : 'can' }),
      tag: param('type_text', 'R'),
      stripe: BLUE,
    }) +
    // The print on the panel points to the card slot above it.
    label(at.panel + 19.4, 31.4, 'MICRO SD', { size: 1.6, color: INK }) +
    box(at.panel + 16.2, 29.8, 1.7, 2, { fill: INK, r: 0.2 }) +
    runStop(at.cx, 34.7, lamps) +
    box(at.cx - 7.6, 47.4, 15.2, 11, { fill: '#25272A', r: 2, stroke: '#5B6166', sw: 0.3 }) +
    usb(at.cx - 3.9, 50.9, 'mini') +
    label(at.cx - 9, 53.6, 'USB', { size: 1.8, color: INK, anchor: 'end' })
  )
}

/** Terminals of EC3 and EC5 as the instruction sheets print them. */
function ecNames(model: Model, wide: boolean, fifth: boolean) {
  const [di, dq] = [model.digital_inputs ?? 8, model.digital_outputs ?? 6]
  const mains = terms(fifth ? 'L N • ⏚' : 'L N ⏚ •')
  const inputs = ['S/S', ...octal('X', di)]
  const outputs = fifth ? eights(dq, false) : brickOutputs(dq)
  const serial = portCount(model, 'rs485') ? ['D+', 'D-', 'SG'] : []
  const sensors = ['+24V', '24G']
  if (wide) return { top: fill([...mains, ...inputs], 41), bottom: [...fill([...sensors, ...outputs], 32), ...serial] }
  // The 40 has no room for RS-485 beside its inputs.
  if (di > 20) return { top: [...sensors, ...inputs], bottom: [...mains, ...outputs, ...serial] }
  const top = [...sensors, ...inputs]
  return { top: serial.length ? [...fill(top, 21), ...serial] : top, bottom: [...mains, ...outputs] }
}

/** EC: large blank face, terminals on both shoulders, lamps and COM1 at the right. */
const ec5: Template = ({ w, h, model, lamps, param }) => {
  const fifth = param<string>('generation', 'ec3') === 'ec5'
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  // Only the widest bodies have removable strips.
  const wide = w > 200
  const { top, bottom } = ecNames(model, wide, fifth)
  const [x0, x1] = wide ? [27, 47] : w < 100 ? [18.7, 18.7] : [21, 21]
  const low = bottom.includes('D+')
  const row = (names: string[], x: number, up: boolean) => {
    const y = up ? 2.4 : h - 11.4
    return (
      recess(6, y - 0.8, w - 12, 10.6, '#1D1F21') +
      terminals(x, y, names.length, { height: 9, pitch: POLE, color: wide ? '#C9CBCC' : '#292C2F' })
    )
  }
  const print = (names: string[], x: number, y: number) =>
    names
      .map((name, i) =>
        label(x + (i + 0.5) * POLE, y, name, { size: 1.9, color: '#C6CBCE', anchor: 'middle', max: 4.7 }),
      )
      .join('')
  const com2 = (names: string[], x: number, up: boolean) => {
    const at = names.indexOf('D+')
    const y = up ? 21.8 : h - 23.4
    return (
      box(x + (at + 1) * POLE - 3, y, 6, 2, { fill: '#D9DCDD', r: 0.3 }) +
      label(x + (at + 1) * POLE, y + 1.6, 'COM2', { size: 1.7, color: PIT, anchor: 'middle', weight: 600 }) +
      portPoles(
        'COM2',
        [0, 1, 2].map((i) => [x + (at + i) * POLE + 0.2, up ? 2.6 : h - 11.2, POLE - 0.4, 8.6]),
      )
    )
  }
  const cx = w - 15.2
  const lx = wide ? w - 78 : w - 46
  // The groove runs around the pit of the switch and the socket.
  const pit = fifth ? w - 43 : w - 27
  const groove = `M1 60.7H${pit}C${pit + 3} 60.7 ${pit + 2} 67.4 ${pit + 7} 67.4H${w - 12}C${w - 6} 67.4 ${w - 7} 60.7 ${w - 3} 60.7H${w - 1}`
  return (
    housing(0, 0, w, h, '#4A4D52', 1.4) +
    row(top, x0, true) +
    row(bottom, x1, false) +
    box(1, 16, w - 2, h - 32, { fill: '#54575C', r: 0.8 }) +
    box(1, 16, w - 2, 0.5, { fill: '#FFFFFF', opacity: 0.18 }) +
    print(top, x0, 20.4) +
    print(bottom, x1, h - 18.8) +
    path(groove, { stroke: '#26282B', sw: 0.7 }) +
    (fifth ? line(1, 60.7, pit, 60.7, BLUE, 1.1) : '') +
    label(6, 38, 'DELTA', { size: 3.6, color: '#C3C8CB', weight: 600, spacing: 0.4 }) +
    label(6, 53.4, `DVP${points(model)}${fifth ? 'EC5' : 'EC'}`, { size: 3.6, color: '#FFFFFF', weight: 600 }) +
    box(6, 54.6, 20, 3.2, { stroke: '#C3C8CB', sw: 0.3, r: 0.3 }) +
    label(7, 57.1, `${di}DI-DC/${dq}DO-${param('output_letter', 'R')}`, { size: 2.1, color: INK, max: 18 }) +
    lampColumn(lx, 32, 5, ['POWER', 'RUN', 'ERROR'], lamps, { color: INK, max: 8, before: true }) +
    pointRows(lx + 10.7, 32, w - lx - 15.7, di, dq, { pitch: 5, jump: 10, tags: true }) +
    (low ? com2(bottom, x1, false) : top.includes('D+') ? com2(top, x0, true) : '') +
    disc(cx, 57, 7.4, { fill: '#2A2D30', stroke: '#6A7076', sw: 0.3 }) +
    comSocket(cx, 57, { r: 5.6 }) +
    label(w - 2, 51, 'COM1', { size: 1.8, color: INK, anchor: 'end' }) +
    (fifth
      ? box(w - 38.4, 49.4, 11.4, 15.2, { fill: '#2A2D30', r: 5.6, stroke: '#6A7076', sw: 0.3 }) +
        modeSwitch(w - 34.8, 52.4, lamps, { w: 4.2, h: 9.2, text: false }) +
        label(w - 26, 51, 'RUN', { size: 1.6, color: INK }) +
        label(w - 26, 65, 'STOP', { size: 1.6, color: INK })
      : '')
  )
}

// ------------------------------------------------------- DVP-EH3 and DVP-PM, one housing

/**
 * Two staggered rows of screws under a smoked lid; `x` is the first screw of the higher row. Two blocks side by side
 * have a gap after the first `split` screws. Some print L and N on black.
 */
function lidStrip(x: number, up: boolean, rows: string, s: { split?: number; black?: boolean } = {}) {
  const { split = 99, black } = s
  const names = rows.split(' // ').map((row) => row.split(' '))
  const pitch = 7.6
  const count = names[0]!.length
  const at = (r: number, i: number) => x + i * pitch + r * 3.8 + (i < split ? 0 : 3.8)
  const [left, width] = [x - 4.6, (count + 0.5) * pitch + 1.6 + (count > split ? 3.8 : 0)]
  const [y, band] = up ? [1, 18.7] : [71.7, 65.9]
  const screws = up ? [4.9, 14.1] : [76, 85.4]
  return (
    part(
      'terminals',
      recess(left, y, width, 17.3, '#3C4145') +
        names
          .flatMap((row, r) =>
            row.map((_, i) =>
              contact(
                r * count + i,
                box(at(r, i) - 3.3, screws[r]! - 3.7, 6.6, 7.4, { fill: '#575E63', r: 0.4 }) +
                  screw(at(r, i), screws[r]!, 2.6, 20),
              ),
            ),
          )
          .join('') +
        box(left, y, width, 17.3, { fill: '#4D565E', r: 0.8, opacity: 0.42 }) +
        path(
          `M${left + 5} ${y + 0.3}H${left + width * 0.3}L${left + width * 0.3 - 9} ${y + 17}H${left + 0.4}V${y + 4}Z`,
          { fill: '#FFFFFF', opacity: 0.1 },
        ),
    ) +
    box(left, band, width, 5.6, { fill: '#C9CDCB', r: 0.3 }) +
    names
      .flatMap((row, r) =>
        row.map((name, i) => {
          const mains = black && (name === 'L' || name === 'N')
          return (
            (mains ? box(at(r, i) - 3.8, band + 2.9, pitch, 2.6, { fill: PRINT }) : '') +
            label(at(r, i), band + 2.3 + r * 2.7, name, {
              size: 1.7,
              color: mains ? INK : PRINT,
              anchor: 'middle',
              max: pitch - 0.5,
            })
          )
        }),
      )
      .join('')
  )
}

interface Lids {
  text: string
  strips: string
  /** Place and width of the cover of the ports and of that over the cards. */
  port: [x: number, w: number]
  middle: [x: number, w: number]
}
const LID = { y: 24.8, h: 40.8 }
/** Pale housing with its three covers closed: over the ports, over the cards and over the extension socket. */
function ehBody(w: number, h: number, { text, strips, port, middle }: Lids) {
  const { y, h: tall } = LID
  const right = w - 17
  const arrow = (x: number, dx: number) => path(`M${x} 43.6L${x + dx} 45.2L${x} 46.8Z`, { fill: '#8D959A' })
  return (
    railClip(w * 0.22, h - 0.6, 12) +
    railClip(w * 0.77, h - 0.6, 12) +
    housing(0, 0, w, h, PALE, 1.8) +
    seam(26, 0.8, 26, y - 0.4) +
    seam(26, y + tall + 0.6, 26, h - 0.8) +
    strips +
    screw(w - 6.1, 76.4, 2.9) +
    disc(w - 6.1, 85.2, 2.2, { fill: '#565D62', stroke: '#8D959A', sw: 0.5 }) +
    cover(port[0], y, port[1], tall, '#F0F1EE', 0.8) +
    arrow(port[0] + port[1] - 4.6, 2.6) +
    cover(middle[0], y, middle[1], tall, '#EDEEEB', 0.8) +
    arrow(middle[0] + 4.2, -2.6) +
    label(middle[0] + 7, y + 10.4, 'DELTA', { size: 4.4, color: '#5D666C', weight: 600, spacing: 0.4 }) +
    label(middle[0] + middle[1] - 4, y + tall - 4, text, { size: 4, color: PRINT, weight: 600, anchor: 'end' }) +
    cover(right, y, 14.6, tall, '#E9EAE7', 0.8) +
    arrow(right + 6, -2.6)
  )
}

/** Lamps of points with the number above each one; the state is read by the place in the order of the device. */
const numbered = (x: number, y: number, names: string[], io: Terminal, color: 'red' | 'green') =>
  names
    .map(
      (name, i) =>
        led(x + i * 3, y, false, color, {
          w: 1.9,
          h: 1.2,
          off: '#9C8784',
          io: io[1] + i >= 0 ? [io[0], io[1] + i] : undefined,
        }) + label(x + i * 3, y - 1.3, name, { size: 1.5, color: PRINT, anchor: 'middle' }),
    )
    .join('')

/** Names of the screws by number of points, the higher row first; • is not used. */
const EH_TOP: Record<number, string> = {
  16: '⏚ • 24G S/S X0 X2 X4 X6 // L N • +24V X1 X3 X5 X7',
  20: '⏚ S/S X0 X2 X4 X6 X10 X12 // L N X1 X3 X5 X7 X11 X13',
  32: '⏚ • 24G S/S X0 X2 X4 X6 X10 X12 X14 X16 // L N • +24V X1 X3 X5 X7 X11 X13 X15 X17',
  40: '⏚ S/S X0 X2 X4 X6 X10 X12 X14 X16 X20 X22 X24 X26 // L N X1 X3 X5 X7 X11 X13 X15 X17 X21 X23 X25 X27',
  48: '⏚ • 24G S/S X0 X2 X4 X6 X10 X12 X14 X16 X20 X22 X24 X26 // L N • +24V X1 X3 X5 X7 X11 X13 X15 X17 X21 X23 X25 X27',
  64: '⏚ • 24G S/S X0 X2 X4 X6 X10 X12 X14 X16 X20 X22 X24 X26 X30 X32 X34 X36 • // L N • +24V X1 X3 X5 X7 X11 X13 X15 X17 X21 X23 X25 X27 X31 X33 X35 X37 •',
  80: '⏚ • 24G S/S X0 X2 X4 X6 • X10 X12 X14 X16 • X20 X22 X24 X26 • X30 X32 X34 X36 • X40 X42 X44 X46 // L N • +24V X1 X3 X5 X7 • X11 X13 X15 X17 • X21 X23 X25 X27 • X31 X33 X35 X37 • X41 X43 X45 X47',
}
const EH_BOTTOM: Record<number, string> = {
  16: 'Y0 Y1 Y2 Y3 Y4 Y5 Y6 Y7 // C0 C1 C2 C3 C4 C5 C6 C7',
  20: '+24V Y0 Y1 Y2 Y3 • Y4 Y6 // 24G C0 C1 C2 C3 C4 Y5 Y7',
  32: 'Y0 Y1 Y3 Y4 Y5 Y7 Y10 Y11 Y13 Y14 Y15 Y17 // C0 Y2 • C1 Y6 • C2 Y12 • C3 Y16 •',
  40: '24G Y0 Y1 Y2 Y3 • Y4 Y6 • Y10 Y12 • Y14 Y16 // 24V C0 C1 C2 C3 C4 Y5 Y7 C5 Y11 Y13 C6 Y15 Y17',
  48: 'Y0 Y1 Y3 Y4 Y5 Y7 Y10 Y11 Y13 Y14 Y15 Y17 Y20 Y22 Y24 Y26 // C0 Y2 • C1 Y6 • C2 Y12 • C3 Y16 C4 Y21 Y23 Y25 Y27',
  64: 'Y0 Y1 Y3 Y4 Y5 Y7 Y10 Y11 Y13 Y14 Y15 Y17 Y20 Y21 Y23 Y25 Y27 Y30 Y32 Y34 Y36 // C0 Y2 • C1 Y6 • C2 Y12 • C3 Y16 • C4 Y22 Y24 Y26 C5 Y31 Y33 Y35 Y37',
  80: 'Y0 Y1 Y3 Y4 Y5 Y7 Y10 Y11 Y13 Y14 Y15 Y17 Y20 Y21 Y23 Y24 Y25 Y27 Y30 Y31 Y33 Y35 Y37 Y40 Y41 Y43 Y45 Y47 // C0 Y2 • C1 Y6 • C2 Y12 • C3 Y16 • C4 Y22 • C5 Y26 • C6 Y32 Y34 Y36 • C7 Y42 Y44 Y46',
}

const eh3: Template = ({ w, h, model, lamps, param }) => {
  const size = param('points', 32)
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  // Eight lamps to a group; the large ones have the groups side by side, so that two rows are enough.
  const across = Math.ceil(Math.max(di, dq) / 16)
  const side = w - 15.5 - across * 26
  const rows = (y: number, name: string, io: 'in' | 'out', count: number) =>
    label(side - 1, y - 4, name, { size: 1.8, color: PRINT, weight: 700 }) +
    chunk(octal('', count), 8)
      .map((row, i) => numbered(side + (i % across) * 26, y + Math.floor(i / across) * 5, row, [io, i * 8], 'red'))
      .join('')
  const x = size > 64 ? 41 : 37.5
  return (
    ehBody(w, h, {
      text: `DVP-${size}EH`,
      strips:
        lidStrip(x, true, EH_TOP[size] ?? '', { split: 16, black: true }) +
        lidStrip(x, false, EH_BOTTOM[size] ?? '', { split: 16 }),
      port: [0.8, 25],
      middle: [26.4, side - 29.8],
    }) +
    disc(4.6, 5.3, 2.2, { fill: '#565D62', stroke: '#8D959A', sw: 0.5 }) +
    lampColumn(side, 26.2, 3.5, ['POWER', 'RUN', 'ERROR', 'BAT.LOW'], lamps, { size: 1.7 }) +
    rows(46, 'IN', 'in', di) +
    rows(59.4, 'OUT', 'out', dq)
  )
}

/** Names of the screws, the higher row first; • is not used. */
const PM_TOP: Record<string, string> = {
  '10': '⏚ • 24G +24V X0 X2 X4 X6 X10+ X11+ X12+ X13+ // L N • S/S X1 X3 X5 X7 X10- X11- X12- X13-',
  '20': '⏚ • 24G +24V S/S0 STOP0 LSP0 PG0- S/S1 STOP1 LSP1 PG1- X0 X2 X4 X6 // L N • START0 DOG0 LSN0 PG0+ START1 DOG1 LSN1 PG1+ S/S2 X1 X3 X5 X7',
}
const PM_BOTTOM: Record<string, string> = {
  '10PM00M':
    'Y0 Y1 Y2 Y3 Y10+ Y11+ Y12+ Y13+ Y14+ Y15+ Y16+ Y17+ // C0 C1 C2 C3 Y10- Y11- Y12- Y13- Y14- Y15- Y16- Y17-',
  '20PM00D':
    'A0+ B0+ A1+ B1+ CLR0+ CLR1+ FP0+ RP0+ FP1+ RP1+ Y0 Y1 Y2 Y3 Y4 Y6 // A0- B0- A1- B1- CLR0- CLR1- FP0- RP0- FP1- RP1- C0 C1 C2 C3 Y5 Y7',
  '20PM00M':
    'A0+ B0+ A1+ B1+ CLR0+ CLR1+ FP0+ RP0+ FP1+ RP1+ FP2+ RP2+ Y2 Y3 Y4 Y6 // A0- B0- A1- B1- CLR0- CLR1- FP0- RP0- FP1- RP1- FP2- RP2- C2 C3 Y5 Y7',
}

const pm: Template = ({ w, h, model, lamps }) => {
  const text = model.name.replace(/^DVP/, '')
  const two = text.startsWith('20')
  // The left end: the port cover is wider on the one with 12 screws in a row.
  const [x0, port, middle, side]: [number, Lids['port'], Lids['middle'], number] = two
    ? [37.7, [14, 22.6], [38, 74], 117]
    : [37.3, [0.8, 25], [26.4, 73.2], 103.3]
  const marks = (cy: number, names: string[], xs: number[]) =>
    names
      .map(
        (name, i) =>
          led(xs[i]!, cy, false, 'green', { w: 1.9, h: 1.2, off: '#9C8784' }) +
          label(xs[i]!, cy - 1.3, name, { size: 1.3, color: PRINT, anchor: 'middle', max: 5.4 }),
      )
      .join('')
  const head = (cy: number, name: string) => label(side - 1, cy, name, { size: 1.8, color: PRINT, weight: 700 })
  const axis = (cy: number, n: number) =>
    marks(cy, ['START', 'STOP', 'LSP', 'LSN'], [117, 122.8, 128.8, 135]) +
    marks(cy + 5, ['DOG', 'CLR', 'FP', 'RP', `PG${n}`, 'A', 'B'], [117, 122.4, 125.6, 128.8, 132, 135, 138])
  // The one with three axes has no Y0 and Y1.
  const first = text === '20PM00M' ? -2 : 0
  return (
    ehBody(w, h, {
      text: `DVP-${text.slice(0, 4)}`,
      strips:
        lidStrip(x0, true, PM_TOP[text.slice(0, 2)] ?? '', { black: !two }) +
        lidStrip(x0, false, PM_BOTTOM[text] ?? ''),
      port,
      middle,
    }) +
    lampColumn(
      side,
      26.2,
      3.5,
      two ? ['POWER', 'BAT.LOW', 'X READY/ERROR', 'Y READY/ERROR'] : ['POWER', 'RUN', 'ERROR', 'BAT.LOW'],
      lamps,
      { size: 1.7 },
    ) +
    (two
      ? head(42.4, 'X') +
        axis(46, 0) +
        numbered(143, 46, ['X0', '1', '2', '3'], ['in', 0], 'green') +
        numbered(143, 51, ['4', '5', '6', '7'], ['in', 4], 'green') +
        head(55.9, 'Y') +
        axis(59.4, 1) +
        numbered(143, 59.4, ['Y0', '1', '2', '3'], ['out', first], 'green') +
        numbered(143, 64.4, ['4', '5', '6', '7'], ['out', first + 4], 'green')
      : head(42, 'IN') +
        numbered(side, 46, ['0', '1', '2', '3', '4', '5', '6', '7'], ['in', 0], 'green') +
        numbered(side, 51, ['10', '11', '12', '13'], ['in', 8], 'green') +
        head(55.6, 'OUT') +
        numbered(side, 59.4, ['0', '1', '2', '3'], ['out', 0], 'green') +
        numbered(side, 64.4, ['10', '11', '12', '13', '14', '15', '16', '17'], ['out', 4], 'green'))
  )
}

// ------------------------------------------------------------------ DVP-MC

/**
 * Upright D-sub socket with 15 contacts in three rows, contact 1 at the lower right. Where several lines share it,
 * each has its own copy of the contacts, so that every one of them can be found on the drawing.
 */
function highDsub(cx: number, cy: number, length: number, insert: string, uses = 1) {
  const k = length / 31
  const [half, screwAt] = [length / 2, length / 2 - 3.4 * k]
  const pins = (draw: (x: number, y: number) => string) =>
    each(15, (i) => contact(i, draw(cx + (1 - Math.floor(i / 5)) * 2.3 * k, cy + (2 - (i % 5)) * 2.3 * k)))
  return (
    part(
      'serial',
      box(cx - 5.1 * k, cy - 9.4 * k, 10.2 * k, 18.8 * k, { fill: '#AEB6BB', r: 2, stroke: '#000000', sw: 0.25 }) +
        box(cx - 3.3 * k, cy - half, 6.6 * k, length, { fill: '#AEB6BB', r: 3, stroke: '#000000', sw: 0.25 }) +
        box(cx - 4.9 * k, cy - 9.2 * k, 9.8 * k, 18.4 * k, { fill: '#AEB6BB', r: 1.8 }) +
        path(
          `M${cx - 3.9 * k} ${cy - 6.7 * k}L${cx + 3.9 * k} ${cy - 7.8 * k}V${cy + 7.8 * k}L${cx - 3.9 * k} ${cy + 6.7 * k}Z`,
          { fill: insert, stroke: '#6F787E', sw: 0.6 },
        ) +
        pins((x, y) => disc(x, y, 0.62 * k, { fill: '#07090A' })) +
        each(2, (i) => {
          const y = cy + (i ? screwAt : -screwAt)
          return (
            disc(cx, y, 2.1 * k, { fill: '#8C959B', stroke: '#000000', sw: 0.2 }) +
            disc(cx, y, 1 * k, { fill: '#4A5257' })
          )
        }),
    ) +
    each(uses - 1, () =>
      part(
        'serial',
        box(cx - 5.1 * k, cy - half, 10.2 * k, length) +
          pins((x, y) => box(x - 0.8 * k, y - 0.8 * k, 1.6 * k, 1.6 * k)),
      ),
    )
  )
}

interface SpringStyle {
  names?: string[]
  side?: 'left' | 'right'
  body?: string
  color?: string
  /** Wire openings at the right and buttons at the left. */
  mirror?: boolean
  size?: number
  /** Distance of the names from the block. */
  gap?: number
}

/** Upright spring terminals with orange release buttons and a lever at both ends. */
function springColumn(x: number, y: number, w: number, h: number, count: number, s: SpringStyle = {}) {
  const { names = [], side = 'left', body = '#1B1D1F', color = INK, mirror = false, size = 1.7, gap = 0.8 } = s
  const y0 = y + 2.2
  const pitch = (h - 4.4) / count
  const hole = mirror ? x + w * 0.56 : x + w * 0.1
  const press = mirror ? x + w * 0.12 : x + w * 0.56
  return (
    each(2, (i) =>
      box(x + w * 0.22, i ? y + h - 1.6 : y, w * 0.56, 1.6, { fill: '#6B7277', r: 0.5, stroke: '#000000', sw: 0.15 }),
    ) +
    box(x, y0 - 0.8, w, h - 2.8, { fill: body, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    each(count, (i) => {
      const cy = y0 + (i + 0.5) * pitch
      const name = names[i] ?? ''
      return (
        box(hole, cy - pitch * 0.33, w * 0.34, pitch * 0.66, { fill: '#050606', r: 0.3, stroke: '#5A6166', sw: 0.15 }) +
        box(press, cy - pitch * 0.3, w * 0.32, pitch * 0.6, { fill: ORANGE, r: 0.3, stroke: '#6B3110', sw: 0.15 }) +
        label(side === 'left' ? x - gap : x + w + gap, cy + size * 0.36, name, {
          size,
          color,
          anchor: side === 'left' ? 'end' : 'start',
        })
      )
    })
  )
}

interface BlockStyle {
  body?: string
  press?: string
  /** Colour of the levers at both ends, and how long they are. */
  lever?: string
  end?: number
  color?: string
  size?: number
  /** Distance of the names from the block. */
  gap?: number
  /** The names stand somewhere else. */
  bare?: boolean
  /** Two columns with the release buttons at the outer sides and the wires in the middle. */
  outer?: boolean
  /** Side of the names of a single column. */
  side?: 'left' | 'right'
}

/**
 * Pluggable spring terminals with one or two columns. `rows` has the names row by row: "a b, c d"; what belongs to
 * another connection of the same plug stands behind " // " and becomes a part of its own.
 */
function springBlock(x: number, y: number, w: number, h: number, rows: string, s: BlockStyle = {}) {
  const { body = '#1B1D1F', press = ORANGE, lever = ORANGE, end = 2.6, color = INK, size = 1.6, gap = 0.8 } = s
  const parts = rows.split(' // ').map((some) => some.split(', ').map((row) => row.split(' ')))
  const all = parts.flat()
  const columns = all[0]!.length
  const pitch = (h - 2 * end) / all.length
  const cell = w / columns
  const middle = (row: number) => y + end + (row + 0.5) * pitch
  const pole = (row: number, c: number) => {
    const [cx, cy] = [x + c * cell, middle(row)]
    const buttonFirst = columns > 1 && (s.outer ? c === 0 : c === 1)
    return (
      box(cx + cell * (buttonFirst ? 0.5 : 0.1), cy - pitch * 0.35, cell * 0.4, pitch * 0.7, {
        fill: '#050606',
        r: 0.4,
        stroke: '#5A6166',
        sw: 0.15,
      }) +
      box(cx + cell * (buttonFirst ? 0.08 : 0.56), cy - pitch * 0.3, cell * 0.36, pitch * 0.6, {
        fill: press,
        r: 0.3,
        stroke: '#30211A',
        sw: 0.15,
      })
    )
  }
  const last = columns - 1
  let before = 0
  return (
    each(2, (i) =>
      box(x + w * 0.08, i ? y + h - end + 0.3 : y, w * 0.84, end - 0.3, {
        fill: lever,
        r: 0.6,
        stroke: '#000000',
        sw: 0.2,
      }),
    ) +
    box(x, y + end - 0.5, w, h - 2 * end + 1, { fill: body, r: 0.6, stroke: '#000000', sw: 0.25 }) +
    parts
      .map((some) => {
        const from = before
        before += some.length
        return part(
          'terminals',
          box(x, middle(from) - pitch / 2, w, some.length * pitch) +
            some.map((row, r) => row.map((_, c) => contact(r * columns + c, pole(from + r, c))).join('')).join(''),
        )
      })
      .join('') +
    (s.bare
      ? ''
      : all
          .flatMap((row, r) =>
            row.map((name, c) => {
              const right = last ? c === last : s.side === 'right'
              return label(right ? x + w + gap : x - gap, middle(r) + size * 0.36, name, {
                size,
                color,
                anchor: right ? 'start' : 'end',
              })
            }),
          )
          .join(''))
  )
}

/** Names of a block in pairs, one row after the other. */
const pairs = (names: string[]) =>
  chunk(names, 2)
    .map((pair) => pair.join(' '))
    .join(', ')

const mc: Template = ({ w, h, model, lamps, param }) => {
  const ports = param<string[]>('bottom_ports', [])
  const ether = ports.includes('EtherCAT')
  const window = { w: 3.2, h: 1.7 }
  // Traffic on the ports and the state of the CAN networks are not read, so these lamps stay dark.
  const column = (x: number, ys: number[], names: string[], on: Lamps, before = '') =>
    names
      .map((name, i) => {
        const [, lit, color] = statusLed(name, on)
        return (
          led(x, ys[i]!, lit, color, { ...window, name: before + name }) +
          label(x + 2.4, ys[i]! + 0.75, name, { size: 2, color: INK })
        )
      })
      .join('')
  const rows = [3.9, 6.9, 9.9, 12.9]
  const point = (x: number, y: number, name: string, io: Terminal) =>
    led(x, y, false, 'green', { w: 2.2, h: 1.1, io }) +
    label(x, y + 2.6, name, { size: 1.7, color: INK, anchor: 'middle' })
  const names = (y: number, step: number, list: string[], title: string) =>
    box(84.4, y - 6.2, 4.4, 2.6, { fill: PRINT, r: 0.4 }) +
    label(86.6, y - 4.2, title, { size: 1.9, color: '#FFFFFF', anchor: 'middle', weight: 700 }) +
    list
      .map((name, i) =>
        label(i % 2 ? 90.4 : 86, y + Math.floor(i / 2) * step + 0.7, name, {
          size: 1.9,
          color: PRINT,
          anchor: 'middle',
        }),
      )
      .join('')
  const green = { body: MINT, press: '#D8742E', end: 3.5, bare: true, outer: true }
  const inputs = [...Array.from({ length: 8 }, (_, i) => [`0${i}`, `1${i}`]).flat(), 'S0', 'S1']
  const outputs = ['00', '04', '01', '05', '02', '06', '03', '07', 'UP', 'ZP']
  const slot = (i: number) => 26.6 + i * 17.1
  return (
    housing(0, 0, w, h, '#ECEDEB', 1.6) +
    box(0.4, 0.4, w - 0.8, 19.2, { fill: '#141618', r: 1.4 }) +
    path(`M${w * 0.55} 0.6H${w * 0.74}L${w * 0.66} 19.4H${w * 0.47}Z`, { fill: '#FFFFFF', opacity: 0.05 }) +
    line(23.6, 0.6, 23.6, 19.6, '#5B6267', 0.4) +
    line(95.8, 0.6, 95.8, 19.6, '#5B6267', 0.4) +
    label(3, 5.4, model.name.replace(/-06$/, ''), { size: 2.9, color: '#FFFFFF', weight: 600, max: 18.4 }) +
    column(26.6, rows, ['PWR', 'RUN', 'ERR', 'SD'], lamps) +
    label(38.4, 3.6, ether ? 'CANopen' : 'CAN', { size: 1.8, color: INK }) +
    (ether
      ? column(36, [5.6, 8.6], ['RUN', 'ERR'], DARK, 'CANopen ')
      : column(36, [5.2, 7.6], ['RUN', 'ERR'], DARK, 'CAN 1 ') +
        column(36, [10.4, 12.8], ['RUN', 'ERR'], DARK, 'CAN 2 ') +
        label(43.8, 7.2, '1', { size: 2, color: INK }) +
        label(43.8, 12.4, '2', { size: 2, color: INK })) +
    column(48.4, rows, ['RS232', 'RS485', ...(ether ? ['EtherCAT', 'Ethernet'] : ['LAN1', 'LAN2'])], DARK) +
    each(16, (i) => point(98.6 + (i % 8) * 3.5, i < 8 ? 4 : 9, `${i < 8 ? 0 : 1}${i % 8}`, ['in', i])) +
    each(8, (i) => point(98.6 + i * 3.5, 14, `0${i}`, ['out', i])) +
    highDsub(12.8, 36.9, 31.4, '#2D62BF', 3) +
    label(21.4, 36.9, 'COM/SSI', { size: 2, color: PRINT, rotate: -90, anchor: 'middle' }) +
    highDsub(12.8, 70.8, 31.4, '#3A4046') +
    label(21.4, 70.8, 'Encoder', { size: 2, color: PRINT, rotate: -90, anchor: 'middle' }) +
    cover(24.8, 20.6, 70, 67.2, '#F6F6F4', 1) +
    label(30.6, 31.4, 'DELTA', { size: 5, color: '#5D666C', weight: 600, spacing: 0.5 }) +
    names(27.2, 3.47, inputs, 'IN') +
    names(67.2, 3.47, outputs, 'OUT') +
    springBlock(97.9, 21.9, 10.6, 38.2, pairs(inputs), green) +
    springBlock(97.9, 62, 10.6, 24.4, pairs(outputs), green) +
    seam(110.4, 20, 110.4, 88) +
    recess(116.6, 22.6, 7, 27.6, '#C9CDCB') +
    cardSlot(118.4, 24, { w: 24.8, h: 3.4, vertical: true }) +
    label(120.1, 54, 'SD', { size: 2.2, color: PRINT, anchor: 'middle', weight: 700 }) +
    box(114.9, 57.2, 7, 21.4, { fill: '#B9BDBC', r: 0.5, stroke: '#6E7674', sw: 0.25 }) +
    screw(118.4, 60, 1.6) +
    screw(118.4, 75.8, 1.6) +
    part(
      'terminals',
      box(113.8, 62.4, 8.1, 10.8, { fill: '#C9CDCB', r: 0.4, stroke: '#6E7674', sw: 0.25 }) +
        each(3, (i) =>
          contact(
            i,
            box(114.3, 62.9 + i * 3.5, 3, 2.7, { fill: '#2B2F31', r: 0.3 }) +
              disc(119.7, 64.3 + i * 3.5, 1.3, { fill: '#8F9794', stroke: '#5C6462', sw: 0.2 }),
          ),
        ),
    ) +
    ['24V', '0V', '⏚'].map((name, i) => label(122.4, 64.9 + i * 3.5, name, { size: 1.8, color: PRINT })).join('') +
    recess(24.2, h - 20.6, 71.6, 16, '#33383C') +
    ports
      .map((name, i) => {
        const twin = name === ports[i + 1] || name === ports[i - 1]
        const text = name === 'LAN' ? 'Ethernet' : name
        return (
          (twin && name === ports[i - 1]
            ? ''
            : label(slot(i) + (twin ? 15.7 : 7.1), h - 18, text, { size: 2, color: INK, anchor: 'middle' })) +
          rj45(slot(i), h - 17, { link: lamps.link && /^(LAN|Ethernet)/.test(name), h: 11.2, w: 14.2 })
        )
      })
      .join('') +
    each(2, (i) => disc(i ? w - 5.4 : 5.4, h - 7, 2.3, { fill: '#5B6267', stroke: '#8D959A', sw: 0.6 })) +
    part(
      'connector',
      disc(112, h - 7, 2.3, { fill: '#B9BEBE', stroke: PRINT, sw: 0.3 }) +
        label(112, h - 5.9, '⏚', { size: 3, color: PRINT, anchor: 'middle' }),
      '⏚',
    )
  )
}

// ---------------------------------------------------------------- AS and AH500

/** Left part of every AS CPU: lamps, model name, pull-out cover, Ethernet, point lamps. */
function asFront(s: Scene) {
  const { h, model, lamps, param } = s
  const di = model.digital_inputs ?? 0
  const dq = model.digital_outputs ?? 0
  // Both groups have two columns of eight, the numbers right of the lamps.
  const points = (count: number, side: 'in' | 'out', y: number) =>
    path(`M23.2 ${y}H21.9V${y + 9.6}M21.9 ${y + 13.4}V${y + 23.1}H23.2`, { stroke: '#C6CBCE', sw: 0.2 }) +
    label(21.9, y + 12.2, side.toUpperCase(), { size: 1.7, color: INK, anchor: 'middle', weight: 700 }) +
    each(count, (i) => {
      const [cx, cy] = [24.7 + Math.floor(i / 8) * 4.5, y + (i % 8) * 3.3]
      return (
        led(cx, cy, false, 'green', { w: 1.7, h: 1.2, io: [side, i] }) +
        label(cx + 1.1, cy + 0.6, String(i), { size: 1.6, color: '#C6CBCE' })
      )
    })
  const can = portCount(model, 'can')
    ? led(29.2, 83.3, false, 'orange', { w: 1.7, h: 1.2, name: 'CAN' }) +
      label(29.2, 86, 'CAN', { size: 1.6, color: '#C6CBCE', anchor: 'middle' })
    : ''
  return (
    lampColumn(4.4, 6, 3.7, ['POWER', 'RUN', 'ERROR', 'BAT. LOW', 'COM1', 'COM2'], lamps, {
      color: INK,
      size: 1.8,
      power: 'blue',
    }) +
    label(18, 9.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(18, 25, param('model_text', model.name), { size: 3.1, color: INK, weight: 600, max: 13.6 }) +
    cover(1.8, 30, 18.6, 33.6, '#47494E', 0.9) +
    label(6.4, 47.6, 'PULL', { size: 2.3, color: '#C6CBCE' }) +
    path('M15.3 45.4L17.5 46.8L15.3 48.2Z', { stroke: '#C6CBCE', sw: 0.25 }) +
    label(4.6, h - 21.6, 'Ethernet', { size: 1.9, color: INK }) +
    rj45(4.4, h - 20.6, { link: lamps.link, w: 14.6, h: 15 }) +
    (di ? points(di, 'in', 32.9) + points(dq, 'out', 60.2) + can : vents(23.4, 36, 8, 44, 11)) +
    seam(34, 1, 34, h - 1)
  )
}

const asBody = (w: number, h: number) =>
  railClip(w * 0.3, -1.6, 9) +
  railClip(w * 0.3, h - 0.6, 9) +
  housing(0, 0, w, h, '#3B3D41', 1.2) +
  box(0.5, 0.5, w - 1, 1.8, { fill: '#5A5D62', opacity: 0.6 })

/** The AS counts its points in decimal, unlike the DVP. */
const decimal = (letter: string, count: number) => Array.from({ length: count }, (_, i) => letter + i)

const as200: Template = (s) => {
  const { w, h, model, param } = s
  const analog = param('analog', false)
  const blocks = analog
    ? [
        ['AIO', 'V1+ V2+, I1+ I2+, VI1- VI2-, • •, VO1 VO2, IO1 IO2, AG AG, • •, • ⏚'],
        ['DIO', 'S/S C0, X0.0 Y0.0, X0.1 Y0.1, X0.2 Y0.2, X0.3 •, X0.4 C1, X0.5 Y0.3, X0.6 Y0.4, X0.7 Y0.5'],
      ]
    : [
        ['IN', `S/S S/S, ${pairs(decimal('X0.', 16))}`],
        ['OUT', 'C0 C1, Y0.0 Y0.4, Y0.1 Y0.5, Y0.2 Y0.6, Y0.3 Y0.7, • •, • C2, Y0.8 Y0.9, Y0.10 Y0.11'],
      ]
  return (
    asBody(w, h) +
    asFront(s) +
    seam(34, 7.4, w - 2.8, 7.4) +
    seam(59.7, 1, 59.7, h - 1) +
    each(9, (i) => line(w - 2.4, 8.6 + i * 2.2, w - 0.6, 8.6 + i * 2.2, '#17191B', 0.7)) +
    label(46.9, 5.4, 'AS200', { size: 3, color: INK, weight: 600, anchor: 'middle' }) +
    label(72, 5.2, `${model.digital_inputs}DI ${model.digital_outputs}DO`, {
      size: 2.1,
      color: '#B4BABE',
      anchor: 'middle',
    }) +
    blocks
      .map(([name, rows], i) => {
        const cx = i ? 71.3 : 46.7
        return (
          label(cx, 19.8, name!, { size: 2.1, color: INK, anchor: 'middle', weight: 700 }) +
          springBlock(cx - 6, 22.3, 12, 58.8, rows!, { lever: '#6B7277', end: 5.7, size: 1.55 })
        )
      })
      .join('')
  )
}

const as300: Template = (s) => {
  const { w, h, model, param } = s
  const connector = param<string>('connector', 'mil40')
  const di = model.digital_inputs ?? 8
  const card = (y: number, height: number, i: number) =>
    recess(36.4, y, 18, height, '#26282B') +
    cover(37.2, y + 0.8, 16.4, height - 1.6, '#484B50', 0.7) +
    label(45.4, y + 5.6, `CARD ${i}`, { size: 2, color: '#B4BABE', anchor: 'middle' }) +
    box(41, y + height - 6.4, 8.8, 2, { fill: '#2C2E31', r: 1 })
  // Pin 1 is at the bottom right, pin 40 at the top left.
  const mil = () =>
    each(2, (i) => box(66.6, i ? 74.6 : 15.4, 6.6, 8, { fill: '#3A3E42', r: 0.6, stroke: '#7D868C', sw: 0.25 })) +
    part(
      'terminals',
      box(65.4, 13.7, 9, 70.7, { stroke: '#7D868C', sw: 0.5, r: 0.4 }) +
        box(66.8, 23.2, 6.2, 51.8, { fill: '#0F1112', stroke: '#7D868C', sw: 0.2 }) +
        box(72.8, 46.8, 1.2, 4.4, { fill: '#0F1112' }) +
        each(40, (i) =>
          contact(i, box(68.2 + (i % 2) * 2.54, 24.5 + Math.floor(i / 2) * 2.54, 0.8, 0.8, { fill: '#D9C27A' })),
        ),
    ) +
    label(64.6, 24.4, '40', { size: 1.8, color: INK, anchor: 'end' }) +
    label(64.6, 74.6, '2', { size: 1.8, color: INK, anchor: 'end' }) +
    label(75.4, 74.6, '1', { size: 1.8, color: INK })
  return (
    asBody(w, h) +
    asFront(s) +
    card(9, 34, 1) +
    card(46.4, 34, 2) +
    seam(57, 1, 57, h - 1) +
    label(68.4, 6.4, 'AS300', { size: 2.4, color: INK, weight: 600, anchor: 'middle' }) +
    (connector === 'mil40'
      ? mil()
      : connector === 'terminal'
        ? springBlock(
            64.3,
            7.8,
            11.7,
            72.4,
            `S/S S/S, ${pairs(decimal('X', di))}, C0 C0, ${pairs(decimal('Y', model.digital_outputs ?? 12))}`,
            { lever: '#6B7277', end: 5.3, size: 1.4, gap: 0.5 },
          )
        : cover(60, 9, w - 63, h - 15, '#434549', 0.9) + vents(63, 20, w - 69, h - 40, 12))
  )
}

/** RJ45 lying on its side; its latch and lamps are at the left or at the right. */
const sideJack = (x: number, y: number, w: number, h: number, link: boolean, latch: 'left' | 'right') =>
  latch === 'left'
    ? group(x + w, y, rj45(0, 0, { link, w: h, h: w }), 90)
    : group(x, y + h, rj45(0, 0, { link, w: h, h: w }), -90)

/** Upright card slot in the middle of an oval finger grip. */
const gripSlot = (cx: number, cy: number, rx: number, length: number) =>
  path(
    `M${cx} ${cy - length / 2}A${rx} ${length * 0.56} 0 0 1 ${cx} ${cy + length / 2}A${rx} ${length * 0.56} 0 0 1 ${cx} ${cy - length / 2}Z`,
    { fill: '#17191C', stroke: '#6B7277', sw: 0.3 },
  ) + cardSlot(cx - 1.5, cy - length / 2 + 0.6, { w: length - 1.2, h: 3, vertical: true })

/** Lamps in one column; the names of the newer modules are at the left of them. */
const ahLamps = (x: number, ys: number[], names: string[], on: Lamps, left = false) =>
  names
    .map((name, i) => {
      const [text, lit, color] = lamp(name, on)
      return (
        led(x, ys[i]!, lit, color, { w: 1.9, h: 1.7, name: text }) +
        label(left ? x - 2 : x + 2, ys[i]! + 0.6, text, { size: 1.7, color: INK, anchor: left ? 'end' : 'start' })
      )
    })
    .join('')

/** The switches and buttons of the CPUs are behind the upper door. */
const ah500: Template = ({ w, h, model, lamps, param }) => {
  const network = param<string>('network', 'ethernet')
  const motion = param<string>('kind', 'cpu') === 'motion'
  const door = motion ? 25.5 : network === 'redundant' ? 47 : 37
  const jackLabel = (x: number, y: number, text: string) =>
    label(x, y, text, { size: 1.7, color: INK, rotate: -90, anchor: 'middle' })
  const com = (y: number, text: string) =>
    jackLabel(4.8, y + 15.5, text) + dsub(7.4, y, 9, { vertical: true, length: 31 })
  // Mini USB behind a small flap, the card slot below it.
  const right = () =>
    cover(24, 41.6, 13.4, 25, '#43464B', 0.6) +
    usb(28.6, 45.4, 'mini', true) +
    label(30.7, 60.6, 'USB', { size: 2, color: INK, anchor: 'middle' }) +
    path('M29.6 43H31.8L30.7 44.4Z', { fill: INK }) +
    label(30.8, 72.8, 'SD', { size: 2, color: INK, anchor: 'middle', weight: 700 }) +
    gripSlot(30.8, 89.4, 7.4, 28)
  const lower = () => {
    if (motion)
      return (
        box(7, 26.8, 10.6, 44, { fill: '#B4BBBF', r: 0.6, stroke: '#000000', sw: 0.25 }) +
        each(2, (i) => disc(12.3, i ? 67.6 : 30, 1.4, { fill: '#8C959B', stroke: '#000000', sw: 0.2 })) +
        // No page shows at which end pin 1 is, so the pins are not told apart.
        part(
          'terminals',
          box(9.3, 34.4, 6, 28.8, { fill: '#0F1112', r: 0.8, stroke: '#7E878D', sw: 0.4 }) +
            box(11.6, 36.4, 1.4, 24.8, { fill: '#C9A24A', opacity: 0.8 }),
          'CN1',
        ) +
        jackLabel(5.2, 48.8, 'CN1') +
        usb(22.8, 29.6, 'mini', true) +
        label(28.4, 34.2, 'USB', { size: 1.6, color: INK }) +
        ovalSwitch(23.3, 44.6, lamps, 0.74) +
        label(23.3, 50, 'STOP  RUN', { size: 1.6, color: INK, anchor: 'middle' }) +
        gripSlot(25.4, 59, 5, 16) +
        label(25.4, 69.4, 'Micro SD', { size: 1.5, color: INK, anchor: 'middle' }) +
        box(12.8, 71.2, 15.2, 34, { fill: '#1B1D20', r: 0.5, stroke: '#000000', sw: 0.25 }) +
        sideJack(13.4, 71.8, 14, 16, false, 'left') +
        sideJack(13.4, 88.6, 14, 16, lamps.link, 'left') +
        jackLabel(10.4, 79.6, 'EtherCAT') +
        jackLabel(10.4, 96.6, 'Ethernet')
      )
    if (network === 'redundant')
      return (
        box(8.8, 48.8, 6.9, 28.8, { fill: '#2F5E38', r: 0.5, stroke: '#17301C', sw: 0.25 }) +
        screw(12.2, 51.4, 1.7) +
        screw(12.2, 75, 1.7) +
        part(
          'terminals',
          box(8, 54, 7.7, 18.4, { fill: MINT, r: 0.4, stroke: '#2E5B35', sw: 0.25 }) +
            each(5, (i) =>
              contact(
                i,
                box(8.6, 54.8 + i * 3.6, 2.6, 2.4, { fill: '#1F3B25', r: 0.3 }) +
                  disc(13.4, 56 + i * 3.6, 1.35, { fill: '#B9C1BD', stroke: '#2E5B35', sw: 0.2 }),
              ),
            ),
          'COM',
        ) +
        ['D-', 'D+', 'SG', 'RX', 'TX']
          .map((name, i) => label(6.8, 56.6 + i * 3.6, name, { size: 1.7, color: INK, anchor: 'end' }))
          .join('') +
        // Cage for the optical transceiver of the synchronisation.
        part(
          'connector',
          box(4.7, 83.4, 10.8, 15.8, { fill: '#AEB6BB', r: 0.4, stroke: '#000000', sw: 0.25 }) +
            box(6.2, 85, 7.8, 12.6, { fill: '#0C0F11', r: 0.3 }) +
            box(9.4, 87, 1.8, 8.6, { fill: '#5A6268', r: 0.3 }),
          'SYNC',
        ) +
        label(10, 102.6, 'SYNC', { size: 1.8, color: INK, anchor: 'middle' }) +
        sideJack(18.6, 71.8, 14.4, 16.6, lamps.link, 'left') +
        sideJack(18.6, 88.6, 14.4, 16.6, lamps.link, 'left') +
        jackLabel(36.6, 88.6, 'Ethernet')
      )
    if (network === 'serial') return com(39.2, 'COM2') + com(73, 'COM1') + right()
    return (
      label(13.8, 43.8, 'Ethernet', { size: 1.8, color: INK, anchor: 'middle' }) +
      sideJack(6.1, 45.4, 15.5, 18.4, lamps.link, 'right') +
      label(13.6, 70.6, 'COM', { size: 1.8, color: INK, anchor: 'middle' }) +
      dsub(7.4, 72.6, 9, { vertical: true, length: 31 }) +
      right()
    )
  }
  return (
    housing(0, 0, w, h, '#2F3235', 1.2) +
    cover(0.6, 0.6, w - 1.2, door - 1, '#3B3E42', 0.8) +
    box(w - 8, 0.6, 6.6, 2.2, { fill: '#5C6267', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    box(0.6, door + 0.4, w - 1.2, h - door - 1, { fill: '#35383C', r: 0.8, stroke: '#0B0F12', sw: 0.25 }) +
    label(2, 4.6, model.name.replace(/^AH(CPU|(?=10))/, '$1'), {
      size: motion ? 2.9 : 2.7,
      color: '#FFFFFF',
      weight: 600,
      max: w - 11,
    }) +
    (motion
      ? ahLamps(29.4, [7.4, 12, 16.3, 20.6], ['RUN', 'ERROR', 'ETH', 'EtherCAT'], lamps, true)
      : network === 'redundant'
        ? ahLamps(
            29.8,
            [7.4, 10.4, 13.4, 16.4, 19.4, 25.4, 28.4],
            ['RUN', 'ERROR', 'BUS FAULT', 'SYSTEM', 'COM', 'MASTER', 'SYNC'],
            lamps,
            true,
          )
        : ahLamps(
            9.8,
            [9.4, 12.4, 15.4, 18.4, 21.4, 24.4],
            ['RUN', 'ERROR', 'BUS FAULT', 'SYSTEM', ...(network === 'serial' ? ['COM1', 'COM2'] : ['COM'])],
            lamps,
          )) +
    label(2.4, door - 2.2, 'DELTA', { size: 2.3, color: '#B4BABE', weight: 600, spacing: 0.2 }) +
    lower() +
    label(w - 2.4, h - 1.6, 'AH500', { size: 1.9, color: '#B4BABE', weight: 600, anchor: 'end' })
  )
}

// -------------------------------------------------------------------------- AX

const AX = '#45474B'

const axBody = (x: number, w: number, h: number, stripe: number) =>
  housing(x, 0, w, h, AX, 1.4) +
  box(x + 0.4, 0.4, w - 0.8, stripe, { fill: BLUE, r: 1 }) +
  box(x + 0.4, stripe, w - 0.8, 0.5, { fill: '#000000', opacity: 0.3 })

/** Cover that is pulled off to one side. */
const pullCover = (x: number, y: number, w: number, h: number, to: 'left' | 'right') => {
  const [cy, cx] = [y + h / 2, to === 'right' ? x + w - 3 : x + 3]
  const d = to === 'right' ? 2 : -2
  return (
    cover(x, y, w, h, '#4A4C51', 0.8) +
    label(to === 'right' ? cx - 1.4 : cx + 1.4, cy + 0.9, 'PULL', {
      size: 2.4,
      color: '#7D8287',
      anchor: to === 'right' ? 'end' : 'start',
    }) +
    path(`M${cx} ${cy - 1.2}L${cx + d} ${cy}L${cx} ${cy + 1.2}Z`, { stroke: '#7D8287', sw: 0.3 })
  )
}

/** Small lamps of the inputs or outputs in a column, each with its number. */
const axPoints = (x: number, y: number, pitch: number, from: number, count: number, io?: Terminal, left = false) =>
  each(
    count,
    (i) =>
      led(x, y + i * pitch, false, 'green', { w: 1.6, h: 1.4, io: io && [io[0], io[1] + i] }) +
      label(left ? x - 1.5 : x + 1.4, y + i * pitch + 0.6, String(from + i), {
        size: 1.7,
        color: INK,
        anchor: left ? 'end' : 'start',
      }),
  )

const heading = { color: INK, size: 1.9 }

/** The names of the five poles RX TX SG − + with their two brackets. */
const comNames = (x: number, y: number, pitch: number, drop = 0.6) =>
  [
    [0, 2, 'RS-232'],
    [2, 4, 'RS-485'],
  ]
    .map(([a, b, text]) => {
      const [from, to] = [y + (a as number) * pitch + 0.3, y + (b as number) * pitch - 0.3]
      return (
        path(`M${x} ${from}H${x + 1.4}V${to}H${x}`, { stroke: INK, sw: 0.2 }) +
        label(x + 2, (from + to) / 2 + drop, text as string, { size: 1.5, color: INK })
      )
    })
    .join('')

function ax3Narrow({ w, h, model, lamps, param }: Scene) {
  const cut = 55.7
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 8
  // Only the wider ones have the block with the two encoder sockets.
  const encoders = w > 100
  const x = w - 20.4
  const four = (count: number, from: number) => Array.from({ length: count }, (_, i) => from + i)
  return (
    housing(cut - 2, 0.8, w - cut + 2, h - 1.6, '#3D3F43', 1.2) +
    line(cut, 7.5, w - 0.6, 7.5, '#000000', 0.3, 0.5) +
    vents(w - 3.6, 8, 3.2, 18, 9) +
    axBody(0, cut, h, 3.4) +
    seam(0.6, 28.2, cut - 0.6, 28.2) +
    lampColumn(4.6, 6, 3.58, ['POWER', 'RUN', 'ERROR', 'BAT. LOW', 'RS-232', 'RS-485'], lamps, {
      color: INK,
      size: 1.6,
    }) +
    label(21, 11.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(cut - 2.6, 11.2, param('model_text', model.name), { size: 2.8, color: INK, weight: 600, anchor: 'end' }) +
    box(35.1, 15.4, 7.6, 9.8, { fill: '#25272A', r: 3.8, stroke: '#5B6166', sw: 0.3 }) +
    modeSwitch(37.2, 17, lamps, { w: 3.4, h: 6.6, fill: '#8C949A', text: false }) +
    label(38.9, 14.6, 'RUN', { size: 1.5, color: INK, anchor: 'middle' }) +
    label(38.9, 27.2, 'STOP', { size: 1.5, color: INK, anchor: 'middle' }) +
    usb(45.4, 18.4, 'mini', true) +
    label(47.4, 17.2, 'USB', { size: 1.5, color: INK, anchor: 'middle' }) +
    springBlock(25, 32.5, 6.8, 26.5, 'RX, TX, SG // -, +', { lever: '#2A2D30', end: 3.4 }) +
    comNames(32.6, 37.9, 3.94, -0.3) +
    label(48.2, 30.8, 'Micro SD', { size: 1.5, color: INK, anchor: 'middle' }) +
    gripSlot(48.2, 39.2, 7.4, 14.4) +
    label(49.2, 49.6, 'EtherCAT', { size: 1.6, color: INK, anchor: 'end' }) +
    sideJack(35.7, 50.4, 13.6, 16.2, false, 'left') +
    sideJack(22.9, 67.2, 13.4, 16.8, lamps.link, 'left') +
    sideJack(36.4, 67.2, 13.4, 16.8, lamps.link, 'right') +
    label(36.4, 86.4, 'Ethernet', { size: 1.6, color: INK, anchor: 'middle' }) +
    label(7.6, 58, 'IN', { size: 1.7, color: INK, anchor: 'middle' }) +
    label(15, 58, 'OUT', { size: 1.7, color: INK, anchor: 'middle' }) +
    axPoints(4, 60.8, 3.25, 0, 8, ['in', 0]) +
    axPoints(8.8, 60.8, 3.25, 8, di - 8, ['in', 8]) +
    axPoints(14, 60.8, 3.25, 0, dq, ['out', 0]) +
    (encoders
      ? seam(81.5, 1.4, 81.5, h - 1.4) +
        label(68.6, 10.8, 'SSI', { ...heading, anchor: 'middle' }) +
        highDsub(68.6, 28, 32, '#2D62BF') +
        highDsub(68.6, 66.1, 32, '#2D62BF') +
        label(68.6, 85.2, 'Encoder', { ...heading, anchor: 'middle' })
      : '') +
    label(x + 5.7, 11.2, 'IN', { ...heading, anchor: 'middle' }) +
    springBlock(
      x,
      12.9,
      11.4,
      40,
      `${four(8, 0)
        .map((i) => `${i} ${i + 8}`)
        .join(', ')}, S/S0 S/S1`,
      { outer: true },
    ) +
    label(x - 0.8, 55.8, 'OUT', { ...heading, anchor: 'end' }) +
    springBlock(
      x,
      55.4,
      11.4,
      25.6,
      `${four(4, 0)
        .map((i) => `${i} ${i + 4}`)
        .join(', ')}, C0 C0`,
      { outer: true },
    )
  )
}

/** AX-332E: a wide body with an Intel processor and one plug for everything. */
function ax3Wide({ w, h, model, lamps, param }: Scene) {
  const cut = 99.9
  const plug = 'TX+ TX-, SG SG, RX+ RX- // A+ A-, B+ B-, Z+ Z-, 0 0, 1 1, 2 2, 3 3, 4 4, 5 5, S/S C0'
  const rule = (x: number, row: number) => line(x, 14.5 + row * 3.4, x + 4.4, 14.5 + row * 3.4, INK, 0.2)
  return (
    housing(cut - 2, 2.2, w - cut + 2, h - 3.2, '#3D3F43', 1.2) +
    line(cut, 9.6, w - 0.6, 9.6, '#000000', 0.3, 0.5) +
    seam(102.7, 2.6, 102.7, h - 1.4) +
    vents(w - 3.8, 10, 3.4, 18.4, 10) +
    axBody(0, cut, h, 3) +
    seam(27.9, 3.6, 27.9, h - 0.8) +
    pullCover(0.8, 5.8, 26, 35.2, 'right') +
    label(1.6, 47.2, 'USB', { size: 2, color: INK }) +
    usb(8, 43.2, 'a') +
    box(7.6, 52.4, 14.8, 30.8, { fill: '#8F989D', r: 0.5, stroke: '#0B0F12', sw: 0.25 }) +
    each(
      2,
      (i) =>
        sideJack(8, 52.8 + i * 15.1, 14, 14.9, lamps.link, 'right') +
        label(4, 62 + i * 14.2, `X${i + 1}`, { size: 2.2, color: INK, anchor: 'middle' }),
    ) +
    label(15, 86.2, 'Ethernet', { size: 2, color: INK, anchor: 'middle' }) +
    label(31, 22.6, 'DELTA', { size: 4.4, color: '#FFFFFF', weight: 600, spacing: 0.5 }) +
    label(cut - 3.2, 22.6, param('model_text', model.name), { size: 3.4, color: INK, weight: 600, anchor: 'end' }) +
    lampColumn(32.4, 43.6, 5.68, ['POWER', 'RUN', 'ERROR', 'BAT.LOW', 'FB1', 'FB2'], lamps, { color: INK, size: 2 }) +
    springBlock(111.8, 8.8, 11.8, 52.8, plug, { outer: true, end: 4.4 }) +
    rule(106.8, 2.65) +
    rule(106.8, 5.65) +
    rule(124.2, 2.65) +
    rule(124.2, 5.65) +
    label(107.6, 50.8, 'IN', { size: 1.5, color: INK, anchor: 'end' }) +
    label(130, 36, 'IN', { size: 1.7, color: INK, anchor: 'middle' }) +
    axPoints(130.4, 38.4, 2.7, 0, model.digital_inputs ?? 6, ['in', 0], true) +
    label(130, 60, 'OUT', { size: 1.7, color: INK, anchor: 'middle' }) +
    axPoints(130.4, 62.4, 2.7, 0, model.digital_outputs ?? 6, ['out', 0], true) +
    sideJack(108.2, 66, 13.8, 16.2, false, 'right') +
    label(115, 85, 'EtherCAT', { size: 1.8, color: INK, anchor: 'middle' })
  )
}

const ax3: Template = (s) => (s.param<string>('body', 'narrow') === 'wide' ? ax3Wide(s) : ax3Narrow(s))

/** The supply plug is on the left side. */
const axC: Template = ({ w, h, model, lamps }) => {
  const decimals = (from: number) => `${String(from).padStart(2, '0')} ${String(from + 1).padStart(2, '0')}`
  const evens = (count: number) => Array.from({ length: count }, (_, i) => decimals(2 * i)).join(', ')
  const plug = `485+ 485-, SG SG // A+ A-, B+ B-, Z+ Z-, EMG+ EMG-, S/S S/S, ${evens(8)}, C0 C0, ${evens(4)}`
  const bracket = (x: number, from: number, to: number, d: number) =>
    path(`M${x + d} ${from}H${x}V${to}H${x + d}`, { stroke: INK, sw: 0.2 })
  const row = (i: number) => 18.3 + i * 3.53
  return (
    axBody(0, w, h, 3.4) +
    seam(39, 3.8, 39, h - 0.6) +
    label(2.8, 10, 'DELTA', { size: 2.9, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(37.6, 9.8, model.name, { size: 2.6, color: INK, weight: 600, anchor: 'end' }) +
    box(21.6, 11.8, 7.2, 3.8, { fill: '#2A2D30', r: 1.8, stroke: '#6A7076', sw: 0.25 }) +
    modeSwitch(22.4, 12.5, lamps, { w: 5.6, h: 2.4, text: false }) +
    label(20.4, 14.4, 'STOP', { size: 1.8, color: INK, anchor: 'end' }) +
    label(30.4, 14.4, 'RUN', { size: 1.8, color: INK }) +
    lampColumn(3.8, 20.3, 4.6, ['POWER', 'RUN', 'ERROR', 'FB1'], lamps, { color: INK, size: 2 }) +
    label(27.6, 20.6, 'Micro SD', { size: 1.9, color: INK, anchor: 'middle' }) +
    gripSlot(27.4, 28.2, 4.6, 13.4) +
    box(14.8, 39.3, 14.8, 33.3, { fill: '#8F989D', r: 0.5, stroke: '#0B0F12', sw: 0.25 }) +
    each(
      2,
      (i) =>
        sideJack(15.2, 39.8 + i * 16.2, 14, 16, lamps.link, 'left') +
        label(31.4, 48.6 + i * 17.6, String(i + 1), { size: 2, color: INK, anchor: 'middle' }),
    ) +
    bracket(12.6, 48, 64, 1.4) +
    label(1, 56.8, 'Ethernet', { size: 2, color: INK, max: 11 }) +
    sideJack(15.2, 76.4, 14, 16.4, false, 'left') +
    label(1, 85.4, 'EtherCAT', { size: 2, color: INK }) +
    label(53.4, 10.8, 'GPIO', { size: 2.2, color: INK, anchor: 'middle' }) +
    springBlock(46.6, 12.6, 13.8, 80.8, plug, { outer: true, end: 5.1, size: 1.7 }) +
    [
      [7, 14, 'IN'],
      [16, 19, 'OUT'],
    ]
      .map(([a, b, text]) => {
        const [from, to] = [row(a as number) - 1, row(b as number) + 1]
        const turned = { size: 1.7, color: INK, rotate: -90, anchor: 'middle' as const }
        return (
          bracket(41.6, from, to, 0.8) +
          bracket(65.2, from, to, -0.8) +
          label(41.2, (from + to) / 2, text as string, turned)
        )
      })
      .join('') +
    label(68.6, 8.4, 'IN', { size: 1.8, color: INK, anchor: 'middle' }) +
    axPoints(68.8, 10.6, 3.03, 0, model.digital_inputs ?? 16, ['in', 0]) +
    label(68.8, 62.9, 'OUT', { size: 1.8, color: INK, anchor: 'middle' }) +
    axPoints(68.8, 65.1, 3.03, 0, model.digital_outputs ?? 8, ['out', 0])
  )
}

/** Upright USB 3.0 socket with its blue tongue. */
const usb3 = (x: number, y: number) => usb(x, y, 'a', true) + box(x + 1.4, y + 2.1, 1.4, 8.8, { fill: '#2F7DE1' })

const hdmi = (x: number, y: number) =>
  part(
    'hdmi',
    path(`M${x} ${y}H${x + 5.4}V${y + 11.6}L${x + 4} ${y + 14.6}H${x + 1.4}L${x} ${y + 11.6}Z`, {
      fill: '#B4BBBF',
      stroke: '#000000',
      sw: 0.25,
    }) + box(x + 2.1, y + 2, 1.2, 10, { fill: PIT }),
  )

const ax8: Template = ({ w, h, lamps, param }) => {
  const upright = { size: 1.8, color: INK, rotate: -90, anchor: 'middle' as const }
  const bracket = (x: number, from: number, to: number) =>
    path(`M${x + 1.6} ${from}H${x}V${to}H${x + 1.6}`, { stroke: INK, sw: 0.25 })
  const power = 'FG 24V, FG GND'

  if (param<string>('generation', 'p0') === 'e30') {
    // Seen from the front the heat sink and its dark cover stand at the left.
    const face = 28.4
    const plug = '485+ 485-, SG SG // X0 X1, X2 X3, X4 X5, X6 X7, Y0 Y1, Y2 Y3, VCC GND'
    return (
      housing(0, 0.6, face, h - 1.2, '#6C7073', 2) +
      line(0.6, 11.4, 16, 10.6, '#000000', 0.3, 0.4) +
      line(0.6, h - 11.4, 16, h - 10.6, '#000000', 0.3, 0.4) +
      each(2, (i) => box(12, 25 + i * 80, 2.4, 9, { fill: '#5A5E61', r: 0.6, stroke: '#2E3134', sw: 0.2 })) +
      box(16, 0.6, face - 16, h - 1.2, { fill: '#2B2D30' }) +
      axBody(face, w - face, h, 3.8) +
      label(31.8, 11, 'DELTA', { size: 3.2, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
      label(33.6, 24.6, 'SD', { size: 1.6, color: INK, anchor: 'middle' }) +
      label(33.6, 27, 'CARD', { size: 1.6, color: INK, anchor: 'middle' }) +
      gripSlot(39.6, 25.8, 5.8, 25.4) +
      disc(34.9, 36.6, 0.6, { fill: PIT, stroke: '#6B7277', sw: 0.2 }) +
      lampColumn(46, 15, 5.05, ['PWR', 'RUN', 'ERR', 'FB1', 'SD'], lamps, { color: INK, size: 1.7 }) +
      label(33.6, 51.8, 'HDMI', { size: 1.8, color: INK, anchor: 'middle' }) +
      hdmi(39, 43.6) +
      label(32.3, 79.4, 'GLAN', { size: 1.6, color: INK, anchor: 'middle' }) +
      bracket(35.2, 72, 86) +
      box(37.9, 65.4, 13, 27, { fill: '#8F989D', r: 0.5, stroke: '#0B0F12', sw: 0.25 }) +
      each(
        2,
        (i) =>
          sideJack(38.2, 65.7 + i * 13.3, 12.4, 13.1, lamps.link, 'left') +
          label(36.9, 69.6 + i * 19, String(i + 1), { size: 1.6, color: INK, anchor: 'middle' }),
      ) +
      label(32.6, 116.8, 'USB', { size: 1.8, color: INK, anchor: 'middle' }) +
      bracket(35.2, 106, 126) +
      each(4, (i) => usb3(38.6 + (i % 2) * 8.6, 99.8 + Math.floor(i / 2) * 19.8)) +
      springBlock(57.5, 5, 14.2, 57, plug, { end: 5.4 }) +
      springBlock(57.5, 69, 14.2, 19.6, power, { end: 5 }) +
      box(56.8, 97.4, 18.4, 38, { stroke: INK, sw: 0.25, r: 0.4 }) +
      box(62.6, 96.4, 6.8, 2, { fill: AX }) +
      label(66, 98, 'ECAT', { size: 1.8, color: INK, anchor: 'middle' }) +
      each(
        2,
        (i) =>
          sideJack(60, 99.4 + i * 19.8, 12.8, 14.6, false, 'right') +
          label(58.4, 107.4 + i * 19.8, String(i + 1), { size: 1.6, color: INK, anchor: 'middle' }),
      )
    )
  }
  const plug =
    'TX+ TX-, GND GND, RX+ RX- // A+ A-, B+ B-, Z+ Z-, X0 Y0, X1 Y1, X2 Y2, X3 Y3, X4 Y4, X5 Y5, X6 Y6, X7 Y7, VCC GND'
  return (
    axBody(0, w, h, 4.2) +
    box(0.4, 0.6, 3.8, h - 1.2, { fill: '#BFC5C8', r: 1 }) +
    seam(4.4, 0.8, 4.4, h - 0.8) +
    label(8, 11, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(9.4, 25.2, 'SD', { size: 1.7, color: INK, anchor: 'middle' }) +
    label(9.4, 27.4, 'CARD', { size: 1.7, color: INK, anchor: 'middle' }) +
    gripSlot(16.4, 26, 6.6, 25) +
    lampColumn(22.8, 15.6, 5.1, ['PWR', 'RUN', 'ERR', 'FB1', 'FB2'], lamps, { color: INK, size: 1.6 }) +
    hdmi(15.6, 44.4) +
    label(11, 52.4, 'HDMI', { size: 1.7, color: INK, anchor: 'middle' }) +
    label(8, 79.8, 'GLAN', upright) +
    bracket(10, 73, 86) +
    each(
      2,
      (i) =>
        sideJack(15, 66.4 + i * 13.4, 12.4, 13.2, lamps.link, 'left') +
        label(12.8, 73.8 + i * 13.2, String(i + 1), { size: 1.6, color: INK, anchor: 'middle' }),
    ) +
    label(8, 117, 'USB', upright) +
    bracket(10, 107, 127) +
    each(4, (i) => usb(15.6 + (i % 2) * 8, 100.8 + Math.floor(i / 2) * 19.6, 'a', true)) +
    springBlock(34.4, 5.2, 13.8, 89.4, plug, { end: 4.6, size: 1.5, gap: 0.4 }) +
    springBlock(34.4, 98, 13.8, 20.4, power, { end: 5, size: 1.5, gap: 0.4 }) +
    label(34.6, 128, 'ECAT', { size: 1.5, color: INK, anchor: 'end' }) +
    sideJack(36.2, 120.4, 12.4, 13.4, false, 'left')
  )
}

/** CPU of the AX-5: sockets in two steps at the left, inputs and outputs at the right. */
const ax5Cpu: Template = ({ w, h, model, lamps }) => {
  const cut = 93.9
  const jacks = [
    // In the order of the port list of the library.
    [2.6, 84, 'Ethernet X1'],
    [24.6, 84, 'Ethernet X2'],
    [2.6, 49.6, 'EtherCAT'],
    [24.6, 49.6, 'CAN'],
  ] as const
  const block = (x: number) =>
    box(x + 2, 26.4, 7, 3, { fill: '#2A2D30', r: 0.8, stroke: '#000000', sw: 0.2 }) +
    box(x + 2, 96.6, 7, 2.4, { fill: '#2A2D30', r: 0.6, stroke: '#000000', sw: 0.2 }) +
    part(
      'terminals',
      box(x, 28.6, 11, 68.6, { fill: '#17191B', r: 0.5, stroke: '#000000', sw: 0.25 }) +
        line(x + 5.5, 29, x + 5.5, 96.8, '#3A3E42', 0.25) +
        each(16, (i) => {
          const [cx, cy] = [x + 2.9 + (i % 2) * 5.3, 33.6 + Math.floor(i / 2) * 7.9]
          return contact(
            i,
            box(cx - 1.4, cy - 1.4, 2.8, 2.6, { fill: ORANGE, r: 0.3, stroke: '#6B3110', sw: 0.15 }) +
              disc(cx, cy + 3, 1.6, { fill: '#050606', stroke: '#5A6166', sw: 0.2 }),
          )
        }),
    ) +
    each(16, (i) =>
      label(x + (i % 2 ? 10.6 : 0.4), 39.2 + Math.floor(i / 2) * 7.9, String(Math.floor(i / 2)), {
        size: 1.5,
        color: INK,
        anchor: i % 2 ? 'end' : 'start',
      }),
    )
  return (
    housing(cut - 2, 3.4, w - cut + 2, h - 4.2, '#3D3F43', 1) +
    box(119.8, 3.6, w - 120.2, h - 4.6, { fill: '#6A6E72', r: 0.6, stroke: '#26282B', sw: 0.25 }) +
    axBody(0, cut, h, 2.6) +
    seam(55.8, 0.6, 55.8, h - 0.6) +
    pullCover(0.6, 3.6, 22.6, 40.4, 'right') +
    label(25.4, 8.6, 'DELTA', { size: 3.2, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(54, 8.4, model.name, { size: 2.5, color: INK, weight: 600, anchor: 'end' }) +
    springBlock(31.4, 11.4, 7.2, 29, 'RX, TX, SG // -, +', { lever: '#2A2D30', end: 5, side: 'right', size: 1.9 }) +
    comNames(43.4, 18.2, 3.8) +
    // The body steps back below the sockets.
    each(
      2,
      (i) =>
        box(0.5, 48.4 + i * 30.4, 45.7, i ? 20.6 : 15.8, { fill: '#33353A' }) +
        line(0.5, 48.4 + i * 30.4, 46.2, 48.4 + i * 30.4, '#000000', 0.3, 0.6),
    ) +
    box(0.5, 64.2, 45.7, 14.6, { fill: '#5B5E63' }) +
    line(46.2, 48.4, 46.2, 99.4, '#000000', 0.3, 0.6) +
    jacks
      .map(
        ([x, y, name]) =>
          sideJack(x, y, 14.4, 12.6, lamps.link && name.startsWith('Ethernet'), 'left') +
          label(x + 7.2, y - 2, name, { size: 1.8, color: INK, anchor: 'middle' }),
      )
      .join('') +
    lampColumn(
      68.6,
      4.4,
      2.56,
      ['RUN', 'ERROR', 'BUS FAULT', 'RS-232 TX', 'RS-232 RX', 'RS-485 TX', 'RS-485 RX', 'SD'],
      lamps,
      { color: INK, size: 1.6 },
    ) +
    pullCover(57.4, 28, 36.2, 68.6, 'left') +
    each(2, (i) => axPoints(98.2 + i * 5.7, 7.4, 2.4, 0, 8)) +
    lampColumn(109.6, 7.4, 2.4, ['PWR', 'ERR'], lamps, { color: INK, size: 1.6 }) +
    block(97.2) +
    block(108.4)
  )
}

/** One 12 mm slice of the distributed inputs and outputs. */
const ax5: Template = ({ w, h, lamps }) => {
  const poles = 9
  return (
    railClip(w * 0.2, -1.6, w * 0.6) +
    railClip(w * 0.2, h - 0.6, w * 0.6) +
    housing(0, 0, w, h, AX, 1) +
    box(0.4, 0.4, w - 0.8, 3.4, { fill: BLUE, r: 0.8 }) +
    led(w / 2, 7, lamps.power, 'green', { w: 2.4, h: 1.4 }) +
    recess(1.8, 10, w - 3.6, 25, '#1C1E20') +
    each(16, (i) => led(w * (i % 2 ? 0.66 : 0.34), 13 + Math.floor(i / 2) * 2.8, false, 'green', { w: 1.8, h: 1.2 })) +
    seam(0.6, 37.6, w - 0.6, 37.6) +
    each(2, (c) => springColumn(c ? w / 2 : 1.2, 39.6, w / 2 - 1.2, h - 43, poles, { mirror: c === 1 }))
  )
}

export const delta: Record<string, Template> = {
  'delta-dvp-ss2': ss2,
  'delta-dvp-sa2': sa2,
  'delta-dvp-sx2': sx2,
  'delta-dvp-se': se,
  'delta-dvp-se2': se2,
  'delta-dvp-sv2': sv2,
  'delta-dvp-sx3': sx3,
  'delta-dvp-sv3': sv3,
  'delta-dvp-es2': es2,
  'delta-dvp-ex2': es2,
  'delta-dvp-ec5': ec5,
  'delta-dvp-es3': es3,
  'delta-dvp-eh3': eh3,
  'delta-dvp-mc': mc,
  'delta-dvp-pm': pm,
  'delta-as200': as200,
  'delta-as300': as300,
  'delta-ah500': ah500,
  'delta-ax3': ax3,
  'delta-ax-c': axC,
  'delta-ax8': ax8,
  'delta-ax5': ax5,
  'delta-ax5-cpu': ax5Cpu,
}
