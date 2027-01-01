import type { Model } from '../api/types.ts'
import {
  box,
  button,
  cardSlot,
  contact,
  cover,
  dial,
  disc,
  dsub,
  each,
  group,
  housing,
  label,
  led,
  ledColumn,
  line,
  part,
  path,
  portCount,
  railClip,
  recess,
  rj45,
  type Scene,
  screen,
  seam,
  slider,
  statusLeds,
  type Template,
  type Terminal,
  terminals,
  vents,
} from './kit.ts'

const RED = '#E3000F'
const LIGHT = '#CDCFCC'
const DARK = '#5A5B5D'
const PALE = '#C9CBCA'
const ORANGE = '#E8761E'
const BROWN = '#8A3F12'
const INK = '#2B3033'
const INK_LIGHT = '#EDF0F1'

/** The red strip on top of every AC500 module: brand on the left, type on the right. */
function strip(x: number, y: number, w: number, h: number, name = '') {
  const brand = h * (name && w < 40 ? 0.55 : 0.76)
  const room = w - 5 - brand * 2.2
  return (
    box(x, y, w, h, { fill: RED }) +
    box(x, y + h - 0.5, w, 0.5, { fill: '#000000', opacity: 0.2 }) +
    label(x + 2, y + h / 2 + brand * 0.33, 'ABB', { size: brand, color: '#FFFFFF', weight: 700 }) +
    label(x + w - 1.8, y + h / 2 + brand * 0.3, name, {
      size: Math.min(h * 0.68, 3.2, room / (name.length * 0.58 || 1)),
      color: '#FFFFFF',
      anchor: 'end',
      weight: 600,
      max: room,
    })
  )
}

/** Channel names such as I0 to I11. */
const channels = (letter: string, count: number, from = 0) =>
  Array.from({ length: count }, (_, i) => `${letter}${from + i}`)

/** C12 and C13 can be set up as either, so they belong to neither. */
const terminalOf = (name: string): Terminal | undefined => {
  const [, letter, number] = name.match(/^(DI|DO|I|O|NO)(\d+)$/) ?? []
  return letter ? [letter.endsWith('I') ? 'in' : 'out', Number(number)] : undefined
}

/** Spring terminals of the V3 types: names on top, then the orange levers, then the wire holes. `turn` sets the names upright. */
const springs = (names: string[], pitch: number, height: number, turn = 0) =>
  part(
    'terminals',
    box(0, 0, names.length * pitch, height, { fill: PALE, r: 0.5, stroke: '#000000', sw: 0.2 }) +
      names
        .map((name, i) => {
          const cx = (i + 0.5) * pitch
          return (
            contact(
              i,
              disc(cx, height * 0.79, Math.min(pitch * 0.34, 1.6), { fill: '#0A0D0E' }) +
                box(cx - pitch * 0.34, height * 0.44, pitch * 0.68, height * 0.15, { fill: ORANGE, r: 0.3 }) +
                label(turn ? cx + 0.7 : cx, height * 0.24 + (turn ? 0 : 0.7), name, {
                  size: 2,
                  color: INK,
                  anchor: 'middle',
                  rotate: turn,
                }),
            ) + (i ? line(i * pitch, 0.6, i * pitch, height - 0.6, '#000000', 0.2, 0.35) : '')
          )
        })
        .join(''),
  )

const ecoV3: Template = ({ w, h, model, lamps, param }) => {
  const a = w * 0.29
  const b = w * 0.64
  const slots = param('slots', 1)
  const twoRows = param('io_rows', 2) > 1
  const relay = param('relay', false)
  const inputs = ['COM', ...channels('I', model.digital_inputs ?? 12)]
  const outputs = channels(relay ? 'NO' : 'O', model.digital_outputs ?? 8)
  // Relays come in two groups, each with its own common; transistor outputs take their supply at the end.
  const half = outputs.length / 2
  const lower = relay
    ? [...outputs.slice(0, half), `R0..${half - 1}`, ...outputs.slice(half), `R${half}..${2 * half - 1}`]
    : outputs
  const eth = Math.max(param('eth', 1), portCount(model, 'ethernet'))

  const socket = (i: number) => {
    const y = h * (0.36 + i * 0.16)
    return i < eth
      ? rj45(7, y, { w: 14.6, h: 13.2, link: lamps.link }) +
          label(4.9, y + 6.6, `ETH${i + 1}`, { size: 2.2, color: INK_LIGHT, anchor: 'middle', rotate: -90 })
      : box(7, y, 14.6, 13.2, { fill: '#535456', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
          box(7.4, y + 0.4, 13.8, 0.4, { fill: '#FFFFFF', opacity: 0.16 })
  }

  const [power, error, run] = statusLeds(['PWR', 'ERR', 'RUN'], lamps)
  const mark = { size: 2, w: 1.6, h: 1.6, color: INK_LIGHT }
  const left =
    label(3, 7.6, 'MC', { size: 2.2, color: INK_LIGHT }) +
    cardSlot(8, 5.2, { w: 13, h: 2.6 }) +
    seam(0.6, h * 0.11, a, h * 0.11) +
    ledColumn(4.4, h * 0.14, 3.5, [power!, error!], mark) +
    ledColumn(13.4, h * 0.14, 3.5, statusLeds(['MC', 'MOD1'], lamps), mark) +
    // The lowest pair has no name; the lamp RUN sits on the button.
    each(2, (i) => led(i ? 13.4 : 4.4, h * 0.14 + 7, false, 'yellow', { w: 1.6, h: 1.6 })) +
    part('button', button(2, h * 0.232, a - 4, 7.8, '#3C3E40')) +
    ledColumn(4.4, h * 0.232 + 4.2, 0, [run!], mark) +
    each(2, socket) +
    box(3, h * 0.665, 8.4, 8.4, { fill: '#D9DBDB', r: 0.4 }) +
    each(9, (i) =>
      box(3.9 + (i % 3) * 2.4, h * 0.665 + 0.9 + Math.floor(i / 3) * 2.4, 1.8, 1.8, {
        fill: '#7B8083',
        opacity: i % 2 ? 0.45 : 1,
      }),
    ) +
    each(4, (i) => box(13, h * 0.665 + 0.6 + i * 2.1, i % 2 ? 6 : 8.4, 0.8, { fill: '#B9BDBE', opacity: 0.6 })) +
    ['⏚', 'L+', 'M']
      .map((name, i) => label(7.9 + i * 5.2, h * 0.84 - 1, name, { size: 1.9, color: INK_LIGHT, anchor: 'middle' }))
      .join('') +
    group(5.3, h * 0.84, springs(['1', '2', '3'], 5.2, 14.6)) +
    disc(2.6, h - 2.8, 1.3, { fill: '#1B1E20', stroke: '#8D9294', sw: 0.3 })

  const top = 12.4
  const step = (h - 1.6 - top) / 3
  const middle =
    strip(a + 0.6, 1.4, b - a - 1.2, 4.6) +
    label((a + b) / 2, 10.2, model.name, {
      size: 3,
      color: INK_LIGHT,
      anchor: 'middle',
      weight: 600,
      max: b - a - 3,
    }) +
    each(3, (i) => {
      const y = top + i * step
      const [x, cw, ch] = [a + 1.6, b - a - 3.2, step - 1.6]
      // A slot takes an option board; the smaller types have a closed front there.
      return i < slots
        ? cover(x, y, cw, ch, '#68696B') +
            box(x + 2, y + 2.4, cw - 4, ch - 4.8, { stroke: '#2E3032', sw: 0.35, r: 0.8, opacity: 0.8 }) +
            box(x + cw / 2 - 4, y + 4.2, 8, 2, { fill: '#38393B', r: 1 }) +
            vents(x + 5, y + ch - 14, cw - 10, 9, 4)
        : seam(a + 0.6, y - 0.8, b - 0.6, y - 0.8)
    })

  // The wire holes are on the left, the names and the lamps on the right.
  const block = (y: number, poles: number, names: string[], first = 1) => {
    const pitch = 4.86
    return (
      group(w * 0.85, y, springs(channels('', poles, first), pitch, w * 0.15, -90), 90) +
      names
        .map((name, i) => {
          if (!name) return ''
          const cy = y + (i + 0.5) * pitch
          return (
            label(w * 0.87, cy + 0.65, name, { size: 1.8, color: INK_LIGHT, max: 3.7 }) +
            (/^(I|O|NO|C)\d/.test(name)
              ? led(w * 0.94, cy, false, 'yellow', { w: 1.5, h: 1.5, io: terminalOf(name) })
              : '')
          )
        })
        .join('')
    )
  }
  const right = twoRows
    ? block(5.4, 13, inputs) + block(70.6, 12, [...lower, ...channels('C', 2, 12), 'UP', 'ZP'], 14)
    : block(5.4, 13, [...inputs, ...lower, ...(relay ? [] : ['UP', 'ZP'])]) +
      box(b + 2.6, 71.4, w - b - 5.2, h - 75, { fill: '#535456', r: 0.8, stroke: '#0B0F12', sw: 0.25 }) +
      box(b + 3, 71.8, w - b - 6, 0.4, { fill: '#FFFFFF', opacity: 0.16 })

  return (
    railClip(w * 0.5, -1.8, w * 0.2) +
    railClip(w * 0.5, h - 0.4, w * 0.2) +
    housing(0, 0, w, h, DARK, 1) +
    left +
    middle +
    right +
    seam(a, 0.6, a, h - 0.6) +
    seam(b, 0.6, b, h - 0.6)
  )
}

const ecoV2: Template = ({ w, h, model, lamps, param }) => {
  const eth = Math.max(param('eth', 0), portCount(model, 'ethernet')) > 0
  const mains = model.supply?.includes('AC') ?? false
  const step = h * 0.22
  const tx = w * 0.79
  const pitch = 5.05
  const relay = param('relay', false)
  const analog = /^PM56/.test(model.name)
  const inputs = channels('DI', model.digital_inputs ?? 8)
  const outputs = channels(relay ? 'NO' : 'DO', model.digital_outputs ?? 6)
  // One block with 20 terminals, in the order that the installation sheet prints on the front.
  const names = [
    `C0..${inputs.length - 1}`,
    ...inputs,
    ...(analog ? ['AI0', 'AI1', 'AOI', 'AOU', 'M'] : ['---', '---', '---']),
    ...(relay ? [...outputs.slice(0, 3), 'R0..2', ...outputs.slice(3), 'R3..5'] : [...outputs, 'UP', 'ZP']),
  ]
  // Channel lamps stand in columns of four.
  const columns = [
    inputs.slice(0, 4),
    [...inputs.slice(4), ...(analog ? ['AI0', 'AI1'] : [])],
    outputs.slice(0, 4),
    [...outputs.slice(4), ...(analog ? ['AO'] : [])],
  ]
  const channelLamps = columns
    .map((names, c) =>
      names
        .map(
          (name, i) =>
            label(47.4 + c * 8.8, 10.6 + i * 4.4, name, { size: 1.8, color: INK_LIGHT, anchor: 'end', max: 4.6 }) +
            led(49.6 + c * 8.8, 10 + i * 4.4, false, 'yellow', { w: 2.2, h: 1.9, io: terminalOf(name) }),
        )
        .join(''),
    )
    .join('')
  return (
    railClip(w * 0.5, -1.8, w * 0.2) +
    railClip(w * 0.5, h - 0.4, w * 0.2) +
    housing(0, 0, w, h, DARK, 1) +
    strip(0.3, 0.3, w - 0.6, h * 0.04, model.name) +
    label(4, 13.4, 'AC500-eCo', { size: 3.4, color: INK_LIGHT, weight: 600 }) +
    label(4, 18, model.order_code ?? '', { size: 2, color: '#C5C8CA', max: 24 }) +
    ledColumn(29.6, 11.4, 5, statusLeds(['PWR', 'RUN', 'ERR'], lamps), { size: 2, w: 2, h: 1.8, color: INK_LIGHT }) +
    channelLamps +
    // Below the step the front stands a little further back.
    box(0.4, step, w - 0.8, h - step - 1.5, { fill: '#000000', opacity: 0.06 }) +
    box(0.4, step, w - 0.8, 1.1, { fill: '#000000', opacity: 0.2 }) +
    group(w - 6, step + 1.6, terminals(0, 0, names.length, { pitch, height: w - 6 - tx, color: '#2A2C2E' }), 90) +
    names
      .map((name, i) =>
        label(tx - 0.9, step + 1.6 + (i + 0.5) * pitch + 0.6, name, {
          size: 1.9,
          color: INK_LIGHT,
          anchor: 'end',
          max: 6,
        }),
      )
      .join('') +
    // Cover over the options: switch, card slot and the place of the second serial port.
    cover(1.4, h * 0.235, 36, h * 0.29, '#626466', 1) +
    box(4, h * 0.235 + 11, 6, 13, { fill: '#47494B', r: 0.5, stroke: '#2B2D2F', sw: 0.25 }) +
    slider(4.6, h * 0.235 + 27, 3.4, 6, lamps.run ? 0 : lamps.stop ? 1 : 0.5) +
    label(9, h * 0.235 + 28.8, 'RUN', { size: 1.6, color: INK_LIGHT }) +
    label(9, h * 0.235 + 32.8, 'STOP', { size: 1.6, color: INK_LIGHT }) +
    cardSlot(16.6, h * 0.235 + 6, { w: 24, h: 2.6, vertical: true }) +
    label(18, h * 0.235 + 36, 'SD CARD', { size: 1.6, color: INK_LIGHT, anchor: 'middle' }) +
    box(26, h * 0.235 + 8, 8.4, 24, { fill: '#47494B', r: 0.5, stroke: '#2B2D2F', sw: 0.25 }) +
    label(30.2, h * 0.235 + 36, 'COM2', { size: 1.6, color: INK_LIGHT, anchor: 'middle' }) +
    (eth
      ? rj45(6.6, h * 0.578, { w: 15, h: 13.4, link: lamps.link }) +
        label(23.4, h * 0.578 + 7.4, 'ETH', { size: 2.3, color: INK_LIGHT })
      : box(6.6, h * 0.578, 15, 13.4, { fill: '#4B4D4F', r: 0.6, stroke: '#2B2D2F', sw: 0.25 })) +
    box(4.6, h * 0.725, 18.6, 32.4, { fill: '#47494B', r: 2.6, stroke: '#2B2D2F', sw: 0.3 }) +
    dsub(8.2, h * 0.725 + 1.7, 9, { vertical: true, length: 29 }) +
    label(24.6, h * 0.725 + 3.2, 'COM1', { size: 2.3, color: INK_LIGHT }) +
    terminals(30, h - 16, 5, {
      pitch: 5,
      height: 10,
      color: '#2A2C2E',
      names: [...(mains ? ['L', 'N'] : ['L+', 'M']), 'FE', 'L+', 'M'],
      nameColor: INK_LIGHT,
    })
  )
}

const eco: Template = (s) => (s.param('gen', 3) >= 3 ? ecoV3(s) : ecoV2(s))

/** Segments of the letters that the CPU display uses, in the usual order a to g. */
const SEGMENTS: Record<string, string> = { r: 'eg', u: 'cde', n: 'ceg', S: 'acdfg', t: 'defg', o: 'cdeg', P: 'abefg' }

function sevenSegment(x: number, y: number, w: number, h: number, char: string, ink: string) {
  const t = w * 0.2
  const m = (h - t) / 2
  const shape: Record<string, [number, number, number, number]> = {
    a: [t * 0.6, 0, w - 1.2 * t, t],
    b: [w - t, t * 0.6, t, m - 0.2 * t],
    c: [w - t, m + t * 0.6, t, m - 0.2 * t],
    d: [t * 0.6, h - t, w - 1.2 * t, t],
    e: [0, m + t * 0.6, t, m - 0.2 * t],
    f: [0, t * 0.6, t, m - 0.2 * t],
    g: [t * 0.6, m, w - 1.2 * t, t],
  }
  return Object.entries(shape)
    .map(([key, [sx, sy, sw, sh]]) =>
      box(x + sx, y + sy, sw, sh, { fill: ink, r: t * 0.3, opacity: SEGMENTS[char]?.includes(key) ? 0.95 : 0.07 }),
    )
    .join('')
}

/** Mark of the types for harsh climate. */
const snowflake = (cx: number, cy: number, r: number, color: string) =>
  each(3, (i) =>
    group(
      cx,
      cy,
      path(
        `M0 ${-r}V${r}M${-r * 0.32} ${-r * 0.92}L0 ${-r * 0.6}L${r * 0.32} ${-r * 0.92}M${-r * 0.32} ${r * 0.92}L0 ${r * 0.6}L${r * 0.32} ${r * 0.92}`,
        { stroke: color, sw: r * 0.17 },
      ),
      i * 60,
    ),
  )

/** The sockets on the lower half of the terminal base, measured in the figures of TB5620-2ETH and TB521-ETH. */
function terminalBase(w: number, h: number, v3: boolean) {
  // Terminals one below the other with the wire holes on the left; the names are on the block (V3) or beside it.
  const block = (y: number, pitch: number, names: string[], title: string) =>
    group(
      38.9,
      y,
      v3
        ? springs(names, pitch, 10.9, -90)
        : terminals(0, 0, names.length, { pitch, height: 10.9, type: 'push', color: PALE }),
      90,
    ) +
    (v3
      ? ''
      : names.map((name, i) => label(39.9, y + (i + 0.5) * pitch + 0.7, name, { size: 2, color: INK })).join('')) +
    label(26.8, y + (names.length * pitch) / 2, title, { size: 2.1, color: INK, anchor: 'middle', rotate: -90 })
  const ethernet = (y: number, title: string) =>
    box(47.5, y, 16.6, 16, { fill: '#E4E6E4', stroke: '#5F6567', sw: 0.25 }) +
    group(50.3, y + 15.2, rj45(0, 0, { w: 14.4, h: 13 }), -90) +
    label(49.6, y + 8, title, { size: 2, color: INK, anchor: 'middle', rotate: -90, max: 14 })
  const numbers = Array.from({ length: 9 }, (_, i) => String(i + 1))

  const fieldBus = () =>
    box(3.7, 80, 17, 53, { fill: '#D6D8D5', stroke: '#5F6567', sw: 0.4 }) +
    line(3.7, 98.8, 20.7, 98.8, '#5F6567', 0.6) +
    part(
      'connector',
      disc(12.2, 89, 5.5, { fill: '#AEB2AF', stroke: '#3C4245', sw: 0.3 }) +
        disc(12.2, 89, 4.1, { fill: '#5C6265', stroke: '#1F2426', sw: 0.3 }) +
        disc(12.2, 85.2, 0.8, { fill: '#AEB2AF' }) +
        [
          [1.8, -1.8],
          [-1.8, -1.8],
          [-1.8, 1.8],
          [1.8, 1.8],
          [0, 0],
        ]
          .map(([dx, dy], i) => contact(i, disc(12.2 + dx!, 89 + dy!, 0.75, { fill: '#D9C27A' })))
          .join(''),
      'FBP',
    ) +
    label(5, 96.9, 'FBP', { size: 2.1, color: INK }) +
    disc(14.6, 107.5, 2, { fill: '#B7BBB8', stroke: '#5F6567', sw: 0.25 })

  // Plug with two wire holes for every contact, the number between their levers.
  const can = () =>
    box(6, 94.6, 7.2, 35.6, { fill: '#BFC2BF', r: 0.8, stroke: '#5F6567', sw: 0.3 }) +
    each(2, (i) => disc(9.5, i ? 127.6 : 97.1, 1.7, { fill: '#8C959B', stroke: '#3C4245', sw: 0.25 })) +
    part(
      'terminals',
      box(4, 99.5, 18.6, 25.4, { fill: PALE, r: 0.5, stroke: '#000000', sw: 0.2 }) +
        each(5, (i) => {
          const y = 99.5 + (i + 0.5) * 5.08
          return (
            contact(
              i,
              each(
                2,
                (n) =>
                  disc(n ? 17.6 : 6.5, y, 1.4, { fill: '#0A0D0E' }) +
                  box(n ? 13.7 : 8.8, y - 1.8, 1.5, 3.6, { fill: BROWN, r: 0.3 }),
              ) + label(12, y + 0.8, String(i + 1), { size: 2.2, color: INK, anchor: 'middle' }),
            ) + (i ? line(4.4, y - 2.54, 22.2, y - 2.54, '#000000', 0.2, 0.35) : '')
          )
        }),
    ) +
    label(13.3, 92.4, 'CAN', { size: 2.1, color: INK, anchor: 'middle' }) +
    path('M13 82L16.6 88.2H9.4Z', { fill: '#F2C200', stroke: '#1F2426', sw: 0.45 }) +
    line(13, 84.2, 13, 86.2, '#1F2426', 0.6) +
    disc(13, 87.2, 0.35, { fill: '#1F2426' })

  return (
    housing(0, 0, w, h, LIGHT, 1) +
    // The CPU stands some way in front of its base.
    box(0.4, 76, w - 0.8, 1.6, { fill: '#000000', opacity: 0.18 }) +
    (v3
      ? box(3, 80.2, 61.6, 52.4, { stroke: '#5F6567', sw: 0.4 })
      : box(24.6, 80, 39.6, 53, { stroke: '#5F6567', sw: 0.4 })) +
    (v3 ? can() : fieldBus()) +
    block(80.8, 3.7, ['L+', 'L+', 'M', 'M', v3 ? '⏚' : 'FE'], v3 ? '24 V DC' : 'DC-IN') +
    block(99.9, 3.62, numbers, 'COM1') +
    ethernet(80.3, v3 ? 'ETHERNET 1' : 'ETHERNET') +
    (v3
      ? ethernet(98.2, 'ETHERNET 2')
      : dsub(50, 98.7, 9, { vertical: true }) +
        label(48.6, 114.2, 'COM2', { size: 2.1, color: INK, anchor: 'middle', rotate: -90 }))
  )
}

const cpu: Template = ({ w, h: whole, model, lamps, param }) => {
  const v3 = param('gen', 3) >= 3
  const h = 76
  const [dx, dy, dw, dh] = [w * 0.17, h * 0.13, w * 0.59, h * 0.2]
  const lit = lamps.power
  const ink = '#20261C'
  const text = lamps.run ? 'run' : lamps.stop ? 'StoP' : ''
  const rowY = (i: number) => dy + dh * (0.17 + i * 0.22)
  const leftMarks = ['MC', 'SYS', 'BATT', 'I/O-Bus']
  const rightMarks = v3 ? ['ETH1', 'ETH2', 'COM1', 'CAN'] : ['FBP', 'ETH', 'COM1', 'COM2']
  const keys = [
    ['RUN', 'DIAG'],
    ['VAL', 'CFG'],
    ['ESC', 'up'],
    ['OK', 'down'],
  ]
  const display =
    recess(dx - 1, dy - 1, dw + 2, dh + 2, '#4A4F50', 1) +
    box(dx, dy, dw, dh, { fill: lit ? '#B7C3A2' : '#79827A', r: 0.5 }) +
    each(6, (i) => sevenSegment(dx + 5.8 + i * 4.9, dy + dh * 0.24, 3.5, dh * 0.54, lit ? (text[i] ?? '') : '', ink)) +
    each(4, (i) =>
      path(`M${dx + 1} ${rowY(i) - 0.8}L${dx + 2.5} ${rowY(i)}L${dx + 1} ${rowY(i) + 0.8}Z`, {
        fill: ink,
        opacity: 0.16,
      }),
    ) +
    each(4, (i) => box(dx + dw - 2.4, rowY(i) - 0.7, 1.4, 1.4, { fill: ink, opacity: 0.16 })) +
    leftMarks
      .map((t, i) => label(dx - 1.7, rowY(i) + 0.65, t, { size: 1.9, color: INK, anchor: 'end', max: 8 }))
      .join('') +
    rightMarks.map((t, i) => label(dx + dw + 1.7, rowY(i) + 0.65, t, { size: 1.9, color: INK, max: 5.4 })).join('')

  const status = statusLeds(['PWR', 'RUN', 'ERR'], lamps)
    .map(([name, on, color], i) => {
      const x = w * [0.24, 0.41, 0.59][i]!
      return (
        label(x, h * 0.4 - 1.5, name, { size: 1.9, color: INK, anchor: 'middle' }) +
        led(x, h * 0.4 + 0.8, on, color, { w: 2.4, h: 2.4, name })
      )
    })
    .join('')

  const pad = keys
    .map((pair, r) =>
      pair
        .map((t, c) => {
          const [kx, ky] = [w * [0.41, 0.59][c]! - 4.3, h * (0.485 + r * 0.095)]
          return (
            box(kx + 0.2, ky + 0.4, 8.6, 5.4, { fill: '#000000', r: 2.7, opacity: 0.3 }) +
            box(kx, ky, 8.6, 5.4, { fill: '#E9EBE9', r: 2.7, stroke: '#4F5557', sw: 0.3 }) +
            (t === 'up' || t === 'down'
              ? group(kx + 4.3, ky + 2.7, path('M-1.5 0.9L0 -1.1L1.5 0.9Z', { fill: INK }), t === 'up' ? 0 : 180)
              : label(kx + 4.3, ky + 3.5, t, { size: 2.2, color: INK, anchor: 'middle', weight: 600, max: 7 }))
          )
        })
        .join(''),
    )
    .join('')

  const [bx, by, bw, bh] = [w * 0.045, h * 0.485, w * 0.22, h * 0.355]
  const battery =
    cover(bx, by, bw, bh, '#D8DAD7', 1.2) +
    path(`M${bx + bw / 2 - 3.6} ${by + 0.6}a3.6 3.6 0 0 0 7.2 0Z`, { fill: '#A9ADAA', stroke: '#5F6567', sw: 0.25 }) +
    each(4, (i) => line(bx + 3, by + bh - 9 + i * 1.8, bx + bw - 3, by + bh - 9 + i * 1.8, '#8B9190', 0.5))

  const [cx, cy, cw, ch] = [w * 0.785, h * 0.385, w * 0.175, h * 0.33]
  const card =
    part(
      'card',
      box(cx, cy, cw, ch, { fill: '#AEB2AF', r: cw / 2, stroke: '#5F6567', sw: 0.3 }) +
        box(cx + 0.8, cy + 0.8, cw - 1.6, ch - 1.6, { fill: '#9A9F9C', r: cw / 2 - 0.8 }) +
        box(cx + cw / 2 - 1.3, cy + 3, 2.6, ch - 6, { fill: '#0F1213', r: 0.5, stroke: '#D7DAD8', sw: 0.3 }),
      'MC',
    ) + label(cx + cw / 2, cy + ch + 2.7, 'MC', { size: 2, color: INK, anchor: 'middle' })

  return (
    terminalBase(w, whole, v3) +
    housing(0, 0, w, h, LIGHT, 1) +
    strip(0.3, h * 0.025, w - 0.6, h * 0.065, model.name) +
    display +
    (param('xc', false) ? snowflake(w * 0.925, dy + dh * 0.5, 2.9, '#5F6668') : '') +
    status +
    pad +
    battery +
    card +
    seam(0.6, h * 0.875, w - 0.6, h * 0.875) +
    box(2, h * 0.892, w * 0.34, h * 0.08, { fill: '#F5F6F5', r: 0.4, stroke: '#7B8183', sw: 0.2 }) +
    label(3, h * 0.892 + 4, model.order_code ?? '', { size: 2.1, color: INK, max: w * 0.34 - 2 }) +
    label(w - 2.6, h * 0.892 + 4.2, 'AC500', { size: 2.6, color: '#5F6567', anchor: 'end', weight: 600 })
  )
}

const safety: Template = ({ w, h, model, lamps, param }) => {
  const ink = '#1A1A1A'
  const hex = '0123456789ABCDEF'
  // Which of the two error lamps is on is not known; the module reports one fault state.
  const leds: Parameters<typeof ledColumn>[3] = [
    ...statusLeds(['PWR', 'DIAG', 'RUN'], lamps),
    ['I-ERR', lamps.error, 'red'],
    ['E-ERR', false, 'red'],
  ]
  const address = (y: number, name: string) =>
    disc(w * 0.44, y, 5, { fill: '#E2D200' }) +
    dial(w * 0.44, y, 4, -90, '#F4F4F0') +
    hex
      .split('')
      .map((t, i) => {
        // The scale has 4 on top and 0 on the left.
        const at = ((i - 4) * Math.PI) / 8
        return label(w * 0.44 + Math.sin(at) * 6.2, y - Math.cos(at) * 6.2 + 0.6, t, {
          size: 1.7,
          color: ink,
          anchor: 'middle',
        })
      })
      .join('') +
    label(w * 0.735, y - 0.4, 'ADDR', { size: 2, color: ink, max: w * 0.23 }) +
    label(w * 0.735, y + 2.2, name, { size: 2, color: ink, max: w * 0.23 })
  return (
    housing(0, 0, w, h, '#F5DC00', 1) +
    strip(0.3, 0.3, w - 0.6, h * 0.045, param('label', model.name)) +
    box(1.4, h * 0.075, w - 2.8, h * 0.345, { fill: '#FFEE4A', r: 0.8, opacity: 0.55 }) +
    leds
      .map(([name, on, color], i) => {
        const y = h * (0.12 + i * 0.062)
        return (
          led(w * 0.58, y, on, color, { w: 3.2, h: 2.2, name }) +
          label(3, y + 0.9, name, { size: 2.5, color: ink, max: 9.5 })
        )
      })
      .join('') +
    seam(0.6, h * 0.435, w - 0.6, h * 0.435) +
    address(h * 0.52, 'x10H') +
    address(h * 0.655, 'x01H') +
    box(w * 0.11, h * 0.755, w * 0.78, h * 0.08, { fill: '#FAFAF6', r: 0.5, stroke: '#8A7C00', sw: 0.25 }) +
    label(w / 2, h * 0.755 + 6.6, model.order_code ?? '', { size: 2.1, color: ink, anchor: 'middle', max: w * 0.7 }) +
    seam(0.6, h * 0.848, w - 0.6, h * 0.848) +
    box(w / 2 - 5, h - 6, 10, 2.4, { fill: '#C9B500', r: 1.2, stroke: '#8A7C00', sw: 0.2 })
  )
}

/** Visible glass of a panel in millimetres, from the diagonal and the shape of the display. */
function glass(model: Model, maxW: number, maxH: number, fallback = 4 / 3) {
  const { inches = 7, px_width, px_height } = model.screen ?? {}
  const wide = [4.3, 5, 7, 10.1, 13.3, 15.6, 21.5].includes(inches) ? 16 / 9.6 : fallback
  const ratio = px_width && px_height ? px_width / px_height : inches > 13.4 && wide > 1.5 ? 16 / 9 : wide
  const sh = (inches * 25.4) / Math.hypot(ratio, 1)
  const fit = Math.min(1, maxW / (sh * ratio), maxH / sh)
  return { sw: sh * ratio * fit, sh: sh * fit }
}

/** A CP400 front in millimetres, measured in the dimension figures of the manuals. */
interface Front400 {
  /** Distance of the foil from the left and the right edge, from the top and from the bottom. */
  rim: [number, number, number]
  /** Lower edge of the strip with the names and of the empty strip under it. */
  band: [number, number]
  window: [x: number, y: number, w: number, h: number]
  /** Line over the lower strip. */
  foot: number
  lamps: [name: string, x: number, y: number][]
}

const row400 = (y: number, lamps: Record<string, number>) =>
  Object.entries(lamps).map(([name, x]): [string, number, number] => [name, x, y])

const FRONTS_400: Record<string, Front400> = {
  CP405: { rim: [2.4, 1.7, 2], band: [10.8, 10.8], window: [24, 28, 155.6, 88.1], foot: 0, lamps: [] },
  CP408: { rim: [1.6, 1.6, 1.6], band: [10.6, 10.6], window: [23.8, 34, 224.6, 127.4], foot: 0, lamps: [] },
  CP410: {
    rim: [3.9, 8.7, 9.4],
    band: [13.9, 17],
    window: [27.5, 20.3, 64, 34.2],
    foot: 88.1,
    lamps: [
      ['Power', 157.1, 61],
      ['COM1', 157.1, 78],
    ],
  },
  CP415: {
    rim: [0.8, 0.8, 0.8],
    band: [5.4, 6.3],
    window: [14.7, 7.6, 63, 64.1],
    foot: 81.2,
    lamps: row400(88.4, { COM1: 66.3, Power: 76.8 }),
  },
  CP420: {
    rim: [0.8, 5.7, 2.5],
    band: [10.7, 15.4],
    window: [27.3, 20.2, 115.6, 59.7],
    foot: 90.6,
    lamps: [
      ['Power', 157.8, 43.6],
      ['COM1', 157.8, 50],
      ['COM2', 157.8, 56.5],
    ],
  },
  CP430: {
    rim: [3.3, 4.4, 3.3],
    band: [9.5, 19.5],
    window: [38.8, 29.3, 116, 87.6],
    foot: 126.3,
    lamps: row400(135.5, { Network: 134.3, COM2: 143.2, COM1: 152.1, Power: 161 }),
  },
  CP435: {
    rim: [0.8, 0.8, 0.8],
    band: [5.9, 20.1],
    window: [36.5, 28.3, 157, 95],
    foot: 157.2,
    lamps: row400(167.8, { Network: 163.3, COM3: 172.4, COM2: 181.5, COM1: 190.7, Power: 200.1 }),
  },
  CP440: {
    rim: [3, 2.7, 3],
    band: [7.8, 19.7],
    window: [38.3, 29.6, 154.4, 116.2],
    foot: 155.6,
    lamps: row400(165.8, { Network: 162.8, COM3: 172, COM2: 180.8, COM1: 190, Power: 199 }),
  },
  CP450: {
    rim: [3.4, 3.4, 4.3],
    band: [8.5, 19.2],
    window: [41.3, 30.3, 213.5, 160.6],
    foot: 200.3,
    lamps: row400(210, { Network: 224.1, COM3: 233.1, COM2: 242, COM1: 251.4, Power: 260.3 }),
  },
}

const KEY = '#D3D6D6'
const KEY_RIM = '#25292B'

/** Key of a CP400, square or with one round end. */
function key400(x: number, y: number, w: number, h: number, text: string, round: 'left' | 'right' | 'none') {
  const r = h / 2
  const shape = (d: number) => {
    const [l, t, e, b, c] = [x - d, y - d, x + w + d, y + h + d, r + d]
    if (round === 'none') return `M${l} ${t}H${e}V${b}H${l}Z`
    return round === 'right'
      ? `M${l} ${t}H${e - c}A${c} ${c} 0 0 1 ${e - c} ${b}H${l}Z`
      : `M${e} ${t}H${l + c}A${c} ${c} 0 0 0 ${l + c} ${b}H${e}Z`
  }
  const menu = text === 'MENU'
  return (
    path(shape(0.6), { fill: KEY_RIM }) +
    path(shape(0), { fill: menu ? '#8D9396' : KEY }) +
    label(x + w / 2 + (round === 'right' ? -0.8 : round === 'left' ? 0.8 : 0), y + r + 1.3, text, {
      size: 3.8,
      color: INK,
      anchor: 'middle',
      weight: 600,
      max: w - 4.4,
    })
  )
}

/** The keypad of the CP410: pads of three and four keys with the function, the digit and the hex letter. */
function keypad410() {
  const pad = (x: number, y: number, w: number, cuts: number[]) =>
    box(x - 0.6, y - 0.6, w + 1.2, 11, { fill: KEY_RIM, r: 5.5 }) +
    box(x, y, w, 9.8, { fill: KEY, r: 4.9 }) +
    cuts.map((cx) => line(cx, y, cx, y + 9.8, KEY_RIM, 0.35)).join('')
  const small = (x: number, y: number, text: string) => label(x, y, text, { size: 2.5, color: INK, weight: 600 })
  const digit = (x: number, y: number, text: string) => label(x, y, text, { size: 6.6, color: INK, anchor: 'middle' })
  const arrow = (x: number, y: number, length: number, turn: number) =>
    group(
      x,
      y,
      path(`M${-length / 2} 0H${length / 2}M${length / 2 - 1.8} -1L${length / 2} 0L${length / 2 - 1.8} 1`, {
        stroke: INK,
        sw: 0.45,
      }),
      turn,
    )
  const columns = [104.4, 121, 136.9]
  const number = (c: number, y: number, n: number) =>
    small(columns[c]! + (c ? 1 : 3.4), y + 3.2, `F${n || 10}`) + digit(columns[c]! + 8.6, y + 7.6, String(n))
  return (
    [7, 4, 1]
      .map((first, r) => {
        const y = 21.9 + r * 17
        return (
          pad(104.4, y, 49, [121, 136.9]) +
          each(3, (c) => number(c, y, first + c) + small(columns[c]! + 12.6, y + 8.2, 'ABCDEF'[r * 3 + c] ?? ''))
        )
      })
      .join('') +
    pad(104.4, 72.9, 49, [121, 136.9]) +
    arrow(108.8, 77.8, 6.4, 90) +
    label(114, 80, '−', { size: 5, color: INK, anchor: 'middle' }) +
    number(1, 72.9, 0) +
    arrow(144.6, 79.4, 7.4, 180) +
    line(148.3, 79.4, 148.3, 76, INK, 0.45) +
    pad(25.2, 72.9, 68.6, [41.8, 59.5, 77.2]) +
    small(28.6, 77.1, 'SHIFT') +
    small(33.2, 81, '(A..F)') +
    label(50.6, 77.1, 'BS', { size: 2.5, color: INK, anchor: 'middle', weight: 600 }) +
    arrow(50.6, 79.8, 6.6, 180) +
    label(68.3, 77.1, 'ESC', { size: 2.5, color: INK, anchor: 'middle', weight: 600 }) +
    arrow(68.3, 79.8, 6.6, 0) +
    arrow(81.4, 77.8, 6.4, -90) +
    disc(88.8, 78, 0.6, { fill: INK })
  )
}

/** Lamp of a CP400 with its mark above it, or to the right of it where the lamps stand in a column. */
function lamp400(name: string, x: number, y: number, on: boolean, beside: boolean) {
  const [mx, my] = beside ? [x + 4.8, y] : [x, y - 4.1]
  const mark = { stroke: INK_LIGHT, sw: 0.35 }
  return (
    led(x, y, on, 'green', { w: 3, h: 1.9, name }) +
    (name === 'Power'
      ? disc(mx, my, 1.3, mark) + line(mx, my - 0.8, mx, my + 0.8, INK_LIGHT, 0.35)
      : name === 'Network'
        ? each(2, (i) => box(mx - 1.9 + i * 2, my - 1, 1.6, 1.1, mark)) +
          line(mx - 2, my + 0.9, mx + 2, my + 0.9, INK_LIGHT, 0.35)
        : label(beside ? mx - 1.4 : mx, my + 0.8, name, {
            size: 2.1,
            color: INK_LIGHT,
            anchor: beside ? 'start' : 'middle',
            weight: 600,
          }))
  )
}

const cp400: Template = (s) => {
  const { w, h, model, lamps, param } = s
  s.shadow.r = 4
  const keys = param<string>('keys', 'none')
  const count = param('fkeys', 6)
  const series = model.name.slice(0, 5)
  const { sw, sh } = glass(model, w * 0.8, h * 0.7)
  const front: Front400 = FRONTS_400[series] ?? {
    rim: [3, 3, 3],
    band: [9, 9],
    window: [(w - sw) / 2, (h - sh) / 2, sw, sh],
    foot: 0,
    lamps: [],
  }
  const [side, top, bottom] = front.rim
  const [x, y, ww, wh] = front.window
  // CP405 and CP408 are a later design with a dark, flat frame.
  const later = /^CP40\d/.test(model.name)
  const foil = later ? '#1D2022' : '#4A4E51'
  const across = (ly: number, sw: number) => line(side, ly, w - side, ly, '#0B0F12', sw)
  // The type with the square screen leaves a wider border inside its window.
  const gap = (ww - Math.min(ww - 1.2, series === 'CP415' ? 58.5 : ww)) / 2
  const names = ['MENU', ...channels('F', count, 1)]
  const keyRow = names.length - 1 || 1
  return (
    housing(0, 0, w, h, later ? '#3A3D40' : '#C4C7C8', 4) +
    box(side, top, w - 2 * side, h - top - bottom, {
      fill: foil,
      r: side < 1 ? 3.4 : 1.6,
      stroke: '#0B0F12',
      sw: 0.3,
    }) +
    across(front.band[0], 0.2) +
    (front.band[1] > front.band[0] ? across(front.band[1], 0.5) : '') +
    (front.foot ? across(front.foot, 0.5) : '') +
    label(side + 2.4, front.band[0] - 1.1, 'ABB', {
      size: Math.min(4.8, (front.band[0] - top) * 0.86),
      color: '#FFFFFF',
      weight: 700,
    }) +
    label(w - side - 2, front.band[0] - 1.3, series, { size: 3.6, color: '#C9CED0', anchor: 'end', weight: 600 }) +
    box(x, y, ww, wh, { fill: '#15181A', r: 0.5, stroke: '#000000', sw: 0.3 }) +
    screen(x + gap, y + gap, ww - 2 * gap, wh - 2 * gap, lamps.power, { mono: param('mono', false) }) +
    (keys === 'full' ? keypad410() : '') +
    // The keys take the height of the window, or its width where they stand below it.
    (keys === 'side'
      ? names.map((t, i) => key400(x + ww + 8, y + (i * (wh - 9.8)) / keyRow, 17, 9.8, t, 'right')).join('')
      : '') +
    (keys === 'below'
      ? names
          .map((t, i) =>
            key400(
              x + (i * (ww - 17.3)) / keyRow,
              y + wh + 7.9,
              17.3,
              9.8,
              t,
              i ? (i === keyRow ? 'right' : 'none') : 'left',
            ),
          )
          .join('')
      : '') +
    front.lamps
      .map(([name, lx, ly]) => lamp400(name, lx, ly, name === 'Power' && lamps.power, series === 'CP420'))
      .join('')
  )
}

const cp600Eco: Template = (s) => {
  const { w, h, model, lamps, param } = s
  s.shadow.r = 4
  const black = param<string>('frame', 'grey') === 'black'
  const { sw, sh } = glass(model, w * 0.84, h * 0.76)
  const x = (w - sw) / 2
  const y = (h - sh) / 2
  return (
    housing(0, 0, w, h, black ? '#1C1E1F' : '#A9ACAD', 4) +
    box(1.5, 1.5, w - 3, h - 3, { stroke: black ? '#5D6365' : '#7C8182', sw: 0.35, r: 3 }) +
    (black
      ? label(7, 8.4, 'ABB', { size: 4, color: '#E8EBEC', weight: 700 })
      : path(`M1.7 5.3V4.5A2.8 2.8 0 0 1 4.5 1.7H${w - 4.5}A2.8 2.8 0 0 1 ${w - 1.7} 4.5V5.3Z`, { fill: RED }) +
        label(7, 4.6, 'ABB', { size: 3.2, color: '#FFFFFF', weight: 700 })) +
    label(w - 7, black ? 8.2 : 10.4, model.name, {
      size: 3,
      color: black ? '#AEB4B6' : '#4C5254',
      anchor: 'end',
      max: w * 0.3,
    }) +
    box(x - 1.4, y - 1.4, sw + 2.8, sh + 2.8, { fill: '#0E1112', r: 0.6 }) +
    box(x - 1.4, y + sh + 1.4, sw + 2.8, 0.4, { fill: '#FFFFFF', opacity: 0.25 }) +
    screen(x, y, sw, sh, lamps.power)
  )
}

const cp600: Template = (s) => {
  const { w, h, model, lamps, param } = s
  s.shadow.r = 5
  const second = param('gen', 1) >= 2
  const bar = second ? 2.4 : 4.4 + w / 200
  const { sw, sh } = glass(model, w * 0.86, h * 0.76)
  const x = (w - sw) / 2
  const y = (h - sh) / 2 + h * 0.02
  const rim = Math.min(w * 0.05, x * 0.7, (y - bar) * 0.6)
  const ink = second ? '#E4E7E8' : '#3E4446'
  return (
    housing(0, 0, w, h, second ? '#5B5F61' : '#BDC1C2', 5) +
    // Milled edge of the metal frame.
    box(2.2, 2.2, w - 4.4, h - 4.4, { stroke: '#FFFFFF', sw: 0.5, r: 3.6, opacity: second ? 0.2 : 0.55 }) +
    path(`M0.3 ${5 + bar}V5.3A5 5 0 0 1 5.3 0.3H${w - 5.3}A5 5 0 0 1 ${w - 0.3} 5.3V${5 + bar}Z`, {
      fill: second ? '#5B5F61' : '#BDC1C2',
    }) +
    path(`M2 ${2 + bar}V5A3 3 0 0 1 5 2H${w - 5}A3 3 0 0 1 ${w - 2} 5V${2 + bar}Z`, { fill: RED }) +
    (second
      ? label(x - rim, 5.2 + bar + (y - rim - 5 - bar) * 0.5, 'ABB', { size: 3 + w / 130, color: ink, weight: 700 })
      : label(7, 2 + bar * 0.79, 'ABB', { size: bar * 0.86, color: '#FFFFFF', weight: 700 })) +
    label(x + sw + rim, 5.2 + bar + (y - rim - 5 - bar) * 0.45, model.name, {
      size: Math.min(2.6 + w / 150, (y - rim - bar) * 0.4),
      color: ink,
      anchor: 'end',
      max: w * 0.3,
    }) +
    box(x - rim, y - rim, sw + 2 * rim, sh + 2 * rim, { fill: '#101314', r: 1.6, stroke: '#0B0F12', sw: 0.3 }) +
    screen(x, y, sw, sh, lamps.power) +
    (second
      ? led(w * 0.962, h * 0.95, lamps.power, 'green', { r: 1 + w / 500 })
      : led(9, 5.6 + bar, lamps.power, lamps.error ? 'red' : 'green', { r: 1 + w / 500, name: 'Status LED' }))
  )
}

/** Glass from edge to edge in a thin metal rim. */
const cp600Pro: Template = (s: Scene) => {
  const { w, h, model, lamps } = s
  s.shadow.r = 4
  const { sw, sh } = glass(model, w * 0.9, h * 0.82, 16 / 9)
  const x = (w - sw) / 2
  const y = (h - sh) / 2
  return (
    housing(0, 0, w, h, '#8F9395', 4) +
    box(2, 2, w - 4, h - 4, { fill: '#0E1012', r: 2.6, stroke: '#000000', sw: 0.3 }) +
    // The dark screen brings its own reflection.
    (lamps.power
      ? path(`M${w * 0.62} 2.4H${w * 0.86}L${w * 0.5} ${h - 2.4}H${w * 0.26}Z`, { fill: '#FFFFFF', opacity: 0.035 })
      : '') +
    label(x, 2 + (y - 2) * 0.68, 'ABB', { size: Math.min(6, y * 0.42), color: '#F2F4F5', weight: 700 }) +
    box(x - 0.5, y - 0.5, sw + 1, sh + 1, { stroke: '#2B3033', sw: 0.5 }) +
    screen(x, y, sw, sh, lamps.power)
  )
}

export const abb: Record<string, Template> = {
  'abb-ac500-eco': eco,
  'abb-ac500': cpu,
  'abb-ac500-xc': cpu,
  'abb-ac500-s': safety,
  'abb-cp400': cp400,
  'abb-cp600-eco': cp600Eco,
  'abb-cp600': cp600,
  'abb-cp600-pro': cp600Pro,
}
