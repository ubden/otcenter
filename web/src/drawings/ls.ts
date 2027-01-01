import {
  box,
  contact,
  cover,
  dial,
  disc,
  each,
  group,
  housing,
  type Lamps,
  LED,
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
  screw,
  seam,
  slider,
  statusLed,
  type Template,
  usb,
  vents,
} from './kit.ts'

const SLATE = '#2F434D'
const BLUE = '#1E8FB8'
const BAND = '#1A1C1E'
const RED = '#C8202F'
const GREEN = '#3FA45B'
const ORANGE = '#E8761E'
const PALE = '#C9CBC8'
const INK = '#23282C'
const WHITE = '#F1F4F5'

type Row = [string, boolean, keyof typeof LED]

const f = (v: number) => Math.round(v * 100) / 100

/** Several LS series show power and stop in red, so the usual colour can be replaced. */
function lamp(name: string, lamps: Lamps, color?: keyof typeof LED): Row {
  const [text, lit, usual] = statusLed(name, lamps)
  return [text, lit, color ?? usual]
}
const threeLamps = (lamps: Lamps): Row[] => [lamp('PWR', lamps, 'red'), lamp('RUN', lamps), lamp('ERR', lamps)]
const runStop = (lamps: Lamps) => lamp('RUN/STOP', lamps, lamps.run ? 'green' : 'red')

/** Outlined triangle on a hinged cover; it points to the right before the turn. */
const arrow = (cx: number, cy: number, r: number, turn: number, stroke: string) =>
  group(cx, cy, path(`M${f(-r * 0.6)} ${f(-r)}L${f(r)} 0L${f(-r * 0.6)} ${f(r)}Z`, { stroke, sw: 0.35 }), turn)

const openMark = (x: number, y: number, color: string, size = 2.2) =>
  arrow(x + size * 0.4, y - size * 0.36, size * 0.42, 0, color) + label(x + size * 1.2, y, 'OPEN', { size, color })

const redTag = (x: number, y: number, w: number, h: number) =>
  box(x, y, w, h, { fill: RED, r: 0.4 }) +
  label(x + w / 2, y + h * 0.76, 'XGB', {
    size: h * 0.76,
    color: '#FFFFFF',
    anchor: 'middle',
    weight: 700,
    max: w - 1.6,
  })

/** Channel lamps with their numbers, which are hexadecimal unless told otherwise. */
const channels = (
  x: number,
  y: number,
  count: number,
  side: 'in' | 'out',
  o: {
    perRow: number
    pitch: number
    row?: number
    color?: string
    off?: string
    below?: boolean
    square?: boolean
    text?: (i: number) => string
  },
) =>
  each(count, (i) => {
    const cx = x + (i % o.perRow) * o.pitch
    const cy = y + Math.floor(i / o.perRow) * (o.row ?? 4)
    const number = o.text ? o.text(i) : (i % 16).toString(16).toUpperCase()
    return (
      label(cx, cy + (o.below ? 2.3 : -1.1), number, { size: 1.5, color: o.color ?? INK, anchor: 'middle' }) +
      led(cx, cy, false, 'green', {
        ...(o.square ? { w: 1.3, h: 1.3 } : { r: Math.min(0.7, o.pitch * 0.3) }),
        off: o.off,
        io: [side, i],
      })
    )
  })

/** The IEC series count their channels in tens. The others count in sixteens and their outputs begin at 40. */
const twoDigits = (iec: boolean, side: 'in' | 'out') => (i: number) =>
  (iec ? String(i) : (i + (side === 'in' ? 0 : 64)).toString(16).toUpperCase()).padStart(2, '0')

/**
 * Round six pole socket of the programming cable, with its key at the top before the turn.
 * `pins` are the numbers of the contacts in the order in which the manual lists them.
 */
const miniDin = (cx: number, cy: number, r: number, pins: number[], turn = 0) =>
  part(
    'serial',
    disc(cx, cy, r, { fill: '#8E979D', stroke: '#000000', sw: 0.25 }) +
      disc(cx, cy, r * 0.84, { fill: '#14181B' }) +
      group(
        cx,
        cy,
        box(-r * 0.16, -r * 0.5, r * 0.32, r * 0.36, { fill: '#3A4247' }) +
          box(-r * 0.12, r * 0.7, r * 0.24, r * 0.16, { fill: '#8E979D' }) +
          pins
            .map((pin, i) => {
              const row = Math.ceil(pin / 2) - 1
              const x = [0.22, 0.56, 0.42][row]! * (pin % 2 ? 1 : -1)
              return contact(i, disc(x * r, [0.5, 0.12, -0.36][row]! * r, r * 0.1, { fill: '#D9C27A' }))
            })
            .join(''),
        turn,
      ),
  )

/** Network socket that lies on its side with the latch to the left, or to the right; `w` and `h` as one sees them. */
const sideRj45 = (x: number, y: number, w: number, h: number, link = false, right = false) =>
  group(right ? x : x + w, right ? y + h : y, rj45(0, 0, { w: h, h: w, link }), right ? -90 : 90)

/** Lock of the mode switch with its key slot. */
const keySwitch = (cx: number, cy: number, r: number, turn: number) =>
  part(
    'switch',
    disc(cx, cy, r, { fill: '#8E979D', stroke: '#000000', sw: 0.2 }) +
      disc(cx, cy, r * 0.72, { fill: '#C6CCCF', stroke: '#000000', sw: 0.2 }) +
      group(
        cx,
        cy,
        box(-r * 0.09, -r * 0.45, r * 0.18, r * 0.9, { fill: '#15191B', r: 0.3 }) +
          disc(0, -r * 0.14, r * 0.17, { fill: '#15191B' }),
        turn,
      ),
  )

/** Upright box header for a flat cable: two rows of pins and the key slot at the side. `ends` is the room of a latch. */
const milHeader = (x: number, y: number, w: number, h: number, pins: number, ends = 3.5) => {
  const step = (h - 2 * ends) / (pins / 2)
  return part(
    'connector',
    box(x, y, w, h, { fill: '#17191B', r: 0.6, stroke: '#000000', sw: 0.25 }) +
      box(x + 0.4, y + 0.4, w - 0.8, ends - 1.5, { fill: '#565D62', r: 0.4 }) +
      box(x + 0.4, y + h - ends + 1.1, w - 0.8, ends - 1.5, { fill: '#565D62', r: 0.4 }) +
      box(x + 1.4, y + ends - 0.5, w - 2.8, h - 2 * ends + 1, { fill: '#050607', stroke: '#454C51', sw: 0.3 }) +
      box(x + 0.3, y + h / 2 - 2, 1.4, 4, { fill: '#050607' }) +
      each(pins, (i) =>
        contact(
          i,
          box(x + w / 2 + (i % 2 ? 0.8 : -1.5), y + ends + (Math.floor(i / 2) + 0.5) * step - 0.35, 0.7, 0.7, {
            fill: '#D9C27A',
          }),
        ),
      ),
  )
}

/**
 * Upright pluggable terminal with one wire opening per pole and a release latch beside it.
 * `ends` is the room of a fixing screw above and below the poles, `flip` puts the latches on the right.
 */
const plugColumn = (
  x: number,
  y: number,
  w: number,
  h: number,
  poles: number,
  o: { fill?: string; latch?: string; ends?: number; flip?: boolean } = {},
) => {
  const { fill = GREEN, latch = ORANGE, ends = 0, flip = false } = o
  const step = (h - 1.6 - 2 * ends) / poles
  return part(
    'terminals',
    box(x + 0.4, y + 0.5, w, h, { fill: '#000000', r: 0.6, opacity: 0.25 }) +
      box(x, y, w, h, { fill, r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
      box(flip ? x + w - 1.2 : x + 0.4, y + 0.4, 0.8, h - 0.8, { fill: '#FFFFFF', opacity: 0.2 }) +
      (ends ? each(2, (i) => screw(x + w / 2, i ? y + h - ends / 2 - 0.4 : y + ends / 2 + 0.4, ends * 0.36)) : '') +
      each(poles, (i) => {
        const cy = y + 0.8 + ends + i * step
        return contact(
          i,
          box(x + w * (flip ? 0.58 : 0.14), cy + step * 0.2, w * 0.28, step * 0.6, {
            fill: latch,
            r: 0.3,
            stroke: '#000000',
            sw: 0.12,
          }) +
            box(x + w * (flip ? 0.14 : 0.52), cy + step * 0.16, w * 0.34, step * 0.68, { fill: '#0C0F10', r: 0.3 }) +
            (i ? line(x + 0.8, cy, x + w - 0.8, cy, '#000000', 0.2, 0.3) : ''),
        )
      }),
  )
}

/**
 * Open screw terminals in two rows, the lower one half a step to the right. Each run is one
 * connection: how many of its screws stand in the upper and in the lower row.
 */
function screwRows(
  x: number,
  [upper, lower]: [number, number],
  step: number,
  shift: number,
  runs: [upper: number, lower: number][],
) {
  const pocket = (i: number, cx: number, cy: number) =>
    contact(
      i,
      box(cx - step * 0.43, cy - 3.3, step * 0.86, 6.6, { fill: '#121517', r: 0.3, stroke: '#59646B', sw: 0.25 }) +
        screw(cx, cy, 2.4, 45),
    )
  let from: [number, number] = [0, 0]
  return runs
    .map(([a, b]) => {
      const [u, l] = from
      from = [u + a, l + b]
      return part(
        'terminals',
        each(a, (i) => pocket(i, x + (u + i) * step, upper)) +
          each(b, (i) => pocket(a + i, x + shift + (l + i) * step, lower)),
      )
    })
    .join('')
}

/** K120S and GM7U by width: first screw, number of screws, first channel lamp and step, status lamps. */
const BLOCKS: Record<number, [number, number, number, number, number]> = {
  95: [45.3, 6, 44.7, 3.7, 36.9],
  145: [47.2, 11, 58, 3.6, 49.8],
  175: [54.7, 14, 65.4, 3.71, 57.3],
  225: [58.5, 20, 69.1, 3.68, 60.7],
}

/** Compact K120S and GM7U with the covers of the terminals open, as the manuals show them. */
function blockUnit(s: Scene, series: string) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const [x, screws, from, pitch, status] = BLOCKS[w] ?? BLOCKS[145]!
  const step = 7.6
  const small = w < 120
  const glofa = series.startsWith('GLOFA')
  const pale = '#C2D0D7'
  const wide = screws * step + step * 0.55
  const names = (y: number) =>
    box(x - step / 2, y, wide, 4.6, { fill: '#B9C6CD', r: 0.3 }) +
    line(x - step / 2, y + 2.3, x - step / 2 + wide, y + 2.3, '#3A515C', 0.2) +
    each(screws, (i) =>
      each(2, (k) =>
        line(
          x + (i + 0.5 + k / 2) * step,
          y + k * 2.3,
          x + (i + 0.5 + k / 2) * step,
          y + 2.3 + k * 2.3,
          '#3A515C',
          0.2,
        ),
      ),
    )
  const field = (y: number) => recess(x - step / 2 - 0.6, y, wide + 1.2, 18.4, '#1C2226', 0.6)
  return (
    housing(0, 0, w, h, SLATE) +
    // The smallest body has no fixing holes in its corners.
    each(small ? 0 : 4, (i) =>
      disc(i % 2 ? w - 4.6 : 4.6, i < 2 ? 4.6 : h - 4.6, 2.7, { fill: '#0E1315', stroke: '#6B7C86', sw: 0.5 }),
    ) +
    field(0.8) +
    screwRows(x, [5.6, 14.8], step, step / 2, [[screws, screws]]) +
    names(20) +
    names(70.5) +
    field(h - 19.2) +
    screwRows(x, [h - 14.8, h - 5.7], step, step / 2, [
      [2, 1],
      [screws - 2, screws - 1],
    ]) +
    // The economic types have two dials for timers in place of the mode switch.
    (/UE$/.test(model.name)
      ? dial(11, 11.2, 3.6, -40) +
        dial(19.4, 11.2, 3.6, 30) +
        label(15.2, 5.8, 'ANALOG TIMER', { size: 1.6, color: pale, anchor: 'middle' })
      : slider(17, 4.3, 5, 14, lamps.run ? 0 : 1) +
        ['RUN', 'PAU/REM', 'STOP']
          .map((t, i) => label(15.9, 7 + i * 4.9, t, { size: 1.6, color: pale, anchor: 'end', max: 7.4 }))
          .join('')) +
    slider(29.5, 8.2, 8, 6.2, 0) +
    label(33.5, 6.5, small ? 'RS232 RS485' : 'BUILT-IN CNET', { size: 1.5, color: pale, anchor: 'middle', max: 11 }) +
    label(33.5, 17, 'ROM MODE', { size: 1.5, color: pale, anchor: 'middle' }) +
    label(6.4, 34.8, series, {
      size: Math.min(4.8, (status - 12.4) / (series.length * 0.68)),
      color: '#86CBE6',
      weight: 700,
    }) +
    label(6.4, 50.2, model.name, { size: 3.5, color: WHITE, weight: 600, max: status - 12.4 }) +
    each(3, (i) =>
      label(6.4, 54.2 + i * 3, ['PROGRAMMABLE', 'LOGIC', 'CONTROLLER'][i]!, { size: 1.9, color: pale, spacing: 0.15 }),
    ) +
    cover(7, h - 19.6, x - step / 2 - 9.7, 18.8, '#334852') +
    label(9.2, h - 14.1, 'RS-232C', { size: 1.9, color: pale }) +
    threeLamps(lamps)
      .map(([name, lit, color], i) => {
        const cy = 39.5 + i * 10.5
        return (
          box(status - 4.5, cy - 1.4, 9, 2.8, { fill: '#11181B', r: 1.4, stroke: '#7D8E97', sw: 0.25 }) +
          label(status + 0.9, cy + 0.7, name, { size: 1.9, color: WHITE, anchor: 'end' }) +
          led(status + 2.8, cy, lit, color, { r: 0.85, name })
        )
      })
      .join('') +
    label(from, 34.2, 'IN', { size: 1.9, color: '#86CBE6', weight: 700 }) +
    channels(from, 39.5, di, 'in', { perRow: di, pitch, color: WHITE, off: '#7B878E', text: twoDigits(glofa, 'in') }) +
    label(from, 55.1, 'OUT', { size: 1.9, color: '#86CBE6', weight: 700 }) +
    channels(from, 60.4, dq, 'out', {
      perRow: dq,
      pitch,
      color: WHITE,
      off: '#7B878E',
      text: twoDigits(glofa, 'out'),
    }) +
    label(w - (small ? 25.4 : 28.4), h - 32.5, 'LS', {
      size: small ? 3 : 4.2,
      color: WHITE,
      weight: 700,
      anchor: 'middle',
    }) +
    cover(w - 21, 27.4, 20, 40, '#334852') +
    vents(w - 18.3, 32.6, 14.6, 29.6, 9)
  )
}

/**
 * Blue rack module of K200S, K300S, GM6 and GM4 with the family name written upwards. The larger
 * two have their lock in the dark head; on the smaller two the mode switch shows through a window of the door.
 */
function rackCpu(s: Scene, word: string) {
  const { w, h, model, lamps } = s
  const large = h > 120
  const band = h * (large ? 0.25 : 0.17)
  const doorAt = h * (large ? 0.88 : 0.8)
  const size = Math.min(w * 0.3, ((doorAt - band) * 0.82) / (word.length * 0.66))
  const [run, stop] = [lamp('RUN', lamps), lamp('STOP', lamps, 'red')]
  const turn = lamps.run ? -45 : 45
  return (
    housing(0, 0, w, h, BLUE, 1.2) +
    box(0.4, 0.4, w - 0.8, band, { fill: BAND, r: 1 }) +
    box(0.4, band - 1, w - 0.8, 1.4, { fill: BAND }) +
    box(0.9, band + 0.6, 1, h - band - 3, { fill: '#FFFFFF', opacity: 0.18 }) +
    label(w * 0.42 + size * 0.24, (doorAt + band) / 2, word, {
      size,
      color: WHITE,
      weight: 700,
      anchor: 'middle',
      rotate: -90,
      max: (doorAt - band) * 0.86,
    }) +
    seam(0.6, doorAt, w - 0.6, doorAt) +
    (large
      ? label(w / 2, 5.2, model.name, { size: 3.4, color: WHITE, weight: 700, anchor: 'middle', max: w - 6 }) +
        led(w / 2 - 3.4, 8.6, run[1], run[2], { r: 0.9, name: 'RUN' }) +
        label(w / 2 - 5.4, 9.3, 'RUN', { size: 2, color: WHITE, anchor: 'end' }) +
        led(w / 2 + 3.4, 8.6, stop[1], stop[2], { r: 0.9, name: 'STOP' }) +
        label(w / 2 + 5.4, 9.3, 'STOP', { size: 2, color: WHITE }) +
        label(w / 2, 13.4, 'PAU/REM', { size: 1.8, color: WHITE, anchor: 'middle' }) +
        keySwitch(w / 2, 22, 6.8, turn) +
        label(w / 2 - 8.4, 22.6, 'RUN', { size: 2, color: WHITE, anchor: 'end' }) +
        label(w / 2 + 8.4, 22.6, 'STOP', { size: 2, color: WHITE })
      : label(3, 8.4, model.name, { size: 3.8, color: WHITE, weight: 700, max: 15 }) +
        ledColumn(w - 8.7, 5.5, 5.2, [run, stop], { size: 2, r: 0.95, side: 'left', color: WHITE }) +
        box(w - 13, 26.4, 9.4, 13.4, { fill: '#0F1214', r: 1.4, stroke: '#0A4A63', sw: 0.4 }) +
        keySwitch(w - 8.3, 33.1, 3.4, turn)) +
    openMark(3, h - 5, WHITE, 2.4)
  )
}

const rackName = (s: Scene): Scene => ({ ...s, model: { ...s.model, name: s.model.name.replace(' CPU', '') } })

const masterK: Template = (s) =>
  s.param<string>('body', 'block') === 'block' ? blockUnit(s, 'MASTER-K120S') : rackCpu(rackName(s), 'MASTER-K')

const glofa: Template = (s) =>
  s.param<string>('body', 'block') === 'block' ? blockUnit(s, 'GLOFA GM7U') : rackCpu(rackName(s), 'GLOFA')

/** Slim XBM of the S type. The channel lamps stand on the dark edges: inputs left, outputs right. */
const xbmS: Template = ({ w, h, model, lamps }) => {
  const edge = (x: number, count: number, side: 'in' | 'out') =>
    each(count, (i) =>
      led(x, 10.2 + i * 1.75 + Math.floor(i / 8) * 1.4, false, 'green', {
        w: 2.4,
        h: 1,
        off: '#6B7074',
        io: [side, i],
      }),
    )
  return (
    railClip(w / 2 - 4, h - 0.8) +
    housing(0, 0, w, h, '#3A3C40', 1.2) +
    box(4.3, 0.5, 21.6, h - 1, { fill: '#CDCFDD', r: 0.9 }) +
    edge(2.3, model.digital_inputs ?? 8, 'in') +
    edge(w - 2.1, model.digital_outputs ?? 8, 'out') +
    redTag(5.2, 1.8, 10, 4.4) +
    label(5.2, 9.8, model.name, { size: 2.6, weight: 700, color: INK, max: 19 }) +
    ledColumn(w - 7.2, 12.6, 3.6, threeLamps(lamps), { size: 1.9, r: 0.85, side: 'left', color: INK }) +
    label(11.8, 22.6, 'RS-232C', { size: 1.8, color: INK, anchor: 'middle' }) +
    miniDin(11.8, 29.3, 5.5, [2, 4, 6, 1, 3, 5], 90) +
    label(21.6, 26, 'RUN', { size: 1.7, color: INK, anchor: 'middle' }) +
    slider(20.4, 27, 2.4, 6.2, lamps.run ? 0 : 1) +
    label(21.6, 35.2, 'STOP', { size: 1.7, color: INK, anchor: 'middle' }) +
    (/-DR/.test(model.name)
      ? each(2, (i) => plugColumn(i ? 17.7 : 5.9, 52, 7, 33.6, 9))
      : each(2, (i) => milHeader(i ? 16 : 6, 40, 7.9, 45, 20, 9.8))) +
    label(w - 5, h - 1.6, 'LS', { size: 2.4, color: INK, weight: 700, anchor: 'end' })
  )
}

const xbmH: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const mil = param<string>('conn', 'mil') === 'mil'
  const numbers = (x: number, side: string) =>
    label(x, 20.6, side, { size: 2, color: WHITE, anchor: 'middle' }) +
    each(20, (i) =>
      label(x, 28.2 + i * 2.54, String(20 - i).padStart(2, '0'), { size: 1.7, color: WHITE, anchor: 'middle' }),
    )
  const poles = (y: number, names: string[]) =>
    plugColumn(28.1, y, 7.7, names.length * 3.5 + 1.6, names.length) +
    names
      .map((name, i) => label(26.8, y + 3.2 + i * 3.5, name, { size: 1.9, color: WHITE, anchor: 'end', max: 3.6 }))
      .join('')
  const eight = Array.from({ length: 8 }, (_, i) => `0${i}`)
  return (
    railClip(w / 2 - 4, h - 0.8) +
    housing(0, 0, w, h, '#5F6672', 1.2) +
    box(0.4, 0.4, w - 0.8, 13.6, { fill: '#16181A', r: 0.9 }) +
    label(4.4, 3, 'XGB', { size: 2.4, color: WHITE, weight: 700 }) +
    ledColumn(3.1, 5, 3, threeLamps(lamps), { size: 1.8, w: 4.6, h: 1.4, color: WHITE }) +
    label(w - 1.6, 2.9, model.name, { size: 2.2, color: WHITE, weight: 600, anchor: 'end', max: 20 }) +
    // Four rows of eight: inputs first, then outputs.
    each(4, (r) =>
      each(8, (c) => {
        const channel = (r % 2) * 8 + c
        return channel < (r < 2 ? di : dq)
          ? led(w - 24 + c * 2.4, 5 + r * 2.4, false, 'green', {
              r: 0.6,
              off: '#4F585E',
              io: [r < 2 ? 'in' : 'out', channel],
            })
          : ''
      }),
    ) +
    label(w - 1.6, 6.9, 'IN', { size: 1.7, color: WHITE, anchor: 'end' }) +
    label(w - 1.2, 11.7, 'OUT', { size: 1.7, color: WHITE, anchor: 'end' }) +
    cover(0.6, 15.5, 21, 20.5, '#6C7380') +
    box(17.8, 22.4, 2, 7, { fill: '#525A66', r: 0.6, stroke: '#2B3036', sw: 0.2 }) +
    label(3, 21, 'LS', { size: 3.6, color: WHITE, weight: 700 }) +
    openMark(3, 27, WHITE, 1.9) +
    label(3, 31.4, 'MODE S/W', { size: 1.7, color: WHITE }) +
    label(3, 34.2, 'USB', { size: 1.7, color: WHITE }) +
    sideRj45(5.6, 38.6, 14.4, 16.8, lamps.link) +
    label(4.6, 42, 'LINK', { size: 1.6, color: WHITE, anchor: 'middle', rotate: -90 }) +
    label(4.6, 52, 'TX/RX', { size: 1.6, color: WHITE, anchor: 'middle', rotate: -90 }) +
    label(21.7, 47, '10/100 BASE-TX', { size: 1.6, color: WHITE, anchor: 'middle', rotate: -90 }) +
    plugColumn(5.6, 57.5, 7.6, 28.7, 5, { ends: 4.7, flip: true }) +
    label(14, 61, 'RS-485', { size: 1.8, color: WHITE }) +
    each(5, (i) => label(16, 65.4 + i * 3.54, ['-', '+', 'SG', 'TX', 'RX'][i]!, { size: 1.9, color: WHITE })) +
    label(14, 84.2, 'RS-232C', { size: 1.8, color: WHITE }) +
    (mil
      ? milHeader(26.7, 15.4, 9.1, 71, 40, 10.1) + numbers(24.6, 'B') + numbers(38.2, 'A')
      : poles(14.6, [...eight, 'COM']) +
        label(38.6, 31, 'IN', { size: 1.8, color: WHITE, anchor: 'middle', rotate: -90 }) +
        // The manual of the relay type does not say which pole is which.
        poles(49, dq < 8 ? Array(10).fill('') : [...eight, '', 'COM']) +
        label(38.6, 67.4, 'OUT', { size: 1.8, color: WHITE, anchor: 'middle', rotate: -90 }))
  )
}

const xbm: Template = (s) => (s.param<string>('gen', 's') === 's' ? xbmS(s) : xbmH(s))

/** Compact XBC and XEC of the H type: closed terminal covers and a darker band between them. */
function xgbBlock(s: Scene) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const flap = h * 0.28
  // The name and the lamps need a fixed width; the channel field takes what is left of its share.
  const name = w * 0.27
  const field = Math.max(w * 0.39, name + 17.4)
  const fieldW = w * 0.69 - field
  const perRow = (fieldW - 8.4) / 15 >= 2 ? 16 : 8
  const from = field + 6.4
  const pitch = Math.min(2.9, (fieldW - 8.4) / (perRow - 1))
  const slots = w > 130 ? 2 : 1
  const poles = (count: number, y: number) => {
    const need = Math.min(count, Math.floor((w - 12) / 4))
    const step = (w - 12) / need
    return each(need, (i) => box(6 + (i + 0.5) * step - 1.2, y, 2.4, 2.6, { fill: '#1E2326', r: 0.4 }))
  }
  const door = (y: number, top: boolean) =>
    cover(1, y, w - 2, flap - 1, '#B5B8B6', 1) +
    each(Math.floor((w - 12) / 3), (i) =>
      line(6 + i * 3, y + (top ? 6 : 3), 6 + i * 3, y + flap - (top ? 9 : 12), '#7F8583', 0.3, 0.45),
    ) +
    box(6, top ? y + flap - 7.4 : y + 2.2 - 0.6, w - 12, 0.3, { fill: '#7F8583', opacity: 0.6 })
  const band = flap + 1
  return (
    railClip(w * 0.2, -1.4) +
    railClip(w * 0.75, -1.4) +
    railClip(w * 0.2, h - 0.8) +
    railClip(w * 0.75, h - 0.8) +
    housing(0, 0, w, h, '#A6AAA8', 1.5) +
    door(0.8, true) +
    door(h - flap + 0.2, false) +
    poles(di + Math.ceil(di / 16) + 3, 2) +
    poles(dq + Math.ceil(dq / 4) + 3, h - 4.6) +
    arrow(w / 2, flap - 4, 1.4, 90, '#4C5352') +
    arrow(w / 2, h - flap + 4.6, 1.4, -90, '#4C5352') +
    box(1, band, w - 2, h - 2 * band, { fill: '#8E9290' }) +
    seam(1, band, w - 1, band) +
    seam(1, h - band, w - 1, h - band) +
    cover(2, band + 1.6, w * 0.23, h - 2 * band - 3.2, '#A3A7A5') +
    openMark(4, band + 6.4, INK) +
    label(4, h - band - 8, 'RUN/STOP', { size: 1.8, color: INK, max: w * 0.2 }) +
    label(4, h - band - 4.4, 'USB · RS-232C', { size: 1.8, color: INK, max: w * 0.2 }) +
    redTag(name, band + 2, 10, 4.4) +
    label(name, band + 10, model.name, { size: 2.4, weight: 700, color: '#14181A', max: 16 }) +
    ledColumn(name + 1.4, band + 16, 5.2, threeLamps(lamps), { size: 2.1, w: 2.6, h: 1.5, color: '#14181A' }) +
    box(field, band + 1.6, fieldW, h - 2 * band - 3.2, { fill: '#6F7573', r: 0.8 }) +
    label(from - 1.6, band + 6.6, 'IN', { size: 1.7, color: WHITE, anchor: 'end', weight: 700 }) +
    channels(from, band + 6.6, di, 'in', { perRow, pitch, color: WHITE, off: '#525A5A' }) +
    label(from - 1.6, h - band - 10.4, 'OUT', { size: 1.7, color: WHITE, anchor: 'end', weight: 700 }) +
    channels(from, h - band - 10.4, dq, 'out', { perRow, pitch, color: WHITE, off: '#525A5A' }) +
    each(slots, (i) => {
      const sw = (w * 0.19) / slots
      return cover(w * 0.7 + i * sw, band + 2, sw - 1, h - 2 * band - 11, '#A3A7A5')
    }) +
    label(w * 0.885, h - band - 3.4, 'LS', { size: 4, weight: 700, color: '#14181A', anchor: 'end' }) +
    cover(w * 0.905, band + 3, w * 0.075, h - 2 * band - 6, '#A3A7A5') +
    vents(w * 0.905 + 1.2, band + 6, w * 0.075 - 2.4, h - 2 * band - 12, 6)
  )
}

/** Screws in one row of the terminals of XBC and XEC, by width. */
const SCREWS: Record<number, number> = { 100: 7, 135: 12, 161: 15, 210: 21 }

/** Compact XBC and XEC of the E and SU types with both terminal rows open, as the manuals show them. */
function xgbOpen(s: Scene) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const usbPort = portCount(model, 'usb_mini') > 0
  const iec = model.name.startsWith('XEC')
  const screws = SCREWS[w] ?? Math.floor((w - 43) / 7.6)
  const small = w < 120
  const large = w > 150
  const from = 32
  const pitch = small || large ? 3 : 2.4
  const slot = large ? 36 : small ? 36 : 38
  const slots = small ? 1 : 2
  const body = '#D3D6D4'
  const frame = (y: number) =>
    box(30.5, y, screws * 7.6 + 10.8, 17.4, { fill: '#E4E6E4', r: 0.6, stroke: '#7F8583', sw: 0.25 }) +
    // The SU types hold their removable blocks with a screw at both ends.
    (usbPort ? each(2, (i) => screw(i ? 37.7 + screws * 7.6 : 34, y + (i ? 5 : 13.3), 2.2, i * 30)) : '')
  const option = (x: number) =>
    path(`M${f(x)} 19.6h${slot - 4}l3 3v47h${1 - slot}Z`, { fill: '#C9CDCA', stroke: '#6F7573', sw: 0.3 }) +
    each(2, (i) =>
      box(x + slot * 0.24, i ? 67.4 : 18.7, slot * 0.5, 2.6, { fill: '#AEB3B0', r: 0.4, stroke: '#6F7573', sw: 0.25 }),
    )
  const last = w - 4
  return (
    each(2, (i) =>
      group(
        i ? w - 14 : 5.4,
        i ? h - 1.5 : -2.9,
        box(0, 0, 8.4, 4.4, { fill: body, r: 1.6, stroke: '#7F8583', sw: 0.25 }) +
          disc(4.2, i ? 2.4 : 2, 1.2, { fill: '#5B605E' }),
      ),
    ) +
    (large ? each(2, (i) => railClip(w * (i ? 0.64 : 0.28), h - 0.8)) : railClip(w * 0.46, h - 0.8)) +
    housing(0, 0, w, h, body, 1.5) +
    box(6.8, 5.6, 16, 3.2, { fill: RED, r: 0.3 }) +
    label(8, 8.1, 'XGB', { size: 2.6, color: '#FFFFFF', weight: 700 }) +
    label(6.8, 11.6, model.name, { size: 2.4, weight: 700, color: INK, max: 18 }) +
    ledColumn(11.2, 14.2, 3.6, threeLamps(lamps), { size: 2, w: 1.7, h: 1.7, color: INK }) +
    label(14.3, 53.6, 'LS', { size: 3.4, color: INK, weight: 700, anchor: 'middle' }) +
    // The field with the sockets for the programming computer.
    box(0.6, 56, 25.7, 31, { fill: '#BFC4C1', r: 0.6, stroke: '#7F8583', sw: 0.3 }) +
    label(6.4, 60.4, 'RUN', { size: 1.4, color: INK, anchor: 'end' }) +
    slider(7.2, 58.7, 3.2, 6.6, lamps.run ? 0 : 1) +
    label(6.4, 65, 'STOP', { size: 1.4, color: INK, anchor: 'end' }) +
    (usbPort
      ? usb(12.6, 58.1, 'mini', true)
      : box(12, 57.6, 5.4, 8.6, { fill: '#D3D6D4', r: 0.4, stroke: '#7F8583', sw: 0.3 })) +
    disc(14.3, 77.8, 7.9, { fill: '#D3D6D4', stroke: '#7F8583', sw: 0.3 }) +
    miniDin(14.3, 77.8, 5.6, [6, 5, 4, 3, 2, 1]) +
    frame(0.4) +
    screwRows(37.7, [5, 13.3], 7.6, 3.5, [
      [3, 2],
      [screws - 3, screws - 2],
    ]) +
    frame(h - 17.8) +
    screwRows(37.9, [h - 13, h - 4.8], 7.6, 3.7, [
      [2, 1],
      [screws - 3, screws - 2],
      [1, 1],
    ]) +
    channels(from, small ? 35 : 26, di, 'in', {
      perRow: small ? di : di / 2,
      pitch,
      row: large ? 6.8 : 5.4,
      square: true,
      text: twoDigits(iec, 'in'),
    }) +
    label(from - 0.7, small ? 38.6 : large ? 36.4 : 35, 'IN', { size: 1.8, color: INK, weight: 600 }) +
    label(from - 0.7, small ? 54.8 : 55.6, 'OUT', { size: 1.8, color: INK, weight: 600 }) +
    channels(from, small ? 58 : 58.8, dq, 'out', {
      perRow: small ? dq : dq / 2,
      pitch,
      row: large ? 6.6 : 5.6,
      below: true,
      square: true,
      text: twoDigits(iec, 'out'),
    }) +
    each(slots, (i) => option(last - (slots - i) * (slot + 1.4) + 1.4))
  )
}

/** Compact U type: pale supply part, processor and channel part side by side under one dark band. */
function xgbUltimate(s: Scene) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const holes = (y: number, rows: number) =>
    each(3, (c) => each(rows, (r) => box(48.6 + c * 2, y + r * 2.04, 0.95, 0.95, { fill: '#6E7371' })))
  const strip = (x: number, o: string[], flip: boolean) =>
    each(2, (k) => {
      const names = k ? o : [...'01234567']
      const y = k ? 48.9 : 17.4
      return (
        plugColumn(x, y, 7.4, names.length * 3.5 + 1.6, names.length, { flip }) +
        names
          .map((name, i) =>
            label(flip ? x + 8.3 : x - 0.9, y + 3.2 + i * 3.5, name, {
              size: name.length > 1 ? 1.4 : 1.8,
              color: WHITE,
              anchor: flip ? 'start' : 'end',
            }),
          )
          .join('')
      )
    })
  const right: Row[] = [lamp('SD STATE', lamps), lamp('RD/WR', lamps)]
  return (
    railClip(37, h - 0.8) +
    railClip(108, h - 0.8) +
    housing(0, 0, w, h, '#5A5D61', 1.5) +
    each(5, (i) => line(10.4 + i * 0.9, 0.6, 10.4 + i * 0.9, h - 0.6, '#2B2E31', 0.25)) +
    housing(14.4, 0.2, 43, h - 0.4, '#D2D3D1', 1) +
    box(17, 14.1, 29.4, 3.4, { fill: RED, r: 0.3 }) +
    label(18, 16.9, 'XGB', { size: 2.8, color: '#FFFFFF', weight: 700 }) +
    label(18, 21.4, model.name, { size: 2.9, weight: 700, color: INK, max: 27 }) +
    holes(1.6, 28) +
    label(51, 62.6, 'LS', { size: 3.6, weight: 700, color: INK, anchor: 'middle' }) +
    seam(14.4, 64.4, 57.4, 64.4) +
    box(30.8, 65.6, 10, 2, { fill: '#A9ADAB', r: 0.4, stroke: '#6E7371', sw: 0.2 }) +
    holes(69, 9) +
    arrow(36, 85.6, 1.6, -90, INK) +
    line(34.6, 88, 37.4, 88, INK, 0.4) +
    seam(66.3, 0.6, 66.3, h - 0.6) +
    seam(108.3, 0.6, 108.3, h - 0.6) +
    box(66.7, 0.5, w - 67.3, 13.6, { fill: '#141618', r: 0.6 }) +
    ledColumn(71, 4, 3.3, threeLamps(lamps), { size: 2, r: 0.75, color: WHITE }) +
    label(93.8, 4.7, 'SD', { size: 2, color: WHITE }) +
    right
      .map(
        ([name, lit, color], i) =>
          led(92, 7.3 + i * 3.3, lit, color, { r: 0.75, name }) +
          label(93.8, 8 + i * 3.3, name.replace('SD ', ''), { size: 2, color: WHITE }),
      )
      .join('') +
    channels(112.6, 5, di, 'in', { perRow: 16, pitch: 2.3, color: WHITE, off: '#4F585E' }) +
    channels(112.6, 11.2, dq, 'out', { perRow: 16, pitch: 2.3, color: WHITE, off: '#4F585E' }) +
    label(110.7, 5.5, 'IN', { size: 1.4, color: WHITE, anchor: 'end' }) +
    label(110.7, 11.7, 'OUT', { size: 1.4, color: WHITE, anchor: 'end' }) +
    // Mode switch, USB and memory card lie behind this door.
    cover(67.4, 14.6, 40.4, 30.6, '#696D72') +
    box(68.2, 24.6, 1.8, 10, { fill: '#4A4D51', r: 0.4 }) +
    openMark(73, 21, WHITE, 2.4) +
    label(73, 34, 'MODE S/W', { size: 2, color: WHITE }) +
    label(73, 37.6, 'USB', { size: 2, color: WHITE }) +
    label(73, 41.2, 'SD', { size: 2, color: WHITE }) +
    cover(95.4, 45.6, 12.4, 6.6, '#696D72', 0.6) +
    each(
      portCount(model, 'ethernet'),
      (i) =>
        sideRj45(77.8, 48.6 + i * 20.8, 14.2, 16.4, lamps.link) +
        box(93, 55.6 + i * 20.8, 7.4, 2.3, { fill: '#D2D3D1', r: 0.3 }) +
        label(96.7, 57.4 + i * 20.8, `TX${i + 1}`, { size: 1.8, color: INK, anchor: 'middle', weight: 600 }),
    ) +
    label(117.4, 16.5, 'IN', { size: 1.8, color: WHITE, anchor: 'middle', weight: 600 }) +
    label(134.3, 16.5, 'OUT', { size: 1.8, color: WHITE, anchor: 'middle', weight: 600 }) +
    strip(113.7, [...'89ABCDEF', 'COM', 'COM'], true) +
    strip(130.6, [...'89ABCDEF', '+', 'COM'], false)
  )
}

const xgb: Template = (s) => {
  const body = s.param<string>('body', 'h')
  return body === 'u' ? xgbUltimate(s) : body === 'h' ? xgbBlock(s) : xgbOpen(s)
}

/** The pale XGT module shared by XGK, XGI and XGR with its release tab on top. */
const xgtModule = ({ w, h }: Scene) =>
  housing(0, 0, w, h, PALE, 1.2) +
  box(w / 2 - 4, 0, 8, 1.6, { fill: '#8C908E', r: 0.4, stroke: '#000000', sw: 0.15 }) +
  box(0.7, 2, 0.7, h - 5, { fill: '#FFFFFF', opacity: 0.45 })

/** The ribs that run down the front below the lamps. */
const ribs = (x: number, w: number, from: number, to: number, count = 5) =>
  each(count, (i) => {
    const at = x + ((i + 0.5) * w) / count
    return line(at, from, at, to, '#6F7472', 0.3)
  })

const xgk: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const rows: Row[] = [runStop(lamps), ...['REM', 'ERR', 'PS', 'BAT', 'CHK'].map((x) => lamp(x, lamps))]
  const lan = portCount(model, 'ethernet') > 0
  const name = param<string>('label', model.name)
  // The door of the XGI sits lower, and its network socket has the latch on the other side.
  const xgi = name.startsWith('XGI')
  const door = (lan ? 54 : 44.1) + (xgi ? 3.5 : 0)
  const low = lan ? door + 13.3 : h - 1.4
  const y0 = door + 19.9
  return (
    xgtModule(s) +
    label(2.4, 4.5, name, { size: 2.7, color: '#101416', weight: 700, max: 16.6 }) +
    box(19.4, 0.6, 3.8, 24.8, { fill: '#2A2C2F', r: 0.4 }) +
    rows
      .map(([text, lit, color], i) => {
        const y = 6.3 + i * 3.3
        return (
          led(21.3, y, lit, color, { w: 2.6, h: 1.8, off: '#6B7074', name: text }) +
          label(18.6, y + 0.75, text, { size: 2, color: INK, anchor: 'end' })
        )
      })
      .join('') +
    cover(1, door + 0.5, w - 2, low - door - 0.8, '#D4D6D3', 0.8) +
    box(2.6, door + 3, 15.4, low - door - 6, { fill: '#C3C6C2', r: 0.8, opacity: 0.8 }) +
    box(2.6, door + 3, 15.4, 0.4, { fill: '#000000', opacity: 0.18 }) +
    path(lan ? `M0.6 ${door}H17.4V${f(door - 3.3)}H${w - 0.6}` : `M0.6 ${door}H${w - 0.6}`, {
      stroke: '#3C4246',
      sw: 0.4,
    }) +
    ribs(19.4, 3.8, 25.6, lan ? low : h - 1.6) +
    (lan
      ? seam(0.6, low, w - 0.6, low) +
        box(8.4, y0 - 0.5, 15.4, 15, { fill: '#E1E3E0', r: 0.4, stroke: '#4A5053', sw: 0.3 }) +
        sideRj45(9, y0, 14.2, 14, lamps.link, !xgi) +
        // LINK is the yellow lamp. With the latch to the left it would otherwise be the lower one.
        (xgi && lamps.link
          ? each(2, (i) => box(10.05, y0 + (i ? 11.25 : 0.33), 2.17, 2.42, { fill: i ? LED.green : LED.yellow }))
          : '') +
        label(7.8, y0 + 3.1, 'LINK', { size: 1.7, color: INK, anchor: 'end' }) +
        label(7.8, y0 + 13.1, 'TX/RX', { size: 1.7, color: INK, anchor: 'end' }) +
        label(w / 2, y0 + 17.2, '10/100 BASE-TX', { size: 2, color: INK, anchor: 'middle' })
      : '')
  )
}

/** One digit of a seven segment display; only the middle bar lights, because its text is not read. */
const digit = (x: number, y: number, w: number, h: number, lit: boolean) =>
  path(`M${f(x)} ${f(y)}h${f(w)}v${f(h)}h${f(-w)}Z`, { stroke: '#3A1C1E', sw: 0.8 }) +
  line(x + 0.5, y + h / 2, x + w - 0.5, y + h / 2, lit ? '#FF4A3E' : '#3A1C1E', 0.9)

/** Optical socket with its two openings above each other. */
const fiberSocket = (cx: number, cy: number) =>
  part(
    'connector',
    box(cx - 5.8, cy - 7.2, 11.6, 14.4, { fill: '#4B5359', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
      each(
        2,
        (i) =>
          box(cx - 3.4, cy - 5.8 + i * 6, 6.8, 5.6, { fill: '#15191C', r: 0.4 }) +
          disc(cx, cy - 3 + i * 6, 1.5, { fill: '#D9DDE0', stroke: '#5E676C', sw: 0.4 }),
      ),
  )

const xgr: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const fiber = param<string>('media', 'copper') === 'fiber'
  const small = { size: 1.6, w: 1.5, h: 1.1, color: WHITE, off: '#5C6469' }
  // Ring, ports and the other processor are not read, so their lamps stay dark.
  const dark = (name: string, color: keyof typeof LED = 'green'): Row => [name, false, color]
  const tag = (y: number, text: string) =>
    box(1.6, y - 2.4, text.length * 1.3 + 2, 3.2, { fill: '#17191B' }) +
    label(2.4, y, text, { size: 2.2, color: WHITE, weight: 700 })
  const ways = (cy: number, first: string, second: string) =>
    label(6.4, cy - 2.4, first, { size: 1.8, color: INK, anchor: 'end' }) +
    label(6.4, cy + 3.8, second, { size: 1.8, color: INK, anchor: 'end' })
  return (
    xgtModule(s) +
    box(1.3, 0.8, w - 2.5, 14.8, { fill: '#17191B', r: 0.8 }) +
    label(3, 4, model.name, { size: 2.3, color: WHITE, weight: 700, max: 22 }) +
    each(
      2,
      (i) =>
        label(1.9, 7.6 + i * 4.2, String(i + 1), { size: 1.8, color: WHITE }) +
        line(3.3, 5.6 + i * 4.2, 3.3, 8.8 + i * 4.2, WHITE, 0.25) +
        ledColumn(9.2, 6.2 + i * 4.2, 2, [dark('ACT', 'yellow'), dark('LINK')], { ...small, side: 'left' }),
    ) +
    ledColumn(17.2, 6.2, 4.2, [dark('RING'), lamp('RED', lamps)], { ...small, side: 'left' }) +
    ledColumn(28, 6.2, 2.1, [lamp('MASTER', lamps), dark('CPU-A'), dark('CPU-B')], { ...small, side: 'left' }) +
    box(32.6, 3, 19.6, 10.4, { fill: '#0A0B0C', r: 0.5, stroke: '#3C4246', sw: 0.3 }) +
    each(4, (i) => digit(34.2 + i * 4.6, 4.6, 3, 7.2, lamps.power)) +
    tag(19.6, 'Sync.') +
    label(8.4, 25.6, 'Rx', { size: 1.8, color: INK, anchor: 'end' }) +
    label(8.4, 31.8, 'Tx', { size: 1.8, color: INK, anchor: 'end' }) +
    fiberSocket(16.2, 28.1) +
    each(2, (i) => {
      const cy = 53.8 + i * 27.4
      return (
        tag(cy - 9.4, `PORT${i + 1}`) +
        ways(cy, 'Tx', 'Rx') +
        (fiber ? fiberSocket(13.2, cy) : sideRj45(7.4, cy - 7.2, 13, 14.4))
      )
    }) +
    label(2.4, h - 2.2, model.name, { size: 1.5, color: INK, max: 22 }) +
    seam(27.6, 16.2, 27.6, h - 1) +
    cover(28.2, 16.6, w - 29, 31.6, '#D4D6D3', 0.8) +
    ledColumn(47.6, 22.8, 3, [runStop(lamps), ['WAR', lamps.warning, 'yellow'], lamp('ERR', lamps)], {
      size: 1.9,
      w: 2.4,
      h: 1.6,
      side: 'left',
      color: INK,
    }) +
    ribs(45.6, 4, 31.6, 47.8) +
    openMark(30, 41, INK, 2) +
    box(28, 48.8, w - 28.8, 14.4, { fill: '#E1E3E0', r: 0.4, stroke: '#4A5053', sw: 0.3 }) +
    ['RUN', 'REM', 'STOP']
      .map((t, i) => label(35.4 + i * 7, 51.4, t, { size: 1.8, color: INK, anchor: 'middle', weight: 600 }))
      .join('') +
    keySwitch(42.4, 57.4, 4.4, lamps.run ? -45 : 45) +
    // USB and RS-232C lie behind the lower door.
    cover(28.2, 63.8, w - 29, h - 65, '#D4D6D3', 0.8) +
    path(`M28.4 67.4H42V64.4`, { stroke: '#3C4246', sw: 0.35 }) +
    ribs(45.6, 4, 64.4, h - 1.8) +
    openMark(30, 71.4, INK, 2) +
    label(30, 89, 'USB', { size: 1.8, color: INK }) +
    label(30, 92.4, 'RS-232C', { size: 1.8, color: INK })
  )
}

const xmc: Template = ({ w, h, model, lamps, param }) => {
  const serial = param<string>('variant', 'a') === 'c'
  // Only RUN is green on this controller; it is dark in STOP.
  const rows: [string, Row][] = [
    ['PWR', lamp('POWER', lamps, 'red')],
    ['RUN', ['RUN/STOP', lamps.run, 'green']],
    ['ERR', lamp('ERR', lamps)],
    ['STATE', lamp('SD STATE', lamps, 'red')],
    ['RD/WR', lamp('SD RD/WR', lamps, 'red')],
  ]
  const text = (x: number, y: number, t: string, anchor: 'start' | 'middle' | 'end' = 'start') =>
    label(x, y, t, { size: 1.8, color: WHITE, anchor })
  const plug = (cx: number, y: number, names: string[], flip = false) => {
    const tall = names.length * 3.5 + 11
    return (
      plugColumn(cx - 3.8, y, 7.6, tall, names.length, { fill: '#1B1E21', ends: 4.7, flip }) +
      names.map((name, i) => text(flip ? cx - 5 : cx + 5, y + 7.9 + i * 3.5, name, flip ? 'end' : 'start')).join('')
    )
  }
  const two = (from: number, count: number) =>
    Array.from({ length: count }, (_, i) => String(from + i).padStart(2, '0'))
  const phases = ['A+', 'A-', 'B+', 'B-']
  const title = (x: number, y: number, t: string) =>
    box(x - t.length * 0.7 - 0.9, y - 2.1, t.length * 1.4 + 1.8, 2.8, { stroke: WHITE, sw: 0.2, r: 0.3 }) +
    text(x, y, t, 'middle')
  const signal = (x: number, y: number, io?: ['in' | 'out', number]) =>
    led(x, y, false, 'green', { w: 1.4, h: 1.7, off: '#6B7074', io })
  return (
    railClip(w * 0.2, h - 0.8) +
    railClip(w * 0.7, h - 0.8) +
    housing(0, 0, w, h, '#4C5056', 1.6) +
    each(5, (i) => line(8.6 + i, 0.6, 8.6 + i, h - 0.6, '#2B2E31', 0.25)) +
    // Supply part: its terminals are on the bottom.
    cover(13.6, 1, 43.8, h - 2, '#565B62', 1) +
    label(15.6, 10.6, 'LS', { size: 5, color: WHITE, weight: 700 }) +
    label(15.6, 41.6, 'XGT', { size: 3.4, color: '#C5CBD0', weight: 700 }) +
    label(15.6, 44.8, model.name, { size: 2.6, color: WHITE, weight: 700 }) +
    path('M13.8 46.4H32.6L36.4 43.4H57.2', { stroke: '#23272B', sw: 0.4 }) +
    recess(14.2, 67, 42.6, 3.6, '#3B3F45', 0.6) +
    label(35, 91.8, 'OPEN', { size: 2.2, color: WHITE, anchor: 'middle' }) +
    arrow(35, 93.6, 0.9, 90, WHITE) +
    seam(67.6, 0.6, 67.6, h - 0.6) +
    // Processor part with its upper door open.
    recess(68.2, 1, 42, 43.6, '#33373C') +
    rows
      .map(
        ([t, [name, lit, color]], i) =>
          text(76.4, 7.4 + i * 3.88, t, 'end') + led(78.2, 6.7 + i * 3.88, lit, color, { w: 1.6, h: 1.8, name }),
      )
      .join('') +
    slider(93.4, 9.4, 9.4, 3.2, lamps.run ? 0 : 0.5) +
    text(98.1, 15.2, 'RUN STOP RST', 'middle') +
    part(
      'button',
      disc(98.1, 20.2, 3.1, { fill: '#0E1214', stroke: '#8A939A', sw: 0.3 }) +
        disc(98.1, 20.2, 2.3, { fill: '#3A4248', stroke: '#000000', sw: 0.2 }),
    ) +
    text(98.1, 25.8, 'SD CMD', 'middle') +
    part(
      'card',
      box(72.7, 27.7, 12.3, 12.1, { fill: '#0C0F11', r: 0.5, stroke: '#8A939A', sw: 0.3 }) +
        box(73.8, 29, 10.1, 3.4, { fill: '#3B4349', r: 0.2 }) +
        box(76, 35.4, 7.9, 3.4, { fill: '#3B4349', r: 0.2 }),
    ) +
    text(86, 34.4, 'microSD') +
    usb(97.6, 29.5, 'mini', true) +
    text(103.6, 34.2, 'USB') +
    model.ports
      .filter((p) => p.kind === 'ethernet')
      .map((p, i) => {
        const y = 53 + i * 26.4
        // The state of the EtherCAT side is not read.
        const link = lamps.link && p.label !== 'EtherCAT'
        return (
          box(81.6, y - 5.4, 28.6, 21.6, { fill: '#40444A', r: 0.6 }) +
          label(95.8, y - 2, p.label || 'Ethernet', { size: 2.3, color: WHITE, anchor: 'middle' }) +
          sideRj45(87.5, y, 14.2, 14.6, link) +
          text(76.4, y - 1.9, 'RUN', 'end') +
          led(78.2, y - 2.6, link, 'green', { w: 1.6, h: 1.8 }) +
          text(76.4, y + 5.7, 'ACT', 'end') +
          led(78.2, y + 5, false, 'yellow', { w: 1.6, h: 1.8 })
        )
      })
      .join('') +
    seam(110.6, 0.6, 110.6, h - 0.6) +
    title(118, 3.2, 'IN') +
    plug(118, 4.4, [...phases, ...phases]) +
    plug(118, 47, [...two(0, 8), 'COM', 'COM']) +
    title(137, 3.2, 'OUT') +
    plug(137, 4.4, two(0, 8)) +
    plug(137, 47, [...two(8, 8), '+', 'COM']) +
    // Two rows of lamps: encoder and inputs above, outputs below.
    recess(156.5, 1, 5.2, h - 2, '#33373C', 0.4) +
    (serial
      ? each(3, (i) => signal(i % 2 ? 160.2 : 157.9, i > 1 ? 10.6 : 6.7)) +
        text(156, 7.4, 'TX', 'end') +
        text(162.2, 7.4, 'ERR') +
        text(156, 11.3, 'RX', 'end') +
        each(4, (i) => signal(i % 2 ? 160.2 : 157.9, i > 1 ? 86 : 82)) +
        text(156, 82.7, 'TX', 'end') +
        text(162.2, 82.7, 'ERR') +
        text(156, 86.7, 'RX', 'end') +
        text(162.2, 86.7, 'TER')
      : each(2, (i) => signal(157.9, 6.7 + i * 3.9) + text(156, 7.4 + i * 3.9, i ? 'D/A' : 'A/D', 'end'))) +
    each(4, (i) => {
      const y = 14.4 + [0, 3, 4, 7][i]! * 3.95
      return signal(157.9, y) + text(156, y + 0.7, i % 2 ? 'B' : 'A', 'end')
    }) +
    each(8, (i) => {
      const y = 14.4 + i * 3.95
      return signal(160.2, y, ['in', i]) + text(162.4, y + 0.7, String(i))
    }) +
    each(16, (i) => {
      const y = 48.7 + (i % 8) * 4.01
      return (
        signal(i < 8 ? 157.9 : 160.2, y, ['out', i]) +
        text(i < 8 ? 156 : 162.4, y + 0.7, String(i), i < 8 ? 'end' : 'start')
      )
    }) +
    title(179, 3.2, serial ? 'RS-232C' : 'A/D') +
    plug(179, 4.4, serial ? ['TX', 'RX', 'SG', 'NC', 'NC', 'PE'] : ['V0+', 'I0+', 'COM0', 'V1+', 'I1+', 'COM1'], true) +
    title(179, 45.4, serial ? 'RS-485' : 'D/A') +
    plug(179, 46.8, serial ? ['TRX+', 'TRX-', 'COM', 'NC', 'NC', 'PE'] : ['V0+', 'V0-', 'V1+', 'V1-', 'NC', 'NC'], true)
  )
}

interface Area {
  x: number
  y: number
  w: number
  h: number
}

/** Visible picture in its true size, in the middle of the front. */
function picture({ w, h, model }: Scene): Area {
  const inches = model.screen?.inches ?? 7
  const wide = [4.3, 7, 10.2].includes(inches)
  const px = model.screen
  const ratio = wide ? 16 / 9 : px?.px_width && px.px_height ? px.px_width / px.px_height : 4 / 3
  const ph = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.9) / (ph * ratio), (h * 0.82) / ph)
  const a = { w: ph * ratio * k, h: ph * k }
  return { x: (w - a.w) / 2, y: (h - a.h) / 2, ...a }
}

/** Dark surround and picture; `rim` is the part of the glass that shows around the picture. */
const glass = (a: Area, rim: number, lit: boolean, fill = '#0F1214') =>
  recess(a.x - rim, a.y - rim, a.w + 2 * rim, a.h + 2 * rim, fill, 1) + screen(a.x, a.y, a.w, a.h, lit)

const roundKey = (cx: number, cy: number, r: number, fill: string, text: string, color: string) =>
  disc(cx + 0.2, cy + 0.5, r, { fill: '#000000', opacity: 0.3 }) +
  disc(cx, cy, r, { fill, stroke: '#2A3034', sw: 0.3 }) +
  disc(cx, cy - r * 0.12, r * 0.76, { fill: '#FFFFFF', opacity: 0.14 }) +
  label(cx, cy + 0.9, text, { size: 2.5, color, anchor: 'middle', weight: 700, max: r * 1.7 })

/** Operator keys and display of the small text panel XP10; places in millimetres from the figure of its manual. */
const xpKeys: Template = (s) => {
  const { w, h, lamps } = s
  const inches = s.model.screen?.inches ?? 4.1
  const lw = (inches * 25.4 * 3) / Math.hypot(3, 1)
  const lh = lw / 3
  const x = 75.2 - lw / 2
  const y = 42.4 - lh / 2
  const lit = lamps.power
  const silver = '#E3E6E8'
  const keys: [string, number, string, string][] = [
    ['ESC', 15.3, '#2F8F4C', WHITE],
    ['ALM', 32.7, silver, INK],
    ['▲', 49.6, '#FFFFFF', INK],
    ['▼', 66.9, '#FFFFFF', INK],
    ['◀', 83.5, '#FFFFFF', INK],
    ['▶', 101.2, '#FFFFFF', INK],
    ['SET', 117.7, silver, INK],
    ['ENT', 134.7, RED, WHITE],
  ]
  return (
    housing(0, 0, w, h, '#C9C6C4', 1.6) +
    box(2, 2, w - 4, h - 4, { fill: '#EDEBE9', stroke: '#A29E9C', sw: 0.35, r: 1.2 }) +
    each(28, (i) => line(3, 5 + i * 3, w - 3, 5 + i * 3, '#B9B4B1', 0.2, 0.6)) +
    label(20.2, 14.4, 'XGT', { size: 5.4, color: '#14181A', weight: 700 }) +
    label(130.2, 14.4, 'LS', { size: 4.6, color: '#14181A', weight: 700, anchor: 'end' }) +
    recess(20.2, 20.4, 110, 43.9, '#0C0E10', 0.8) +
    part(
      'screen',
      box(x, y, lw, lh, { fill: lit ? '#9DBB3C' : '#4F5A3A', r: 0.5 }) +
        (lit
          ? box(x + 3, y + 3, lw * 0.44, 3, { fill: '#27330F' }) +
            each(3, (i) => box(x + 3, y + 10 + i * 6, lw * (0.34 - i * 0.05), 2.4, { fill: '#27330F', opacity: 0.8 })) +
            each(3, (i) =>
              box(x + lw * 0.56, y + 9.6 + i * 6, lw * 0.38, 3.2, { stroke: '#27330F', sw: 0.35, opacity: 0.8 }),
            ) +
            each(3, (i) =>
              box(x + lw * 0.56, y + 9.6 + i * 6, lw * (0.28 - i * 0.07), 3.2, { fill: '#27330F', opacity: 0.8 }),
            )
          : ''),
    ) +
    each(4, (i) => roundKey(i < 2 ? 12.9 : 137.1, i % 2 ? 52.5 : 32.2, 5.2, silver, `F${i + 1}`, INK)) +
    box(41.5, 69.2, 67, 17, { fill: '#8E9196', r: 8.5 }) +
    keys.map(([text, cx, fill, color]) => roundKey(cx, 77.7, 6.1, fill, text, color)).join('')
  )
}

/** Front with a narrow band above and below, each crossed by a slanting edge: XP40 and the first iXP. */
const banded = (w: number, h: number, outside: string, inside: string, edge: string) =>
  housing(0, 0, w, h, outside, 1) +
  line(0.6, 4.6, w - 0.6, 2, edge, 0.35) +
  line(0.6, h - 2, w - 0.6, h - 4.6, edge, 0.35) +
  box(1.6, 6.5, w - 3.2, h - 13, { fill: inside, r: 1.4, stroke: edge, sw: 0.5 })

const xp: Template = (s) => {
  if (s.param('keys', false)) return xpKeys(s)
  const { w, h, model, lamps } = s
  const a = picture(s)
  const wide = model.screen?.inches === 7
  // A strip above the picture carries the name and one below it the maker; the wide type has none.
  const strip = wide ? 0 : 9
  const name = model.name.split('-')[0] ?? ''
  const ink = { color: '#2E353C', weight: 700 }
  // The lamp is left of the picture: green while the panel works, red with a fault.
  const [x, y] = wide ? [11, 96.9] : w < 200 ? [26.8, 121.8] : w < 260 ? [11.5, 126.6] : [19.1, 186.4]
  return (
    (wide
      ? banded(w, h, '#B9C0C9', '#C6CCD4', '#8D96A0')
      : housing(0, 0, w, h, '#B9C0C9', 5) +
        box(5, 3.4, w - 10, h - 6.8, { fill: '#C6CCD4', r: 2.4, stroke: '#8D96A0', sw: 0.4 })) +
    box(a.x - 1.5, a.y - strip - 1.5, a.w + 3, a.h + 2 * strip + 3, {
      fill: '#AEB6BF',
      r: 1,
      stroke: '#7C8690',
      sw: 0.35,
    }) +
    screen(a.x, a.y, a.w, a.h, lamps.power) +
    (wide
      ? label(a.x, a.y - 5, name, { size: 4.6, ...ink }) +
        label(166.7, 129, 'LS', { size: 5.4, anchor: 'middle', ...ink })
      : label(a.x + 1, a.y - 3.2, name, { size: 4.6, ...ink }) +
        label(w / 2, a.y + a.h + 6.6, 'LS', { size: 5.4, anchor: 'middle', ...ink })) +
    led(x, y, lamps.power, lamps.error ? 'red' : 'green', { w: 3.8, h: 1.6, name: 'Status' })
  )
}

/** Rubber cover in front of a USB socket. */
const rubberCap = (x: number, y: number, w: number, h: number) => {
  const r = Math.min(w, h) / 2
  const across = w > h
  return (
    box(x, y, w, h, { fill: '#1B2027', r, stroke: '#5E6874', sw: 0.4 }) +
    box(x + 1.4, y + 1.4, w - 2.8, h - 2.8, { stroke: '#39424D', sw: 0.3, r: r - 1.4 }) +
    (across
      ? box(x + w * 0.4, y + h - 2.6, w * 0.2, 1, { fill: '#5E6874', r: 0.5 })
      : box(x + 1.4, y + h * 0.4, 1, h * 0.2, { fill: '#5E6874', r: 0.5 }))
  )
}

const exp: Template = (s) => {
  const { w, h, model, lamps } = s
  const a = picture(s)
  const edge = 3 + w * 0.006
  const inches = model.screen?.inches ?? 7
  // On the eXP2 the frame shows as a broad band above and below the black face.
  const second = s.param<number>('gen', 1) === 2
  const band = !second ? edge : inches < 5 ? 7.8 : inches < 7 ? 6 : inches < 10 ? 9.4 : 16.2
  // The USB socket for the project: none on 4.3 inches, on the left with 5.6 inches, otherwise on the right.
  const usbAt = inches < 5 ? null : inches < 7 ? [17.3, h - 11] : [w - (w > 250 ? 22 : 20.8), h * 0.897]
  return (
    housing(0, 0, w, h, second ? '#46525E' : '#2C3440', 5) +
    box(edge, band, w - 2 * edge, h - 2 * band, { fill: '#0F1214', r: 2.6, stroke: '#566170', sw: 0.35 }) +
    box(a.x - 1, a.y - 1, a.w + 2, a.h + 2, { stroke: '#2B3138', sw: 0.4, r: 0.6 }) +
    screen(a.x, a.y, a.w, a.h, lamps.power) +
    label(w / 2, h * 0.905, 'LS', { size: h * 0.048, color: '#B8C0C8', weight: 700, anchor: 'middle' }) +
    (usbAt ? rubberCap(usbAt[0]! - 12.5, usbAt[1]! - 6.5, 25, 13) : '') +
    led(w / 2, a.y / 2, lamps.power, 'blue', { r: 1, name: 'Power' })
  )
}

const ixp: Template = (s) => {
  const { w, h, lamps, param } = s
  const second = param<number>('gen', 1) === 2
  const a = picture(s)
  // The cover on the left moves the picture a little to the right.
  if (!second) a.x += w * 0.015
  const rim = Math.min(5, a.x * 0.2)
  // The front USB sockets lie behind one long cover: on the left with the lamp in it, on the iXP2 on the right.
  const wide = !second && w < 250
  const cap: Area = second
    ? { x: w * 0.945, y: h * 0.333, w: w * 0.036, h: h * 0.34 }
    : wide
      ? { x: w * 0.027, y: h * 0.49, w: w * 0.076, h: h * 0.397 }
      : { x: w * 0.012, y: h * 0.655, w: w * 0.054, h: h * 0.25 }
  const middle = cap.x + cap.w / 2
  return (
    (second
      ? housing(0, 0, w, h, '#22272E', 6) + box(1.6, 1.6, w - 3.2, h - 3.2, { stroke: '#6C7783', sw: 0.5, r: 4.8 })
      : banded(w, h, '#2C3440', '#353E4B', '#1A2028')) +
    glass(a, rim, lamps.power, '#0B0D0F') +
    rubberCap(cap.x, cap.y, cap.w, cap.h) +
    (param('sensor', false)
      ? box(w * 0.053 - 4, h * 0.16 - 4, 8, 8, { fill: '#15191E', r: 0.8, stroke: '#5E6874', sw: 0.4 }) +
        disc(w * 0.053, h * 0.16, 2.6, { fill: '#2D1A22' })
      : '') +
    label(second ? w / 2 : w * 0.885, h - (h - a.y - a.h - rim) * (second ? 0.36 : 0.5), 'LS', {
      size: Math.min(8, h * 0.034),
      color: '#C5CCD3',
      weight: 700,
      anchor: 'middle',
    }) +
    (second
      ? led(w * 0.958, h * 0.13, lamps.power, 'blue', { w: 4, h: 1.2, name: 'Power' })
      : led(middle, cap.y + h * (wide ? 0.03 : 0.022), lamps.power, 'green', { r: 1.2, name: 'Power' }))
  )
}

export const ls: Record<string, Template> = {
  'ls-master-k': masterK,
  'ls-glofa-gm': glofa,
  'ls-xbm': xbm,
  'ls-xbc': xgb,
  'ls-xec': xgb,
  'ls-xgk': xgk,
  'ls-xgi': xgk,
  'ls-xgr': xgr,
  'ls-xmc': xmc,
  'ls-xp': xp,
  'ls-exp': exp,
  'ls-ixp': ixp,
}
