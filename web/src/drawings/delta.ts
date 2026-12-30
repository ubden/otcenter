import type { Model } from '../api/types.ts'
import {
  box,
  cardSlot,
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
}

/** Status lamps in a column, each in its own small black window. */
const lampColumn = (x: number, y: number, pitch: number, names: string[], on: Lamps, s: LampStyle = {}) =>
  names
    .map((text, i) => {
      const { size = 1.9, color = PRINT, max } = s
      const [name, lit, lens] = lamp(text, on)
      const cy = y + i * pitch
      return (
        box(x - 1.5, cy - 1, 3, 2, { fill: PIT, r: 0.3 }) +
        led(x, cy, lit, s.power && name === 'POWER' ? s.power : lens, { w: 2.2, h: 1.2 }) +
        label(x + 2.4, cy + size * 0.36, name, { size, color, max })
      )
    })
    .join('')

/** RUN/STOP switch. It stands in the middle as long as the mode is not known. */
function modeSwitch(
  x: number,
  y: number,
  on: Lamps,
  s: { w?: number; h?: number; fill?: string; color?: string; size?: number } = {},
) {
  const { w = 3.8, h = 8.6, fill = RED, color = PRINT, size = 1.8 } = s
  const across = w > h
  const at = on.run ? 0 : on.stop ? 1 : 0.5
  const knob = Math.max(w, h) * 0.4
  const travel = Math.max(w, h) - knob - 0.8
  return (
    box(x, y, w, h, { fill: PIT, r: 0.5, stroke: '#7D868C', sw: 0.2 }) +
    (across
      ? // Lying switches of the ES line carry STOP on the left.
        box(x + 0.4 + (1 - at) * travel, y + 0.4, knob, h - 0.8, { fill, r: 0.3 }) +
        label(x + 0.2, y - 0.9, 'STOP', { size, color, anchor: 'middle' }) +
        label(x + w - 0.2, y - 0.9, 'RUN', { size, color, anchor: 'middle' })
      : box(x + 0.4, y + 0.4 + at * travel, w - 0.8, knob, { fill, r: 0.3 }) +
        box(x + 0.4, y + 0.4 + at * travel + knob * 0.42, w - 0.8, 0.4, { fill: '#000000', opacity: 0.3 }) +
        label(x + w / 2, y - 0.8, 'RUN', { size, color, anchor: 'middle' }) +
        label(x + w / 2, y + h + size * 0.72 + 0.8, 'STOP', { size, color, anchor: 'middle' }))
  )
}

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
    disc(cx, cy, r, { fill: '#1A1D1F', stroke: '#000000', sw: 0.2 }) +
    disc(cx, cy, r * 0.84, { fill: '#26292C', stroke: '#8D959A', sw: r * 0.09 }) +
    box(cx - r * 0.18, cy - r * 0.86, r * 0.36, r * 0.34, { fill: '#8D959A' }) +
    pins
      .map(([x, y]) => disc(cx + x * r, cy + y * r, r * 0.09, { fill: '#050606', stroke: '#C9B26A', sw: 0.12 }))
      .join('')
  )
}

/** Blue trimmer with a brass screw, marked 0 and 1. */
const trimmer = (cx: number, cy: number) =>
  box(cx - 2.6, cy - 2.6, 5.2, 5.2, { fill: '#2C63B5', r: 0.5, stroke: '#12294B', sw: 0.2 }) +
  disc(cx, cy, 1.8, { fill: '#C9A24A', stroke: '#5E4614', sw: 0.2 }) +
  group(cx, cy, box(-1.4, -0.22, 2.8, 0.44, { fill: '#5E4614' }), -50) +
  label(cx - 2.4, cy + 4.4, '0', { size: 1.7, color: PRINT, anchor: 'middle' }) +
  label(cx + 2.4, cy + 4.4, '1', { size: 1.7, color: PRINT, anchor: 'middle' })

/** Output type of the model: R relay, T transistor, S PNP or triac. */
const letterTag = (x: number, y: number, text: string, s: { fill?: string; color?: string; w?: number } = {}) => {
  const { fill = '#2B2F33', color = '#FFFFFF', w = 4.4 } = s
  return (
    box(x, y, w, 4.6, { fill, r: 0.4, stroke: '#0B0F12', sw: 0.2 }) +
    label(x + w / 2, y + 3.4, text, { size: 3, color, anchor: 'middle', weight: 700, max: w - 1 })
  )
}

const points = (m: Model) => m.name.match(/\d+/)?.[0] ?? ''
const octal = (letter: string, count: number) => Array.from({ length: count }, (_, i) => letter + i.toString(8))
/** The DVP counts in octal: X10 comes after X7. */
const terminalOf = (name: string): Terminal => [/^[XI]/.test(name) ? 'in' : 'out', Number.parseInt(name.slice(1), 8)]
const chunk = <T>(list: T[], size: number) =>
  Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size))

const inputNames = (count: number) => chunk(octal('X', count), 8).flatMap((x) => ['S/S', ...x])

/** Relay outputs stand in groups with one common, transistor outputs get their supply. */
function outputNames(count: number, letter: string, per = count % 3 ? 2 : 3) {
  const y = octal('Y', count)
  if (letter !== 'R') {
    return count > 8 ? ['UP0', 'ZP0', ...y.slice(0, 8), '•', 'UP1', 'ZP1', ...y.slice(8)] : ['UP', 'ZP', '•', ...y]
  }
  return chunk(y, per).flatMap((x, i) => [...(i % 2 ? ['•'] : []), `C${i}`, ...x])
}

const analogInputs = (count: number) => Array.from({ length: count }, (_, i) => [`V${i}+`, `I${i}+`, `VI${i}-`]).flat()
const analogOutputs = (count: number) => [...Array.from({ length: count }, (_, i) => [`VO${i}`, `IO${i}`]).flat(), 'AG']
/** Terminal names for a printed text such as "4AI/2AO". */
function analogNames(text: string) {
  const count = (kind: string) => Number(text.match(`(\\d)${kind}`)?.[1] ?? 0)
  return [...analogInputs(count('AI')), ...(count('AO') ? analogOutputs(count('AO')) : [])]
}

// ---------------------------------------------------------------- DVP-S, slim

/** Green pluggable screw terminals, one plug per list of names. */
function plugColumn(
  x: number,
  y: number,
  h: number,
  plugs: string[][],
  s: { w?: number; side?: 'left' | 'right'; dots?: boolean; size?: number } = {},
) {
  const { w = 7.2, side = 'left', dots = false, size = 1.9 } = s
  const gap = 1.2
  const pitch = (h - gap * (plugs.length - 1)) / plugs.flat().length
  let top = y
  return plugs
    .map((names) => {
      const at = top
      const length = names.length * pitch
      top += length + gap
      return (
        box(x + 0.3, at + 0.5, w, length, { fill: '#000000', r: 0.4, opacity: 0.2 }) +
        box(x, at, w, length, { fill: MINT, r: 0.4, stroke: '#2E5B35', sw: 0.25 }) +
        box(x + w * 0.52, at + 0.2, 0.4, length - 0.4, { fill: '#2E5B35', opacity: 0.35 }) +
        names
          .map((name, i) => {
            const cy = at + (i + 0.5) * pitch
            const r = Math.min(pitch * 0.33, w * 0.17)
            const mark = side === 'left' ? x - 0.7 : x + w + 0.7
            return (
              (i ? line(x + 0.3, at + i * pitch, x + w - 0.3, at + i * pitch, '#2E5B35', 0.2, 0.7) : '') +
              box(x + w * 0.1, cy - pitch * 0.32, w * 0.34, pitch * 0.64, { fill: '#1F3B25', r: 0.3 }) +
              disc(x + w * 0.76, cy, r, { fill: '#B9C1BD', stroke: '#2E5B35', sw: 0.2 }) +
              line(x + w * 0.76 - r * 0.6, cy + r * 0.4, x + w * 0.76 + r * 0.6, cy - r * 0.4, '#3F4A44', 0.35) +
              label(mark, cy + size * 0.36, name, { size, color: PRINT, anchor: side === 'left' ? 'end' : 'start' }) +
              (dots && /^[XY]/.test(name)
                ? led(side === 'left' ? x + w + 1.4 : x - 1.4, cy, false, 'red', {
                    r: 0.55,
                    off: POINT,
                    io: terminalOf(name),
                  })
                : '')
            )
          })
          .join('')
      )
    })
    .join('')
}

/** Input and output lamps on a dark label: columns of eight with octal numbers. */
function pointMatrix(x: number, y: number, w: number, h: number, di: number, dq: number) {
  const columns = [
    ...chunk(octal('', di), 8).map((names) => ({ names, out: false })),
    ...chunk(octal('', dq), 8).map((names) => ({ names, out: true })),
  ]
  const inputs = Math.ceil(di / 8)
  // On the narrow bodies one column of numbers serves all lamps.
  const shared = w / columns.length < 4.4
  const x0 = x + (shared ? 2.8 : 0.5)
  const step = (x + w - 0.5 - x0) / columns.length
  const pitch = (h - 5) / 8
  const head = (from: number, count: number, text: string) =>
    box(x0 + from * step + 0.3, y + 0.6, count * step - 0.6, 2.8, { fill: '#D9DCDD', r: 0.3 }) +
    label(x0 + (from + count / 2) * step, y + 2.75, text, { size: 2, color: PIT, anchor: 'middle', weight: 700 })
  return (
    box(x, y, w, h, { fill: '#24282B', r: 0.7, stroke: '#0B0F12', sw: 0.2 }) +
    head(0, inputs, 'IN') +
    head(inputs, columns.length - inputs, 'OUT') +
    columns
      .map(({ names, out }, c) => {
        const cx = x0 + (c + 0.5) * step
        return names
          .map((name, i) => {
            const cy = y + 4.9 + i * pitch
            return (
              (shared
                ? c
                  ? ''
                  : label(x + 1.8, cy + 0.6, name, { size: 1.7, color: '#C9CED1', anchor: 'middle' })
                : label(cx - 0.2, cy + 0.6, name, { size: 1.6, color: '#C9CED1', anchor: 'end' })) +
              led(shared ? cx : cx + 1, cy, false, 'red', {
                w: shared ? 1.8 : 1.5,
                h: 1,
                off: POINT,
                io: out ? ['out', (c - inputs) * 8 + i] : ['in', c * 8 + i],
              })
            )
          })
          .join('')
      })
      .join('')
  )
}

/** Off-white body with the two rail clips that stand out at the right. */
const slimBody = (w: number, h: number) =>
  railClip(w * 0.62, -1.6, 7) +
  railClip(w * 0.62, h - 0.6, 7) +
  housing(0, 0, w, h, CREAM, 1.8) +
  box(0.9, 2, 0.35, h - 4, { fill: '#000000', opacity: 0.1 }) +
  box(w - 1.6, 2, 0.35, h - 4, { fill: '#000000', opacity: 0.1 })

/** Fine edge between the lamp side and the terminal side. */
const parting = (x: number, to: number) => line(x, 3.6, x, to, '#000000', 0.3, 0.22)

const upright = (x: number, y: number, text: string, size = 3) =>
  label(x, y, text, { size, color: PRINT, weight: 600, rotate: -90 })

const slimName = (m: Model, series: string) => `DVP-${points(m)}${series}`
/** Plugs have nine poles; poles without a function are marked with a dot. */
const fullPlugs = (names: string[]) => [...names, ...Array<string>((9 - (names.length % 9)) % 9).fill('•')]
const plugNames = (m: Model, letter: string) => ({
  inputs: inputNames(m.digital_inputs ?? 8),
  outputs: fullPlugs(outputNames(m.digital_outputs ?? 6, letter)),
})

/** The 46 mm bodies: two terminal columns and a lamp matrix at the left. */
function slimDouble(s: Scene, series: string, leds: string[]) {
  const { w, h, model, lamps, param } = s
  const { inputs, outputs } = plugNames(model, param('output_letter', 'R'))
  return (
    slimBody(w, h) +
    label(2.6, 5.4, slimName(model, series), { size: 2.4, color: PRINT, weight: 600, max: 15 }) +
    lampColumn(4.4, 8.8, 3, leds, lamps, { size: 1.8 }) +
    pointMatrix(2.4, 21, 15.6, 27, model.digital_inputs ?? 16, model.digital_outputs ?? 12) +
    plugColumn(w - 23.4, 3.6, 69, chunk(fullPlugs(inputs), 9), { w: 6.6, size: 1.8 }) +
    plugColumn(w - 9.2, 3.6, 69, chunk(outputs, 9), { w: 6.6, size: 1.8 }) +
    letterTag(w - 7.4, h - 7.4, param('output_letter', 'R'))
  )
}

const ss2: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const leds = ['POWER', 'RUN', 'ERROR']
  if (param('terminal_columns', 1) > 1) {
    return (
      slimDouble(s, 'SS2', leds) +
      modeSwitch(4.6, 53, lamps, { fill: '#E8E8E2' }) +
      comSocket(12, h - 12) +
      label(19.4, h - 11, 'COM1', { size: 2, color: PRINT })
    )
  }
  const { inputs, outputs } = plugNames(model, param('output_letter', 'R'))
  return (
    slimBody(w, h) +
    lampColumn(3.2, 6, 3.4, leds, lamps, { size: 1.6, max: 5.4 }) +
    modeSwitch(3.4, 27, lamps, { fill: '#E8E8E2' }) +
    upright(6.6, 67, slimName(model, 'SS2')) +
    plugColumn(14.6, 3.6, 66.5, [inputs, outputs], { side: 'right', dots: true, w: 6.4, size: 1.6 }) +
    comSocket(13.4, h - 11.4) +
    label(2.4, h - 4, 'COM1', { size: 1.7, color: PRINT }) +
    letterTag(w - 5.8, h - 6.8, param('output_letter', 'R'), { w: 4 })
  )
}

const sa2: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const letter = param('output_letter', 'R')
  const leds = ['POWER', 'RUN', 'ERROR', 'COM1']
  if (param('terminal_columns', 1) > 1) {
    return (
      slimDouble(s, 'SA2', leds) +
      modeSwitch(4.6, 53, lamps) +
      each(param('potentiometers', 2), (i) => trimmer(6 + i * 8, h - 11)) +
      comSocket(29, h - 8.6, { r: 4.9, frame: '#D3D2CB' })
    )
  }
  const { inputs, outputs } = plugNames(model, letter)
  return (
    slimBody(w, h) +
    lampColumn(4.4, 6, 3.4, leds, lamps) +
    modeSwitch(4, 27, lamps) +
    upright(7.2, 67, slimName(model, 'SA2'), 3.2) +
    parting(16.4, 68) +
    plugColumn(23, 3.6, 66.5, [inputs, outputs], { side: 'right', dots: true }) +
    each(param('potentiometers', 2), (i) => trimmer(12, h - 16 + i * 8.6)) +
    comSocket(26, h - 10, { frame: '#D3D2CB' }) +
    letterTag(2.4, h - 7.2, letter)
  )
}

/** RS-485 terminals of the SE below the terminal columns. */
const rs485Plug = (x: number, y: number, ports: number) =>
  terminals(x, y, ports > 1 ? 5 : 3, {
    pitch: 3.1,
    height: 6.4,
    color: MINT,
    type: 'plug',
  }) + label(x, y - 1, ports > 1 ? 'COM2  COM3' : 'COM2', { size: 1.7, color: PRINT, max: 15 })

const se: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const letter = param('output_letter', 'R')
  const leds = ['POWER', 'RUN', 'ERROR', 'COM1']
  const jack = (x: number) =>
    rj45(x, h - 19, { link: lamps.link, h: 14 }) + label(x, h - 20.2, 'Ethernet', { size: 2, color: PRINT })
  const serial = portCount(model, 'rs485')
  if (param('terminal_columns', 1) > 1) {
    return (
      slimDouble(s, 'SE', leds) +
      modeSwitch(3.6, 52.6, lamps, { h: 7.4 }) +
      usb(9.4, 54, 'mini') +
      label(9.6, 60.6, 'COM1', { size: 1.7, color: PRINT }) +
      jack(3) +
      rs485Plug(23, h - 9, serial)
    )
  }
  const { inputs, outputs } = plugNames(model, letter)
  return (
    slimBody(w, h) +
    lampColumn(4.4, 6, 3.4, leds, lamps) +
    modeSwitch(4, 25, lamps, { h: 8 }) +
    label(3.2, 42, 'COM1', { size: 1.7, color: PRINT }) +
    usb(3, 43, 'mini', true) +
    upright(13.6, 64, slimName(model, 'SE'), 3.2) +
    parting(16.4, 66) +
    plugColumn(23, 3.6, 66.5, [inputs, outputs], { side: 'right', dots: true }) +
    jack(3) +
    rs485Plug(19.6, h - 10.4, serial) +
    letterTag(9.4, 28, letter)
  )
}

/** SX2 and SV2 share the 70 mm body; the SV2 has no USB and no analog column. */
function slim70(s: Scene, o: { series: string; leds: string[]; columns: [string[], string[]] }) {
  const { w, h, model, lamps, param } = s
  const analog = o.columns[0][0]?.startsWith('V')
  return (
    slimBody(w, h) +
    label(3.2, 5.6, slimName(model, o.series), { size: 2.8, color: PRINT, weight: 600, max: 20 }) +
    lampColumn(5, 9.4, 3.3, o.leds, lamps) +
    pointMatrix(
      4,
      30.6,
      model.digital_inputs === 8 ? 14 : 20.4,
      27,
      model.digital_inputs ?? 8,
      model.digital_outputs ?? 6,
    ) +
    (portCount(model, 'usb_mini') ? usb(4, 62.4, 'mini') + label(4.2, 69, 'USB', { size: 1.8, color: PRINT }) : '') +
    modeSwitch(16, 61.6, lamps, { h: 8 }) +
    each(2, (i) => trimmer(8 + i * 8.4, h - 10.6)) +
    comSocket(32, h - 10, { frame: '#D3D2CB' }) +
    label(40, h - 9.2, 'COM1', { size: 2, color: PRINT }) +
    (analog
      ? label(24.4, 5.4, 'A/D', { size: 1.9, color: PRINT, weight: 600 }) +
        label(24.4, 53, 'D/A', { size: 1.9, color: PRINT, weight: 600 })
      : '') +
    plugColumn(34.6, 3.6, 66.5, chunk(o.columns[0], 9)) +
    parting(46.4, 71) +
    plugColumn(w - 11.6, 3.6, 66.5, chunk(o.columns[1], 9)) +
    letterTag(w - 8, h - 8, param('output_letter', 'R'))
  )
}

const sx2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, s.param('output_letter', 'R'))
  return slim70(s, {
    series: 'SX2',
    leds: ['POWER', 'RUN', 'ERROR', 'USB', 'RS-232', 'RS-485'],
    columns: [
      [...analogInputs(4), 'FE', ...analogOutputs(2)],
      [...inputs, ...outputs],
    ],
  })
}

const sv2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, s.param('output_letter', 'R'))
  return slim70(s, {
    series: 'SV2',
    leds: ['POWER', 'RUN', 'ERROR', 'BAT.LOW', 'COM1', 'COM2'],
    columns: [[...inputs, ...analogInputs(s.param('analog_inputs', 0))], outputs],
  })
}

/** SV3, SX3 and SE2: the 80 mm body with Ethernet. */
function slim80(s: Scene, series: string, columns: [string[], string[]]) {
  const { w, h, model, lamps, param } = s
  const jacks = portCount(model, 'ethernet')
  const sd = portCount(model, 'micro_sd') > 0
  const analog = param('analog', false)
  return (
    slimBody(w, h) +
    label(3.4, 5.6, slimName(model, series), { size: 2.8, color: PRINT, weight: 600, max: 22 }) +
    lampColumn(5.4, 9.2, 2.9, ['POWER', 'RUN', 'ERROR', 'USB', 'COM1', 'COM2'], lamps, { size: 1.8 }) +
    modeSwitch(6.6, 29.4, lamps, { h: 7.4 }) +
    pointMatrix(16.4, 28.6, analog ? 13 : 18, 28, model.digital_inputs ?? 16, model.digital_outputs ?? 12) +
    lampColumn(18.6, 60, 3, ['CAN'], lamps, { size: 1.8 }) +
    (sd
      ? cardSlot(7, 42, { w: 13, h: 3, vertical: true }) +
        label(5.4, 55, 'MICRO SD', { size: 1.6, color: PRINT, rotate: -90 }) +
        usb(4.4, 58.4, 'mini') +
        label(4.6, 64.8, 'USB', { size: 1.7, color: PRINT })
      : usb(4.4, 47, 'mini') + label(4.6, 53.4, 'USB', { size: 1.7, color: PRINT })) +
    box(5, h - 22, jacks * 14.6 + 0.8, 16.4, { fill: '#8F989D', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
    each(jacks, (i) => rj45(5.7 + i * 14.6, h - 21.2, { link: lamps.link, h: 14.8 })) +
    label(8.4 + jacks * 14.6, h - 7.4, 'Ethernet', { size: 2, color: PRINT, rotate: -90 }) +
    (analog
      ? label(32.4, 5.4, 'A/D', { size: 1.9, color: PRINT, weight: 600 }) +
        label(32.4, 52, 'D/A', { size: 1.9, color: PRINT, weight: 600 }) +
        label(w - 21, 5.4, 'IN', { size: 1.9, color: PRINT, weight: 600 }) +
        label(w - 21, 40.6, 'OUT', { size: 1.9, color: PRINT, weight: 600 })
      : '') +
    plugColumn(42.4, 3.6, 69, chunk(columns[0], 9)) +
    parting(54.4, 73.6) +
    plugColumn(w - 12, 3.6, 69, chunk(columns[1], 9)) +
    label(44, h - 6, 'DELTA', { size: 2.6, color: '#7C8286', weight: 600, spacing: 0.3 }) +
    letterTag(w - 8.4, h - 9, param('output_letter', 'R'))
  )
}

const sv3: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, s.param('output_letter', 'R'))
  return slim80(s, 'SV3', [inputs, outputs])
}

const se2: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, s.param('output_letter', 'R'))
  return slim80(s, 'SE2', [inputs, outputs])
}

const sx3: Template = (s) => {
  const { inputs, outputs } = plugNames(s.model, s.param('output_letter', 'R'))
  return slim80(s, 'SX3', [
    [...analogInputs(4), 'FE', ...analogOutputs(2)],
    [...inputs, ...outputs],
  ])
}

// ------------------------------------------------------- DVP-E, compact bricks

/**
 * Input and output lamps in rows, eight to a group. Groups stand side by side
 * only when the rows would get too close, and the block keeps to the right.
 * The number in front of a group is that of its first point.
 */
function pointRows(
  x: number,
  y: number,
  w: number,
  h: number,
  di: number,
  dq: number,
  s: { color?: string; off?: string } = {},
) {
  const { color = INK, off = POINT } = s
  const lines = (n: number, side: number) => Math.ceil(Math.ceil(n / 8) / side)
  const most = Math.max(1, Math.floor((w - 5) / 19.4))
  const pitchFor = (side: number) => Math.min((h - 3) / (lines(di, side) + lines(dq, side) + 0.4), 4.6)
  let perLine = 1
  while (perLine < most && pitchFor(perLine) < 3.6) perLine++
  const pitch = pitchFor(perLine)
  const group8 = Math.min((w - 5) / perLine, 29)
  const step = (group8 - 3.4) / 8
  const left = x + w - 5 - perLine * group8
  const block = (count: number, top: number, side: 'in' | 'out') =>
    label(left, top + 0.8, side.toUpperCase(), { size: 2.1, color, weight: 700 }) +
    each(count, (i) => {
      const k = Math.floor(i / 8)
      const gx = left + 5 + (k % perLine) * group8
      const cy = top + Math.floor(k / perLine) * pitch
      return (
        (i % 8 ? '' : label(gx + 2.6, cy + 0.6, (k * 8).toString(8), { size: 1.6, color, anchor: 'end' })) +
        led(gx + 3.4 + (i % 8) * step + step / 2, cy, false, 'red', {
          w: Math.min(step * 0.66, 2.1),
          h: 1.3,
          off,
          io: [side, i],
        })
      )
    })
  return (
    each(perLine * 8, (i) =>
      label(left + 5 + Math.floor(i / 8) * group8 + 3.4 + ((i % 8) + 0.5) * step, y + 1.4, String(i % 8), {
        size: 1.5,
        color,
        anchor: 'middle',
      }),
    ) +
    block(di, y + 3.6, 'in') +
    block(dq, y + 3.6 + (lines(di, perLine) + 0.4) * pitch, 'out')
  )
}

/** Cuts or fills a list of terminal names to the poles of a strip. */
const fill = (names: string[], count: number) => Array.from({ length: count }, (_, i) => names[i] ?? '•')

/** Relay groups of four as on the bricks; transistor models share the layout. */
const brickOutputs = (count: number) => chunk(octal('Y', count), 4).flatMap((y, i) => [`C${i}`, ...y])

interface Brick {
  /** Removed from the strip at the top left, for ports. */
  portZone?: number
  /** Poles of the red power plug at the start of the upper strip. */
  redPlug?: boolean
  top: string[]
  bottom: string[]
}

/** Charcoal ES body: pale removable strips outside, sloped shoulders with wire openings inside. */
function esBody(w: number, h: number, o: Brick) {
  const { portZone = 0 } = o
  const pitch = 5
  const shoulder = 25.5
  const run = (y: number, from: number, names: string[], up: boolean) => {
    const count = Math.floor((w - 14 - from) / pitch)
    const x = from ? 7 + from : (w - count * pitch) / 2
    const inner = up ? y + 11.4 : y - 13
    const list = fill(names, count)
    const plug = up && o.redPlug ? 4 : 0
    const row = (x0: number, some: string[], color: string) =>
      terminals(x0, y, some.length, {
        pitch,
        height: 10.6,
        color,
        names: some,
        nameColor: INK,
        nameSide: up ? 'bottom' : 'top',
      })
    return (
      (plug ? row(x, list.slice(0, plug), '#C5343A') : '') +
      row(x + plug * pitch, list.slice(plug), '#C9CBCC') +
      each(count, (i) =>
        box(x + i * pitch + 0.7, inner + (up ? 4.6 : 2.4), pitch - 1.4, 5.6, { fill: '#17191B', r: 0.5 }),
      )
    )
  }
  return (
    housing(0, 0, w, h, CHAR, 1.6) +
    box(0.5, 11.8, w - 1, shoulder - 11.8, { fill: '#2D2F32' }) +
    box(0.5, h - shoulder, w - 1, shoulder - 11.8, { fill: '#2D2F32' }) +
    seam(0.5, shoulder, w - 0.5, shoulder) +
    seam(0.5, h - shoulder, w - 0.5, h - shoulder) +
    [
      [3.6, 4.6],
      [w - 3.6, 4.6],
      [3.6, h - 4.6],
      [w - 3.6, h - 4.6],
    ]
      .map(([x, y]) => screw(x!, y!, 1.7))
      .join('') +
    run(1, portZone, o.top, true) +
    run(h - 11.6, 0, o.bottom, false)
  )
}

/** Glossy black panel, rounded at the right. */
const gloss = (x: number, y: number, w: number, h: number, stripe = '') => {
  const r = 7
  const d = `M${x + 1} ${y}H${x + w - r}Q${x + w} ${y} ${x + w} ${y + r}V${y + h - r}Q${x + w} ${y + h} ${x + w - r} ${y + h}H${x + 1}Q${x} ${y + h} ${x} ${y + h - 1}V${y + 1}Q${x} ${y} ${x + 1} ${y}Z`
  return (
    path(d, { fill: '#15171A', stroke: '#000000', sw: 0.3 }) +
    path(`M${x + 0.4} ${y + 0.4}H${x + w * 0.42}L${x + w * 0.34} ${y + h - 0.4}H${x + 0.4}Z`, {
      fill: '#FFFFFF',
      opacity: 0.05,
    }) +
    (stripe
      ? path(
          `M${x} ${y + 2.2}V${y + 1}Q${x} ${y} ${x + 1} ${y}H${x + w - r}Q${x + w - 3} ${y} ${x + w - 1.4} ${y + 2.2}Z`,
          { fill: stripe },
        )
      : '')
  )
}

interface EsPanel {
  name: string
  /** Lines in the small frame below the name. */
  size: string[]
  leds: string[]
  tag: string
  stripe?: string
}

function esPanel(s: Scene, w: number, left: number, o: EsPanel) {
  const { h, model, lamps } = s
  const right = Math.min(w * 0.12, 15)
  const pw = w - left - right
  const y = 28.4
  const ph = h - 2 * y
  const nameW = Math.min(pw * 0.32, 34)
  const ledX = left + Math.max(nameW + 5, pw * 0.36)
  const rowsX = ledX + 13
  const half = Math.ceil(o.leds.length / 2)
  // Six or more lamps stand in one column when the pitch allows it.
  const pitch = Math.min((ph - 8) / Math.max(o.leds.length - 1, half), 4.6)
  return (
    gloss(left, y, pw, ph, o.stripe) +
    label(left + 3, y + 10.6, o.name, {
      size: Math.min(4, nameW / 6),
      color: '#FFFFFF',
      weight: 600,
      max: nameW - 4,
    }) +
    box(left + 3, y + 14, Math.min(nameW - 4, 19), 3 + o.size.length * 3.2, {
      stroke: '#AEB4B8',
      sw: 0.3,
      r: 0.5,
    }) +
    o.size
      .map((t, i) =>
        label(left + 4.2, y + 17.6 + i * 3.2, t, { size: 2.3, color: INK, max: Math.min(nameW, 23) - 6.4 }),
      )
      .join('') +
    label(left + 3, y + ph - 3, 'DELTA', { size: 2.6, color: '#9BA2A6', weight: 600, spacing: 0.4 }) +
    lampColumn(ledX, y + 5.2, pitch, o.leds, lamps, { color: INK, size: 1.9, max: 9.4 }) +
    pointRows(rowsX, y + 4, left + pw - rowsX - 3, ph - 7, model.digital_inputs ?? 0, model.digital_outputs ?? 0) +
    letterTag(w - right + (right - 7) / 2, 40, o.tag, { fill: '#E3E5E6', color: PIT, w: 7 })
  )
}

const mains = ['L', 'N', '⏚', '•']
const serialPoles = (m: Model) => [
  '+24V',
  '24G',
  ...(Array(portCount(m, 'rs485')).fill(['D+', 'D-']).flat() as string[]),
]

const es2: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const variant = param<string>('variant', 'standard')
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const analog = param('analog_text', '')
  const side = variant === 'ethernet' ? (w > 180 ? 29 : 20) : 0
  const bw = w - side
  const left = Math.min(bw * 0.25, 36)
  const cx = variant === 'can' ? left * 0.66 : left * 0.52
  const series = analog ? 'EX2' : 'ES2'
  const name = `DVP${points(model)}${series}${variant === 'can' ? '-C' : variant === 'ethernet' ? '-E' : ''}`
  const body =
    esBody(bw, h, {
      top: [...mains, ...inputNames(di).filter((x, i) => !i || x !== 'S/S')],
      bottom: [...serialPoles(model), ...brickOutputs(dq), ...analogNames(analog)],
    }) +
    modeSwitch(cx - 5, 33.4, lamps, { w: 10, h: 4, fill: '#8C949A', color: INK }) +
    comSocket(cx, h * 0.55, { r: 5.6 }) +
    label(cx, h * 0.55 + 8, 'COM1', { size: 1.8, color: INK, anchor: 'middle' }) +
    (variant === 'can'
      ? label(6.6, 32.4, 'CANopen', { size: 1.8, color: INK, max: 8.4, anchor: 'middle' }) +
        plugColumn(3.4, 34, 24, [['', '', '', '', '']], { w: 6.4 })
      : '') +
    esPanel(s, bw, left, {
      name,
      size: [`${di}DI/${dq}DO`, ...(analog ? [analog] : [])],
      leds: ['POWER', 'RUN', 'ERROR', 'COM1', 'COM2', variant === 'can' ? 'CAN' : 'COM3'],
      tag: param('output_letter', 'R'),
    })
  if (!side) return body
  return (
    housing(0, 0, side + 2, h, CHAR, 1.6) +
    vents(4, 6, side - 7, 16, 6) +
    label(side / 2, 32, 'Ethernet', { size: 2.2, color: INK, anchor: 'middle' }) +
    lampColumn(4.6, 37, 3.4, ['LINK'], lamps, { color: INK }) +
    recess((side - 16) / 2, h - 44, 16, 19, '#1C1E20') +
    rj45((side - 14) / 2, h - 41, { link: lamps.link, h: 14 }) +
    group(side, 0, body)
  )
}

const es3: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const variant = param<string>('variant', 'es3')
  const jacks = model.ports
    .filter((p) => p.kind === 'ethernet')
    .flatMap((p) => Array(p.count).fill(p.label) as string[])
  const zone = jacks.length * 16 + 2
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const analog = param('analog_text', '')
  const left = Math.min(w * 0.23, 40)
  const ac = !/11[A-Z]+$/.test(model.name)
  return (
    esBody(w, h, {
      portZone: zone,
      redPlug: true,
      top: [...(ac ? mains : ['24V', '0V', '⏚', '•']), ...inputNames(di).filter((x, i) => !i || x !== 'S/S')],
      bottom: [...serialPoles(model), ...brickOutputs(dq), ...analogNames(analog)],
    }) +
    recess(5.6, 5.4, zone - 0.4, 20.6, '#1C1E20') +
    each(jacks.length, (i) => {
      const text = variant === 'tec' ? (jacks[i] ?? '') : jacks.length > 1 ? String(i + 1) : 'Ethernet'
      return (
        rj45(6.8 + i * 16, 10, { link: lamps.link && text !== 'EtherCAT', h: 14.6, w: 14.6 }) +
        label(14.1 + i * 16, 8.8, text, { size: 2, color: INK, anchor: 'middle', max: 14 })
      )
    }) +
    modeSwitch(6, 33.4, lamps, { w: 9.4, h: 4, fill: '#8C949A', color: INK }) +
    usb(6.4, 42, 'mini') +
    label(6.6, 48.6, 'USB', { size: 1.8, color: INK }) +
    cardSlot(20, 44.4, { w: 14, h: 2.6 }) +
    label(20, 43, 'MICRO SD', { size: 1.8, color: INK, max: 14 }) +
    esPanel(s, w, left, {
      name: `DVP${points(model)}${model.name.includes('EX') ? 'EX3' : 'ES3'}`,
      size: [`${di}DI/${dq}DO`, ...(analog ? [analog] : [])],
      leds: ['POWER', 'RUN', 'ERROR', 'USB', 'COM1', 'COM2', portCount(model, 'can') ? 'CAN' : 'LINK ACT'],
      tag: param('type_text', 'R'),
      stripe: BLUE,
    })
  )
}

/** EC: large blank face, fixed dark screw terminals, lamps and COM1 at the right. */
const ec5: Template = ({ w, h, model, lamps, param }) => {
  const fifth = param<string>('generation', 'ec3') === 'ec5'
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const count = Math.floor((w - 9) / 5)
  const x = (w - count * 5) / 2
  const com2 = portCount(model, 'rs485') ? ['D+', 'D-'] : []
  const lx = w * 0.62
  const row = (y: number, names: string[], up: boolean) =>
    recess(x - 1.4, y - 0.6, count * 5 + 2.8, 10.8, '#1D1F21') +
    terminals(x, y, count, {
      height: 9.6,
      pitch: 5,
      color: '#292C2F',
      names: up ? fill(names, count) : [],
      nameColor: '#C6CBCE',
      nameSide: 'bottom',
    }) +
    // The kit prints above a row too close to the edge of the recess.
    (up
      ? ''
      : fill(names, count)
          .map((name, i) => label(x + (i + 0.5) * 5, y - 1.5, name, { size: 1.9, color: '#C6CBCE', anchor: 'middle' }))
          .join(''))
  return (
    housing(0, 0, w, h, '#4A4D52', 1.4) +
    row(2.4, [...mains.slice(0, 3), ...inputNames(di).filter((n, i) => !i || n !== 'S/S')], true) +
    row(h - 12, ['+24V', '24G', ...com2, ...brickOutputs(dq)], false) +
    box(1, 17.6, w - 2, h - 35.2, { fill: '#54575C', r: 0.8 }) +
    box(1, 17.6, w - 2, 0.5, { fill: '#FFFFFF', opacity: 0.18 }) +
    (fifth ? box(1, h * 0.62, w - 2, 1.6, { fill: BLUE }) : seam(1, h * 0.62, w - 1, h * 0.62)) +
    label(5, 24.6, 'DELTA', { size: 3, color: '#C3C8CB', weight: 600, spacing: 0.4 }) +
    label(5, h * 0.53, `DVP${points(model)}EC`, { size: 5, color: '#FFFFFF', weight: 600, max: w * 0.45 }) +
    lampColumn(lx, 23, 3.8, ['POWER', 'RUN', 'ERROR'], lamps, { color: INK, max: 8 }) +
    pointRows(
      w > 100 ? lx + 12 : lx - 1.6,
      w > 100 ? 20 : 33,
      w > 100 ? w - lx - 15 : w - lx - 2,
      w > 100 ? 33 : 21,
      di,
      dq,
    ) +
    comSocket(w - 11, h * 0.71, { r: 5.4 }) +
    label(w - 18, h * 0.71 + 4.6, 'COM1', { size: 1.9, color: INK, anchor: 'end' }) +
    modeSwitch(w - 31, h * 0.68, lamps, { w: 9.4, h: 3.8, fill: '#B9BFC3', color: INK }) +
    letterTag(5, h - 23.6, param('output_letter', 'R'), { fill: '#E3E5E6', color: PIT })
  )
}

/** Two staggered rows of screws under a smoked lid, as on EH3 and PM. */
function smokedTerminals(y: number, w: number, names: string[], up: boolean) {
  const pitch = 7.6
  const count = Math.floor((w - 19) / pitch)
  const x = (w - (count + 0.5) * pitch) / 2
  const height = 20
  return (
    recess(x - 1.2, y, (count + 0.5) * pitch + 2.4, height, '#3C4145') +
    each(2, (r) =>
      each(count, (i) => {
        const cx = x + (i + 0.5 + r * 0.5) * pitch
        const cy = y + 5.4 + r * 9
        return (
          box(cx - 3.2, cy - 3.9, 6.4, 7.8, { fill: '#575E63', r: 0.4 }) +
          disc(cx, cy, 2.5, { fill: '#C2C8CB', stroke: '#000000', sw: 0.2 }) +
          group(
            cx,
            cy,
            box(-1.7, -0.25, 3.4, 0.5, { fill: '#3C454B' }) + box(-0.25, -1.7, 0.5, 3.4, { fill: '#3C454B' }),
            20,
          )
        )
      }),
    ) +
    box(x - 2, y - 0.6, (count + 0.5) * pitch + 4, height + 1.2, { fill: '#4D565E', r: 1, opacity: 0.5 }) +
    path(`M${x + 4} ${y - 0.4}H${x + w * 0.3}L${x + w * 0.3 - 10} ${y + height + 0.4}H${x - 1.6}V${y + 4}Z`, {
      fill: '#FFFFFF',
      opacity: 0.1,
    }) +
    box(x - 2, y - 0.6, (count + 0.5) * pitch + 4, height + 1.2, { stroke: '#22272B', sw: 0.3, r: 1, opacity: 0.7 }) +
    fill(names, names.length ? count * 2 : 0)
      .map((name, i) =>
        label(x + (i + 1) * (pitch / 2), up ? y + height + 2.7 : y - 1.5, name, {
          size: 1.6,
          color: PRINT,
          anchor: 'middle',
        }),
      )
      .join('')
  )
}

/** Pale EH housing with a hinged door, card cover, lamps and extension cover. */
function ehBody(
  s: Scene,
  o: { text: string; leds: string[]; top: string[]; bottom: string[]; di: number; dq: number; axes?: string[] },
) {
  const { w, h, lamps } = s
  const y = 26.4
  const bh = h - 2 * y
  const door = Math.min(w * 0.16, 24)
  const lx = w * 0.67
  const cardX = door + 4
  const ext = Math.min(w * 0.08, 13)
  return (
    railClip(w * 0.24, h - 0.6, 10) +
    railClip(w * 0.68, h - 0.6, 10) +
    housing(0, 0, w, h, PALE, 1.8) +
    smokedTerminals(2.4, w, o.top, true) +
    smokedTerminals(h - 22.4, w, o.bottom, false) +
    [
      [3.6, 4.4],
      [w - 3.6, h - 4.4],
    ]
      .map(([x, cy]) => disc(x!, cy!, 2.1, { fill: '#565D62', stroke: '#8D959A', sw: 0.5 }))
      .join('') +
    cover(1.8, y, door, bh, '#F0F1EE', 1.2) +
    each(2, (i) => box(1, y + 5 + i * (bh - 14), 1.6, 4, { fill: '#B9BEBE', r: 0.4 })) +
    box(door - 3.4, y + bh / 2 - 5, 3, 10, { fill: '#C9CDCB', r: 1.2, stroke: '#8D959A', sw: 0.2 }) +
    cover(cardX, y, lx - cardX - 4, bh, '#EDEEEB', 1) +
    label(cardX + 3.4, y + 7.4, 'DELTA', { size: 3.4, color: '#5D666C', weight: 600, spacing: 0.4 }) +
    label(lx - 7.4, y + bh - 4, o.text, { size: 3.8, color: PRINT, weight: 600, anchor: 'end', max: lx - cardX - 12 }) +
    box(cardX + 3.4, y + bh - 3, 9, 1.2, { fill: '#C3C8C6', r: 0.4 }) +
    lampColumn(lx, y + 1.4, 3, o.leds, lamps, { max: 8 }) +
    (o.axes
      ? o.axes
          .map((axis, i) => {
            const cy = y + 17 + i * 5.4
            return (
              label(lx - 1.4, cy + 0.8, axis, { size: 2.4, color: PRINT, weight: 700 }) +
              // The state of a single axis is not read, so these are never lit.
              ['READY', 'BUSY'].map((t, k) => lampColumn(lx + 4 + k * 14, cy, 3, [t], DARK)).join('')
            )
          })
          .join('')
      : '') +
    (o.di
      ? pointRows(lx - 1.4, y + 13, w - lx - ext - 2.4, bh - 12.6, o.di, o.dq, { color: PRINT, off: '#9C8784' })
      : '') +
    cover(w - ext - 1.4, y + 3, ext - 0.6, bh - 6, '#E9EAE7', 0.8) +
    path(`M${w - ext * 0.8 - 1.4} ${h / 2 - 3}L${w - ext * 0.3 - 1.4} ${h / 2}L${w - ext * 0.8 - 1.4} ${h / 2 + 3}Z`, {
      fill: '#8D959A',
    })
  )
}

const eh3: Template = (s) => {
  const { model, param } = s
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  return ehBody(s, {
    text: `DVP-${param('points', di + dq)}EH3`,
    leds: ['POWER', 'RUN', 'ERROR', 'BAT.LOW'],
    top: [...mains.slice(0, 3), '+24V', '24G', ...inputNames(di).filter((x, i) => !i || x !== 'S/S')],
    bottom: ['D+', 'D-', 'SG', ...brickOutputs(dq)],
    di,
    dq,
  })
}

const pm: Template = (s) => {
  const text = s.param('model_text', 'DVP-PM')
  const two = text.includes('20')
  return ehBody(s, {
    text,
    leds: ['POWER', 'RUN', 'ERROR', 'BAT.LOW'],
    top: [],
    bottom: [],
    di: two ? 0 : 8,
    dq: two ? 0 : 8,
    axes: two ? ['X', 'Y'] : undefined,
  })
}

// ------------------------------------------------------------------ DVP-MC

/** Upright D-sub with a coloured insert: 9 poles in two rows, 15 in three. */
function subPort(x: number, y: number, w: number, h: number, pins: 9 | 15, insert: string) {
  const rows = pins === 9 ? [5, 4] : [5, 5, 5]
  const top = h * 0.2
  const ih = h - 2 * top
  return (
    box(x, y, w, h, { fill: '#B4BBBF', r: 0.8, stroke: '#000000', sw: 0.25 }) +
    path(
      `M${x + w * 0.16} ${y + top + ih * 0.08}L${x + w * 0.84} ${y + top}V${y + top + ih}L${x + w * 0.16} ${y + top + ih * 0.92}Z`,
      { fill: insert, stroke: '#7E878D', sw: 0.5 },
    ) +
    rows
      .map((count, r) =>
        each(count, (i) =>
          disc(
            x + w * (0.5 + (r - (rows.length - 1) / 2) * 0.2),
            y + h / 2 + (i - (count - 1) / 2) * ((ih * 0.8) / 5),
            Math.min(w * 0.05, 0.65),
            { fill: '#07090A' },
          ),
        ),
      )
      .join('') +
    each(2, (i) =>
      disc(x + w / 2, y + (i ? h - top * 0.5 : top * 0.5), top * 0.3, { fill: '#8C959B', stroke: '#000000', sw: 0.2 }),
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

const mc: Template = ({ w, h, model, lamps, param }) => {
  const ports = param<string[]>('bottom_ports', [])
  const ether = ports.includes('EtherCAT')
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 8
  const names = [...octal('I', di).slice(0, 8), 'S/S', ...octal('I', di).slice(8), '24V', '0V', ...octal('Q', dq)]
  const ty = 21.4
  const th = 64
  const step = 16.4
  const px = 27
  return (
    housing(0, 0, w, h, '#ECEDEB', 1.6) +
    box(0.4, 0.4, w - 0.8, 17.6, { fill: '#141618', r: 1.4 }) +
    path(`M${w * 0.55} 0.6H${w * 0.8}L${w * 0.72} 17.8H${w * 0.47}Z`, { fill: '#FFFFFF', opacity: 0.06 }) +
    label(4, 8, 'DELTA', { size: 2.8, color: '#B9BFC3', weight: 600, spacing: 0.4 }) +
    label(4, 14, `DVP-${points(model)}MC`, { size: 3.4, color: '#FFFFFF', weight: 600, max: 22 }) +
    chunk(['POWER', 'RUN', 'ERR', 'COM', 'CAN', ether ? 'ECAT' : 'MTN'], 3)
      .map((some, i) => lampColumn(33 + i * 13, 5, 4.2, some, lamps, { color: INK, size: 2 }))
      .join('') +
    label(5.6, 22.6, 'COM', { size: 2, color: PRINT }) +
    subPort(5.6, 23.6, 13, 27, 9, '#2D62BF') +
    label(5.6, 55, 'Encoder', { size: 2, color: PRINT }) +
    subPort(5.6, 56, 13, 29, 15, '#6B7378') +
    cover(24.6, 21, 67.2, 66, '#F6F6F4', 1.2) +
    box(30, 26, 24, 2, { fill: '#D4D7D5', r: 0.6 }) +
    seam(79.6, 21.6, 79.6, 86.4) +
    springColumn(97, ty, 13, th, names.length, { names, body: '#74B67C', color: PRINT, size: 1.6 }) +
    names
      .map((name, i) =>
        /^[IQ]/.test(name)
          ? led(84.4, ty + 2.2 + (i + 0.5) * ((th - 4.4) / names.length), false, 'green', {
              w: 2.4,
              h: 1.2,
              off: '#8D959A',
              io: terminalOf(name),
            })
          : '',
      )
      .join('') +
    cardSlot(115.6, 24, { w: 26, h: 3.8, vertical: true }) +
    label(121.8, 39, 'SD', { size: 2.2, color: PRINT }) +
    each(4, (i) => box(114, 57 + i * 5.4, 9.4, 5, { fill: '#8D959A', r: 0.4, stroke: '#30363A', sw: 0.25 })) +
    each(
      4,
      (i) =>
        box(115, 58.2 + i * 5.4, 3, 2.6, { fill: PIT, r: 0.3 }) +
        disc(120.8, 59.5 + i * 5.4, 1.2, { fill: '#D2D7DA', stroke: '#30363A', sw: 0.2 }),
    ) +
    label(118.7, 81.6, '24V DC', { size: 1.8, color: PRINT, anchor: 'middle' }) +
    recess(px - 1.6, h - 20.6, ports.length * step + 1.4, 17.8, '#33383C') +
    ports
      .map(
        (text, i) =>
          label(px + 7 + i * step, h - 17.8, text, { size: 2, color: INK, anchor: 'middle', max: 14.6 }) +
          rj45(px + i * step, h - 16.8, { link: lamps.link && text.startsWith('LAN'), h: 13 }),
      )
      .join('') +
    each(2, (i) => disc(i ? w - 5.4 : 5.4, h - 6, 2.3, { fill: '#5B6267', stroke: '#8D959A', sw: 0.6 }))
  )
}

// ---------------------------------------------------------------- AS and AH500

/** Left part of every AS CPU: lamps, model name, pull-out cover, Ethernet, point lamps. */
function asFront(s: Scene) {
  const { h, model, lamps, param } = s
  const di = model.digital_inputs ?? 0
  const dq = model.digital_outputs ?? 0
  const row = 3.15
  const column = (x: number, count: number, side: 'in' | 'out') =>
    label(x, 33, side.toUpperCase(), { size: 1.9, color: INK, anchor: 'middle', weight: 700 }) +
    each(
      count,
      (i) =>
        led(x + 1.2, 35.6 + i * row, false, 'green', { w: 1.9, h: 1.2, io: [side, i] }) +
        label(x - 0.4, 36.2 + i * row, String(i), { size: 1.6, color: '#C6CBCE', anchor: 'end' }),
    )
  return (
    lampColumn(4.4, 6, 3.7, ['POWER', 'RUN', 'ERROR', 'BAT. LOW', 'COM1', 'COM2'], lamps, {
      color: INK,
      size: 1.8,
      power: 'blue',
    }) +
    label(18, 9.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(18, 25, param('model_text', model.name), { size: 3.1, color: INK, weight: 600, max: 13.6 }) +
    cover(1.8, 30, 18.6, 33.6, '#47494E', 0.9) +
    label(11.1, 37, 'PULL', { size: 2.3, color: '#C6CBCE', anchor: 'middle' }) +
    path('M8.7 39H13.5L11.1 42Z', { fill: '#C6CBCE' }) +
    box(6.4, 58.4, 9.4, 2.2, { fill: '#2C2E31', r: 1 }) +
    label(4.6, h - 21.6, 'Ethernet', { size: 1.9, color: INK }) +
    rj45(4.4, h - 20.6, { link: lamps.link, w: 14.6, h: 15 }) +
    (di ? column(25.4, di, 'in') + column(31, dq, 'out') : vents(23.4, 36, 8, 44, 11)) +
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
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 12
  const analog = param('analog', false)
  const relay = param<string>('output', 'NPN') === 'relay'
  const supply = relay ? ['C0', 'C1'] : ['UP', 'ZP']
  const pole = 20
  const left = ['S/S', ...decimal('X0.', di), ...(analog ? analogInputs(2) : []), 'D+', 'D-']
  const right = ['24V', '0V', 'FE', ...supply, ...decimal('Y0.', dq), ...(analog ? analogOutputs(1) : [])]
  const pad = (names: string[]) => Array.from({ length: pole }, (_, i) => names[i] ?? '•')
  return (
    asBody(w, h) +
    asFront(s) +
    label(w - 4, 9.4, 'AS200', { size: 3.4, color: INK, weight: 600, anchor: 'end' }) +
    label(w - 4, 14.2, `${di}DI ${dq}DO${analog ? ' AIO' : ''}`, { size: 2.1, color: '#B4BABE', anchor: 'end' }) +
    box(36, 17.6, w - 38.4, h - 20.4, { fill: '#2F3134', r: 0.8 }) +
    springColumn(42.6, 19.4, 13, h - 24, pole, { names: pad(left) }) +
    springColumn(w - 18.4, 19.4, 13, h - 24, pole, { names: pad(right) })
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
  const mil = () => {
    const y = 14
    const height = h - 28
    return (
      each(2, (i) =>
        box(62.6, i ? y + height - 0.4 : y - 5, 10.4, 5.4, { fill: '#26282A', r: 1.2, stroke: '#7D868C', sw: 0.25 }),
      ) +
      box(62, y, 11.6, height, { fill: '#0F1112', r: 0.5, stroke: '#7D868C', sw: 0.25 }) +
      box(64.4, y + 2.6, 6.8, height - 5.2, { fill: '#24272A' }) +
      box(61.6, h / 2 - 3, 1.6, 6, { fill: '#24272A' }) +
      each(40, (i) =>
        box(66 + (i % 2) * 2.54 - 0.3, y + 5 + Math.floor(i / 2) * ((height - 10) / 19) - 0.3, 0.7, 0.7, {
          fill: '#D9C27A',
        }),
      ) +
      label(76.4, y + 5.6, '1', { size: 1.8, color: INK }) +
      label(76, y + height - 4.4, '40', { size: 1.8, color: INK })
    )
  }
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
        ? springColumn(64.6, 9, 11.6, h - 14, 24, {
            names: ['S/S', ...decimal('X', di), 'UP', 'ZP', ...decimal('Y', model.digital_outputs ?? 12)],
            size: 1.6,
          })
        : cover(60, 9, w - 63, h - 15, '#434549', 0.9) + vents(63, 20, w - 69, h - 40, 12))
  )
}

const ah500: Template = ({ w, h, model, lamps, param }) => {
  const network = param<string>('network', 'ethernet')
  const motion = param<string>('kind', 'cpu') === 'motion'
  const leds = motion
    ? ['RUN', 'ERROR', 'BUS FAULT', 'ETHERNET', 'ECAT']
    : network === 'redundant'
      ? ['RUN', 'ERROR', 'BUS FAULT', 'SYSTEM', 'MASTER', 'SYNC', 'LINK']
      : ['RUN', 'ERROR', 'BUS FAULT', 'SYSTEM', ...(network === 'serial' ? ['COM1', 'COM2'] : ['COM'])]
  const half = Math.ceil(leds.length / 2)
  const sd = portCount(model, 'sd', 'micro_sd') > 0
  const py = 52
  const jack = (y: number, text: string, on: boolean) =>
    label(w - 11.6, y - 1, text, { size: 1.8, color: INK, anchor: 'middle', max: 15 }) +
    rj45(w - 18.8, y, { link: on, h: 13.4 })
  const serial = (y: number, text: string) =>
    label(w - 19.4, y + 13, text, { size: 1.8, color: INK, rotate: -90, anchor: 'middle' }) +
    dsub(w - 18, y, 9, { vertical: true, length: 25.4 })
  return (
    housing(0, 0, w, h, '#2F3235', 1.2) +
    // Release lever over the module; it hangs in the backplane.
    box(w * 0.3, 0.8, w * 0.4, 3.4, { fill: '#5C6267', r: 0.8, stroke: '#000000', sw: 0.2 }) +
    box(1.6, 5.4, w - 3.2, 8.2, { fill: '#D5D8D9', r: 0.6 }) +
    label(w / 2, 11, model.name, { size: 3.5, color: PIT, weight: 700, anchor: 'middle', max: w - 6 }) +
    recess(1.6, 15, w - 3.2, half * 4.4 + 2.6, '#101214') +
    chunk(leds, half)
      .map((some, i) => lampColumn(4.6 + i * 18.4, 18.4, 4.4, some, lamps, { color: INK, size: 1.8, max: 12.6 }))
      .join('') +
    box(1.6, 36, w - 3.2, h - 42, { fill: '#3B3E42', r: 0.8, stroke: '#0B0F12', sw: 0.25 }) +
    modeSwitch(5, 39.8, lamps, { h: 7.4, color: INK, size: 1.7 }) +
    (motion
      ? ''
      : each(
          2,
          (i) =>
            disc(18 + i * 11, 43, 1.9, { fill: '#C9CED1', stroke: '#000000', sw: 0.25 }) +
            label(18 + i * 11, 47.6, i ? 'RST' : 'CLR', { size: 1.7, color: INK, anchor: 'middle' }),
        )) +
    // Four DIP switches between the card slot and the serial port.
    (network === 'serial' || network === 'ethernet'
      ? box(9.6, py + 17, 8.4, 9, { fill: '#8E2B26', r: 0.4, stroke: '#000000', sw: 0.2 }) +
        each(
          4,
          (i) =>
            box(10.6 + i * 1.8, py + 18.4, 1.1, 4, { fill: '#F2F2F2', r: 0.1 }) +
            label(11.15 + i * 1.8, py + 24.9, String(i + 1), { size: 1.5, color: '#FFFFFF', anchor: 'middle' }),
        )
      : '') +
    (sd
      ? cardSlot(4.4, py + 3, { w: network === 'redundant' ? 14 : 26, h: 3.4, vertical: true }) +
        label(9, py + 5.4, 'SD', { size: 1.8, color: INK })
      : '') +
    (portCount(model, 'usb_mini')
      ? usb(4.4, h - 21, 'mini', true) + label(4.4, h - 10.4, 'USB', { size: 1.8, color: INK })
      : '') +
    (network === 'serial'
      ? serial(py - 2.4, 'COM1') + serial(py + 24.4, 'COM2')
      : network === 'ethernet'
        ? serial(py - 1.6, 'COM') + jack(h - 24, 'Ethernet', lamps.link)
        : network === 'redundant'
          ? jack(h - 24, 'Ethernet', lamps.link) + cover(w - 19, py, 14.6, 24, '#484C50', 0.8)
          : jack(h - 43, 'EtherCAT', false) + jack(h - 24, 'Ethernet', lamps.link) + ioSocket(5, h - 45, 8, 34)) +
    label(3, h - 2, 'DELTA', { size: 2.4, color: '#B4BABE', weight: 600, spacing: 0.2 }) +
    label(w - 3, h - 2, 'AH500', { size: 2.4, color: '#B4BABE', weight: 600, anchor: 'end' }) +
    screw(w / 2, h - 3, 1.7)
  )
}

/** Slim external connector of the motion modules. */
const ioSocket = (x: number, y: number, w: number, h: number) =>
  box(x, y, w, h, { fill: '#B4BBBF', r: 1, stroke: '#000000', sw: 0.25 }) +
  box(x + w * 0.24, y + 2.6, w * 0.52, h - 5.2, { fill: '#0F1112', r: 0.8 }) +
  box(x + w * 0.42, y + 4, w * 0.16, h - 8, { fill: '#C9A24A', opacity: 0.8 })

// -------------------------------------------------------------------------- AX

const AX = '#45474B'

const axBody = (x: number, w: number, h: number, stripe: number) =>
  housing(x, 0, w, h, AX, 1.4) +
  box(x + 0.4, 0.4, w - 0.8, stripe, { fill: BLUE, r: 1 }) +
  box(x + 0.4, stripe, w - 0.8, 0.5, { fill: '#000000', opacity: 0.3 })

const ax3: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const text = param('model_text', model.name)
  if (param<string>('body', 'narrow') === 'wide') {
    const cut = w * 0.76
    return (
      axBody(0, cut, h, 5) +
      housing(cut, 0, w - cut, h, '#3D3F43', 1.4) +
      label(6, 14, 'DELTA', { size: 3.6, color: '#FFFFFF', weight: 600, spacing: 0.4 }) +
      label(cut - 4, 14, text, { size: 3.8, color: INK, weight: 600, anchor: 'end' }) +
      cardSlot(6, 24, { w: 26, h: 3.4 }) +
      label(6, 22.6, 'SD', { size: 2, color: INK }) +
      usb(6.4, 37, 'a') +
      label(6.4, 35.8, 'USB', { size: 2, color: INK }) +
      each(
        2,
        (i) =>
          rj45(6, 48.4 + i * 17.6, { link: lamps.link, w: 14.6 }) +
          label(6, 47.2 + i * 17.6, `LAN${i + 1}`, { size: 2, color: INK }),
      ) +
      lampColumn(39, 40, 4.6, ['PWR', 'RUN', 'ERR', 'LAN1', 'LAN2', 'ECAT', 'COM', 'SD'], lamps, {
        color: INK,
        size: 2,
      }) +
      cover(54, 20, cut - 58, h - 26, '#4C4F54', 1.2) +
      vents(60, 30, cut - 70, h - 46, 9) +
      springColumn(cut + 11, 8, 13, 55, 16, {
        names: ['24V', '0V', 'FE', '', 'D+', 'D-', 'SG', '', 'T+', 'T-', 'R+', 'R-', '', '', '', ''],
      }) +
      label(cut + 17.6, h - 21.6, 'EtherCAT', { size: 2, color: INK, anchor: 'middle' }) +
      rj45(cut + 10.4, h - 20.4, { w: 14.6, h: 14.4 })
    )
  }
  const cut = w * 0.52
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 8
  return (
    axBody(0, w, h, 5) +
    box(cut, 5.4, w - cut - 0.6, h - 6.2, { fill: '#393B3F', r: 1 }) +
    seam(cut, 5.4, cut, h - 0.6) +
    lampColumn(5.4, 10.4, 3.8, ['PWR', 'RUN', 'ERR', 'LAN1', 'LAN2', 'ECAT', 'COM'], lamps, { color: INK }) +
    label(cut - 3, 11.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3, anchor: 'end' }) +
    label(cut - 3, 16.6, text, { size: 3.4, color: INK, weight: 600, anchor: 'end' }) +
    label(23, 21.4, 'SD', { size: 1.8, color: INK }) +
    cardSlot(27, 19.4, { w: 26, h: 2.8 }) +
    usb(44.6, 26, 'mini') +
    label(43.6, 28.8, 'USB', { size: 1.8, color: INK, anchor: 'end' }) +
    springColumn(25, 27, 10, 23, 4, { names: ['24V', '0V', 'FE', ''], side: 'right' }) +
    [
      [40.4, 38.4, 'EtherCAT'],
      [24.4, 69, 'LAN1'],
      [40.4, 69, 'LAN2'],
    ]
      .map(
        ([x, y, name]) =>
          rj45(x as number, y as number, { link: lamps.link && name !== 'EtherCAT', w: 14.6, h: 14 }) +
          label((x as number) + 7.3, (y as number) - 1.1, name as string, { size: 1.9, color: INK, anchor: 'middle' }),
      )
      .join('') +
    pointMatrix(3.4, 53, 17.4, 31, di, dq) +
    each(
      2,
      (i) =>
        subPort(cut + 6, 13 + i * 36, 13.4, 31, i ? 9 : 15, '#2D62BF') +
        label(cut + 12.7, 11.6 + i * 36, i ? 'COM' : 'ENC', { size: 1.9, color: INK, anchor: 'middle' }),
    ) +
    springColumn(w - 16.6, 9, 13, 46, di + 1, { names: ['S/S', ...octal('I', di)] }) +
    springColumn(w - 16.6, 56, 13, 28, dq + 2, { names: ['24V', '0V', ...octal('Q', dq)] })
  )
}

const axC: Template = ({ w, h, model, lamps }) => {
  const jacks = [
    [38.6, 'LAN1'],
    [54, 'LAN2'],
    [75, 'EtherCAT'],
  ] as const
  return (
    axBody(0, w, h, 5.6) +
    label(5, 12.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(w - 4, 12.4, model.name, { size: 3.2, color: INK, weight: 600, anchor: 'end' }) +
    lampColumn(5.4, 18, 4, ['PWR', 'RUN', 'ERR', 'ECAT', 'COM'], lamps, { color: INK }) +
    cardSlot(7, 44, { w: 26, h: 3.2, vertical: true }) +
    label(5.4, 57, 'SD', { size: 1.9, color: INK, rotate: -90, anchor: 'middle' }) +
    box(16.4, 37.6, 15.8, 30.4, { fill: '#8F989D', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
    jacks
      .map(
        ([y, name]) =>
          rj45(17, y, { link: lamps.link && name !== 'EtherCAT', w: 14.6, h: 13.4 }) +
          label(15.2, y + 6.7, name, { size: 1.8, color: INK, rotate: -90, anchor: 'middle' }),
      )
      .join('') +
    box(43.4, 15.6, 20, h - 21, { fill: ORANGE, r: 1, stroke: '#6B3110', sw: 0.25 }) +
    springColumn(44.2, 16, 9, h - 22, 16, {
      gap: 1.6,
      names: ['24V', '0V', 'FE', '', 'D+', 'D-', 'SG', '', ...octal('I', 8)],
    }) +
    springColumn(53.6, 16, 9, h - 22, 16, {
      mirror: true,
      side: 'right',
      gap: 1.6,
      names: ['24V', '0V', 'FE', '', 'D+', 'D-', 'SG', '', ...octal('Q', 8)],
    })
  )
}

/** USB 3.0 socket with its blue tongue. */
const usb3 = (x: number, y: number) => usb(x, y, 'a') + box(x + 2.1, y + 3, 8.8, 1.4, { fill: '#2F7DE1' })

const hdmi = (x: number, y: number) =>
  path(`M${x} ${y}H${x + 5.4}V${y + 11.6}L${x + 4} ${y + 14.6}H${x + 1.4}L${x} ${y + 11.6}Z`, {
    fill: '#B4BBBF',
    stroke: '#000000',
    sw: 0.25,
  }) + box(x + 2.1, y + 2, 1.2, 10, { fill: PIT })

const ax8: Template = ({ w, h, model, lamps, param }) => {
  const leds = ['PWR', 'RUN', 'ERR', 'FB1', 'FB2']
  const note = (x: number, y: number, text: string) =>
    label(x, y, text, { size: 1.8, color: INK, rotate: -90, anchor: 'middle' })
  const encoder = (sign: string) => [`TX${sign}`, 'GND', `RX${sign}`, `A${sign}`, `B${sign}`, `Z${sign}`]
  const left = [...encoder('+'), ...octal('X', 8), 'VCC']
  const right = [...encoder('-'), ...octal('Y', 8), 'GND']
  const pair = (x: number, y: number, height: number, a: string[], b: string[]) =>
    springColumn(x, y, 7, height, a.length, { names: a, size: 1.6 }) +
    springColumn(x + 7, y, 7, height, b.length, { names: b, size: 1.6, side: 'right', mirror: true })

  if (param<string>('generation', 'p0') === 'e30') {
    const fins = 25
    return (
      housing(0, 0, fins + 2, h, '#AEB5B9', 1) +
      each(8, (i) => box(1.6 + i * 2.9, 2, 1.7, h - 4, { fill: '#5F676C', r: 0.4 })) +
      group(
        fins,
        0,
        axBody(0, w - fins, h, 4.4) +
          label(3, 11, 'DELTA', { size: 2.8, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
          label(3, 15.6, model.name, { size: 2.7, color: INK, weight: 600, max: 21 }) +
          cardSlot(5.6, 20, { w: 26, h: 3.4, vertical: true }) +
          note(4, 33, 'SD CARD') +
          lampColumn(14.4, 21.6, 4.6, leds, lamps, { color: INK }) +
          pair(30.6, 8, 62, left, right) +
          each(2, (i) => rj45(5.4, 51 + i * 14.6, { link: lamps.link, w: 14.6, h: 13.6 })) +
          note(4, 57.8, 'GLAN 1') +
          note(4, 72.4, '2') +
          hdmi(6, 83) +
          note(4.6, 90, 'HDMI') +
          each(4, (i) => usb3(4 + (i % 2) * 14, 103 + Math.floor(i / 2) * 10)) +
          label(4, 101.4, 'USB 3.0', { size: 1.8, color: INK }) +
          pair(30.6, 74, 13, ['24V', 'GND'], ['24V', 'GND']) +
          each(2, (i) => rj45(33.6, 91 + i * 17.6, { w: 14.6, h: 13.6 })) +
          each(2, (i) => label(40.9, 90 + i * 17.6, `ECAT${i + 1}`, { size: 1.8, color: INK, anchor: 'middle' })) +
          vents(5, h - 14, w - fins - 10, 9, 4),
      )
    )
  }
  return (
    axBody(0, w, h, 4.2) +
    box(0.4, 0.6, 3.8, h - 1.2, { fill: '#BFC5C8', r: 1 }) +
    seam(4.4, 0.8, 4.4, h - 0.8) +
    label(6.4, 11.4, 'DELTA', { size: 3, color: '#FFFFFF', weight: 600, spacing: 0.3 }) +
    label(6.4, 15.8, model.name, { size: 2.3, color: INK, max: 16 }) +
    cardSlot(10.6, 18.4, { w: 24, h: 3.6, vertical: true }) +
    note(9, 30.4, 'SD CARD') +
    lampColumn(18.6, 20.6, 4.6, leds, lamps, { color: INK, size: 1.7 }) +
    hdmi(11.6, 48) +
    note(9, 55.4, 'HDMI') +
    each(
      2,
      (i) =>
        rj45(10.6, 68.6 + i * 14, { link: lamps.link, w: 14, h: 13.2 }) + note(9, 75.4 + i * 14, i ? '2' : 'GLAN 1'),
    ) +
    each(4, (i) => usb(11 + (i % 2) * 8, 104 + Math.floor(i / 2) * 15, 'a', true)) +
    note(9, 118.4, 'USB') +
    pair(33, 8, 89, left, right) +
    pair(33, 99.6, 14, ['24V', 'GND'], ['24V', 'GND']) +
    label(40.2, 118.4, 'ECAT', { size: 1.8, color: INK, anchor: 'middle' }) +
    rj45(33, 119.6, { w: 14.6, h: 13.6 })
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
}
