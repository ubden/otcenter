import {
  box,
  button,
  cardSlot,
  contact,
  cover,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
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
  screw,
  seam,
  slider,
  statusLed,
  statusLeds,
  type Template,
  terminals,
  usb,
  vents,
} from './kit.ts'

const DARK = '#3B4146'
const DARKER = '#2F3539'
const MID = '#5B6268'
const LIGHT = '#D3D8DA'
const INK = '#EEF2F4'
const TEAL = '#00A0A0'
/** Yellow parts of the fail-safe types. */
const SAFE = '#F2C500'

/** Housing of the S7-1500 and the ET 200SP with its raised and lower parts, and the print on it. */
const SLATE = '#56616B'
const RAISED = '#626E79'
const LOWER = '#434C55'
const BLACK = '#14181B'
const PRINT = '#C3CED7'

/** Numbers in a path. */
const mm = (v: number) => Math.round(v * 100) / 100

/** Colour display of the S7-1500: status bar, menu, CPU name and order number. */
function cpuDisplay(x: number, y: number, w: number, h: number, model: Scene['model'], lamps: Lamps, safe: boolean) {
  const bar = lamps.error ? '#D6342B' : lamps.stop || lamps.warning ? '#E0A100' : lamps.run ? '#1FA04B' : '#8A959D'
  return (
    box(x, y, w, h, { fill: lamps.power ? '#DCE5EC' : '#0D1012' }) +
    (lamps.power
      ? box(x, y, w, h * 0.13, { fill: bar }) +
        label(x + w * 0.05, y + h * 0.1, lamps.run ? 'RUN' : lamps.stop ? 'STOP' : '', {
          size: h * 0.1,
          color: '#FFFFFF',
          weight: 700,
        }) +
        box(x, y + h * 0.13, w, h * 0.17, { fill: '#1C2A33' }) +
        each(5, (i) => disc(x + w * (0.12 + i * 0.19), y + h * 0.215, w * 0.068, { fill: i ? '#6F8EA6' : TEAL })) +
        box(x, y + h * 0.3, w, h * 0.12, { fill: '#2F6F86' }) +
        label(x + w * 0.05, y + h * 0.54, model.name, {
          size: Math.min(h * 0.09, w * 0.12),
          color: '#1B252C',
          weight: 600,
          max: w * 0.9,
        }) +
        each(2, (i) =>
          box(x + w * 0.05, y + h * (0.61 + i * 0.09), w * (0.62 - i * 0.2), h * 0.035, { fill: '#9FB2C0' }),
        ) +
        label(x + w * 0.95, y + h * 0.88, model.order_code ?? '', {
          size: h * 0.055,
          color: '#1B252C',
          anchor: 'end',
          max: w * 0.9,
        }) +
        (safe ? box(x, y + h * 0.92, w, h * 0.08, { fill: SAFE }) : '')
      : '')
  )
}

/** Flat arrow key: a triangle in a frame that is open towards the middle of the four. */
const arrowKey = (x: number, y: number, size: number, turn: number) => {
  const a = size / 2
  return group(
    x,
    y,
    line(-a, a * 0.7, -a, -a, PRINT, 0.5) +
      line(-a, -a, a, -a, PRINT, 0.5) +
      line(a, -a, a, a * 0.7, PRINT, 0.5) +
      path(`M0 ${mm(-a * 0.5)}L${mm(a * 0.52)} ${mm(a * 0.42)}H${mm(-a * 0.52)}Z`, { fill: BLACK }),
    turn,
  )
}

/** Four arrow keys around a centre, ESC at the lower left and OK at the lower right. */
function menuKeys(cx: number, cy: number, dx: number, dy: number, size: number, ex: number, ox: number, ey: number) {
  const word = (x: number, text: string, color: string, side: number) =>
    line(x + side * (size / 2), ey - size / 2, x + side * (size / 2), ey + size / 2, color, 0.5) +
    line(x + side * (size / 2), ey + size / 2, x - side * size * 0.36, ey + size / 2, color, 0.5) +
    label(x, ey + size * 0.14, text, { size: size * 0.38, color, anchor: 'middle', weight: 600 })
  return (
    arrowKey(cx, cy - dy, size, 0) +
    arrowKey(cx + dx, cy, size, 90) +
    arrowKey(cx, cy + dy, size, 180) +
    arrowKey(cx - dx, cy, size, 270) +
    word(ex, 'ESC', PRINT, -1) +
    word(ox, 'OK', '#3FC47A', 1)
  )
}

/** Front flap; its lower edge stands lower at the left. */
const flap = (x: number, y: number, w: number, left: number, right: number) =>
  path(
    `M${mm(x)} ${mm(y)}H${mm(x + w)}V${mm(right)}Q${mm(x + w * 0.5)} ${mm(right)} ${mm(x + w * 0.26)} ${mm(left - 0.7)}L${mm(x)} ${mm(left)}Z`,
    { fill: RAISED, stroke: '#0B0F12', sw: 0.3 },
  ) + line(x + 0.3, y + 0.45, x + w - 0.3, y + 0.45, '#FFFFFF', 0.4, 0.25)

/** What shows below the flaps: the shield clamp and the screw on the rail. */
const foot = (x: number, w: number, at: number) =>
  box(x + 0.4, 136, w - 0.8, 10.5, { fill: '#23292E' }) +
  box(x + 0.4, 144, w - 0.8, 2.4, { fill: LOWER }) +
  screw(x + at, 141.6, 3.4)

/** Lamps in a plate at the top edge. No names are printed there, so only the drawing knows them. */
const topLamps = (x: number[], leds: [string, boolean, Parameters<typeof led>[3]][]) =>
  leds.map(([name, lit, color], i) => led(x[i] ?? 0, 4.5, lit, color, { w: 2.1, h: 2.1, name })).join('')

/** Front connector of a compact CPU, 25 mm wide: a label strip between two columns of lamps. */
function frontConnector(x: number, name: string, group: string, text: string, lamps: Lamps) {
  const window = (cx: number, cy: number) => box(cx - 0.8, cy - 1.3, 1.6, 2.6, { fill: BLANK, r: 0.2 })
  return (
    housing(x, 0, 25, 147, SLATE, 0.8) +
    foot(x, 25, 7) +
    flap(x + 0.3, 11.8, 24.4, 142, 138.8) +
    box(x + 4.6, 0.4, 15.9, 10.2, { fill: SLATE, stroke: '#0B0F12', sw: 0.25 }) +
    topLamps(
      [x + 8.3, x + 12.5],
      [
        [`${group} RUN`, lamps.run, 'green'],
        [`${group} ERROR`, false, 'red'],
      ],
    ) +
    box(x + 15.55, 3.45, 2.1, 2.1, { fill: BLANK, r: 0.3 }) +
    label(x + 12.5, 9.2, text, { size: 1.8, color: INK, anchor: 'middle', max: 14.6 }) +
    label(x + 12.5, 14.9, name, { size: 2, color: INK, anchor: 'middle', weight: 600 }) +
    box(x + 6.4, 16.8, 12.4, 107, { fill: '#A9BDCA', stroke: '#2F383F', sw: 0.25 }) +
    each(19, (i) => line(x + 6.4, 22.15 + i * 5.35, x + 18.8, 22.15 + i * 5.35, '#4E5B66', 0.25)) +
    line(x + 12.6, 17.4, x + 12.6, 123.2, '#7E91A0', 0.2) +
    each(20, (i) => window(x + 2.6, 17.9 + i * 5.45) + window(x + 22.4, 17.9 + i * 5.45))
  )
}

/**
 * Closed front as in the plant. Network, card and 24 V are on the underside of the narrow types and behind
 * the flaps of the wide ones, so the front shows none of them.
 */
const s71500: Template = ({ w, h, model, lamps, param }) => {
  const short = model.name.replace(/^CPU\s*/, '')
  const safe = /\d[TH]?F/.test(short)
  const leds = statusLeds(param<string[]>('leds', ['RUN/STOP', 'ERROR', 'MAINT']), lamps)
  const compact = param('onboardIo', false)
  if (compact || w < 60) {
    const blocks = param<string[]>('blocks', [])
    return (
      housing(0, 0, 35, h, SLATE, 0.8) +
      foot(0, 35, 11) +
      flap(0.3, 12.1, 34.4, 142, 138.8) +
      box(4.9, 0.4, 25.2, 10.2, { fill: SLATE, stroke: '#0B0F12', sw: 0.25 }) +
      topLamps([13.4, 17.5, 21.6], leds) +
      label(17.5, 2.6, short, { size: 1.7, color: INK, anchor: 'middle', max: 23 }) +
      box(0.3, 12.1, 34.4, 55.4, { fill: BLACK }) +
      recess(4.9, 19.7, 25.3, 30.5, '#30373C') +
      cpuDisplay(5.6, 20.6, 23.9, 28.8, model, lamps, safe) +
      label(17.5, 59.2, 'SIMATIC', { size: 3.5, color: INK, anchor: 'middle' }) +
      label(17.5, 63.4, 'S7-1500', { size: 3.5, color: INK, anchor: 'middle' }) +
      box(4.2, 76.2, 26.6, 40.1, { fill: SLATE, stroke: '#0B0F12', sw: 0.25, r: 0.5 }) +
      menuKeys(17.5, 93.7, 7.7, 8.3, 8, 10, 25, 110.4) +
      (compact
        ? blocks.map((text, i) => frontConnector(35 + i * 25, `X1${i}`, i ? 'X11/X12' : 'X10', text, lamps)).join('')
        : '')
    )
  }
  if (w < 100) {
    return (
      housing(0, 0, w, h, SLATE, 0.8) +
      foot(0, w, 21) +
      flap(0.3, 12.1, 50.9, 141.4, 138.4) +
      cover(51.5, 11, w - 51.9, 127.3, RAISED, 0.4) +
      seam(0.4, 132, w - 0.4, 132) +
      box(4.6, 0.4, 60.8, 10.4, { fill: SLATE, stroke: '#0B0F12', sw: 0.25 }) +
      topLamps([16.2, 20.2, 24.2], leds) +
      label(20.2, 2.6, short, { size: 1.7, color: INK, anchor: 'middle', max: 30 }) +
      box(0.3, 12.1, 50.9, 67.9, { fill: BLACK }) +
      recess(5, 19.3, 41.2, 53, '#30373C') +
      cpuDisplay(5.7, 20.2, 39.8, 51.3, model, lamps, safe) +
      label(25.6, 77.3, 'SIMATIC S7-1500', { size: 3.6, color: INK, anchor: 'middle' }) +
      box(7.7, 83.6, 34.8, 43.8, { fill: SLATE, stroke: '#0B0F12', sw: 0.25, r: 0.5 }) +
      seam(7.9, 116.6, 42.3, 116.6) +
      menuKeys(25.1, 98.4, 9.4, 6.4, 8.6, 15.7, 34.5, 111)
    )
  }
  // Display with keys at the left, a blank cover, and a narrow part above PROFIBUS or the sync modules.
  const right = w - 35
  return (
    housing(0, 0, w, h, SLATE, 0.8) +
    foot(0, 70, 21) +
    foot(70, right - 70, 17.5) +
    foot(right, 35, 18.9) +
    flap(0.3, 0.4, 69.3, 142, 139) +
    cover(69.9, 0.4, right - 70.1, 138.8, RAISED, 0.4) +
    seam(70, 132, right - 0.3, 132) +
    flap(right + 0.1, 0.4, 34.6, 142.2, 139.2) +
    box(right + 5, 0.4, 24.8, 10.4, { fill: SLATE, stroke: '#0B0F12', sw: 0.25 }) +
    box(10.8, 0.4, 48.2, 10.4, { fill: SLATE, stroke: '#0B0F12', sw: 0.25 }) +
    box(18.4, 0.5, 15, 6.8, { fill: LOWER, r: 0.3 }) +
    topLamps([21.9, 25.9, 29.9], leds) +
    label(25.9, 2.6, short, { size: 1.7, color: INK, anchor: 'middle', max: 14 }) +
    box(5.7, 14.4, 58.7, 112, { fill: SLATE, stroke: '#0B0F12', sw: 0.35, r: 1 }) +
    box(12.6, 14.9, 44.3, 63.6, { fill: BLACK, r: 0.4 }) +
    label(54.6, 18.8, 'SIMATIC', { size: 2.9, color: INK, anchor: 'end' }) +
    label(54.6, 22.2, 'S7-1500', { size: 2.9, color: INK, anchor: 'end' }) +
    cpuDisplay(15.2, 24.7, 39.4, 51.5, model, lamps, safe) +
    menuKeys(34.9, 100.6, 12, 12, 10.6, 16.2, 53.6, 117)
  )
}

const s71200: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const board = { w: 38, h: 44, y: 30.5 }
  const bx = (w > 120 ? 52 : 36) - board.w / 2
  const rows = (count: number, y: number, name: 'DI' | 'DQ') =>
    each(count, (i) => {
      const x = w - 7 - (count - 1 - i) * 3.6 - (i < 8 && count > 8 ? 2.6 : 0)
      return (
        led(x, y, false, 'green', { r: 0.75, io: [name === 'DI' ? 'in' : 'out', i] }) +
        label(x, y - 1.7, String(i % 8), { size: 1.6, color: '#333B41', anchor: 'middle' })
      )
    }) +
    label(w - 9.5 - (count - 1) * 3.6 - (count > 8 ? 2.6 : 0), y + 0.7, name, {
      size: 2.1,
      color: '#333B41',
      anchor: 'end',
      weight: 600,
    })
  return (
    housing(0, 0, w, h, MID) +
    box(1, 21, w - 2, h - 42, { fill: LIGHT }) +
    cover(1.5, 1.5, w - 3, 19, '#4B5258') +
    cover(1.5, h - 20.5, w - 3, 19, '#4B5258') +
    each(
      Math.floor((w - 18) / 5),
      (i) =>
        box(9 + i * 5, 14.5, 2.6, 3.4, { fill: '#23292D', r: 0.4 }) +
        box(9 + i * 5, h - 18, 2.6, 3.4, { fill: '#23292D', r: 0.4 }),
    ) +
    label(6, 9.5, 'S7-1200', { size: 4.2, color: INK, weight: 600 }) +
    label(w - 6, 9.5, model.name, { size: 3.6, color: INK, anchor: 'end', max: w * 0.45 }) +
    seam(1, 21, w - 1, 21) +
    seam(1, h - 21, w - 1, h - 21) +
    ledColumn(4, 37, 6, statusLeds(['RUN/STOP', 'ERROR', 'MAINT'], lamps), {
      size: 1.9,
      w: 2.4,
      h: 1.5,
      color: '#333B41',
    }) +
    (param('failsafe', false) ? each(2, (i) => box(i ? w - 2 : 0, 38, 2, 24, { fill: SAFE, r: 0.3 })) : '') +
    cover(bx, board.y, board.w, board.h, '#E5E8EA', 1.4) +
    box(bx + 4, board.y + 5.5, board.w - 8, 8, { fill: '#C4CACD', r: 0.8 }) +
    vents(bx + 6, board.y + 24.5, board.w - 12, 14, 5, { color: '#6C767C' }) +
    rows(di, 25.6, 'DI') +
    rows(dq, h - 23.6, 'DQ') +
    each(
      portCount(model, 'ethernet'),
      (i) =>
        box(5 + i * 17, h - 14, 14, 9, { fill: '#23292D', r: 0.8 }) +
        led(8 + i * 17, h - 11, lamps.link, 'green', { r: 0.8 }) +
        led(8 + i * 17, h - 7.6, false, 'yellow', { r: 0.8 }) +
        label(10.6 + i * 17, h - 8, `P${i + 1}`, { size: 2.6, color: INK }),
    ) +
    (param('analogOut', false)
      ? label(w - 6, h - 8, 'AI / AQ', { size: 2.4, color: INK, anchor: 'end' })
      : label(w - 6, h - 8, 'AI', { size: 2.4, color: INK, anchor: 'end' }))
  )
}

/** The two network sockets of this generation are on its top, so its front has none. */
const s71200g2: Template = ({ w, h, model, lamps, param }) => {
  const boards = param('boards', 1)
  const bx = boards > 1 ? 40 : 43
  // Lamps stand in columns of eight, beginning with the byte "a".
  const column = (count: number, y: number, name: 'DI' | 'DQ') =>
    each(count, (i) => {
      const x = 32.4 + Math.floor(i / 8) * 4.6
      const cy = y + (i % 8) * 2.35
      return (
        led(x, cy, false, 'green', { r: 0.7, io: [name === 'DI' ? 'in' : 'out', i] }) +
        label(x - 1.2, cy + 0.6, String(i % 8), { size: 1.6, color: INK, anchor: 'end' })
      )
    }) + label(28.6, y + 0.6, name, { size: 1.8, color: INK, anchor: 'end' })
  return (
    housing(0, 0, w, h, DARK, 2) +
    cover(1, 1.2, w - 2, 33.4, '#454C52') +
    label(w - 5, 12, 'S7-1200 G2', { size: 3.2, color: INK, weight: 600, anchor: 'end' }) +
    (param('failsafe', false) ? box(1, 30.6, w - 2, 2.4, { fill: SAFE }) : '') +
    ledColumn(5.6, 43.6, 4.2, statusLeds(['RUN/STOP', 'ERROR', 'MAINT'], lamps), {
      size: 2,
      w: 2.2,
      h: 1.5,
      color: INK,
    }) +
    each(
      boards,
      (i) =>
        cover(bx + i * 16.5, 36, 15, 58, '#51595F') +
        led(bx + 10 + i * 16.5, 44, false, 'green', { r: 0.6 }) +
        each(8, (k) => box(bx + 9.4 + i * 16.5, 48.4 + k * 4.6, 1.2, 1.2, { fill: BLANK, r: 0.3 })),
    ) +
    column(model.digital_inputs ?? (boards > 1 ? 14 : 8), 48.2, 'DI') +
    column(model.digital_outputs ?? (boards > 1 ? 10 : 6), 70, 'DQ') +
    path('M9.6 64.5a3 3 0 0 1 0 5M11.6 62.9a5.4 5.4 0 0 1 0 8.2M7.6 65.9a1.2 1.2 0 0 1 0 2.2', {
      stroke: '#AEB6BB',
      sw: 0.6,
    }) +
    label(5, 88, model.name, { size: 2.3, color: INK, max: 22 }) +
    cover(1, 95.4, w - 2, 28.4, '#454C52')
  )
}

/** Lens windows without a lamp behind them. */
const BLANK = '#2A3034'

/** Lamps in fixed places from top to bottom; a place without a lamp stays a dark window. */
function ladder(x: number, y: number, pitch: number, places: string[][], leds: string[], lamps: Lamps, left = false) {
  return places
    .map((names, i) => {
      const name = names.find((n) => leds.includes(n))
      const cy = y + i * pitch
      return name
        ? ledColumn(x, cy, 0, statusLeds([name], lamps), {
            size: 1.9,
            w: 2.2,
            h: 1.5,
            color: INK,
            side: left ? 'left' : 'right',
          })
        : box(x - 1.1, cy - 0.75, 2.2, 1.5, { fill: BLANK, r: 0.3 })
    })
    .join('')
}

/** Upright memory card slot with its ejector and the mode switch below it. */
function cardAndSwitch(x: number, y: number, slot: number, switchY: number, lamps: Lamps) {
  return (
    cardSlot(x, y, { w: slot, h: 3.4, vertical: true }) +
    box(x + 0.4, y + slot + 0.4, 2.6, 3.4, { fill: TEAL, r: 0.3, stroke: '#000000', sw: 0.2 }) +
    label(x + 5, y + slot + 3, 'PUSH', { size: 1.8, color: INK }) +
    slider(x - 0.4, switchY, 4.2, 9.6, lamps.run ? 0 : 0.5) +
    ['RUN', 'STOP', 'MRES'].map((t, i) => label(x + 5, switchY + 2.5 + i * 3.1, t, { size: 1.9, color: INK })).join('')
  )
}

/** 24 V plug at the bottom left of the S7-300 CPUs: L+ above M. */
const s7300Plug = (x: number, y: number) =>
  group(x + 14, y, terminals(0, 0, 2, { pitch: 5, height: 14, type: 'plug', color: '#1D2225' }), 90) +
  label(x + 15.4, y + 3, 'L+', { size: 1.9, color: INK }) +
  label(x + 15.4, y + 8.2, 'M', { size: 1.9, color: INK }) +
  label(x + 20, y + 5.7, 'X20', { size: 1.9, color: INK })

/** Upright 9 or 15-pin socket in its frame. */
const upright = (x: number, y: number, length: number, name: string, nameY: number, pins = 9) =>
  box(x - 0.9, y - 1.2, 13.2, length + 2.4, { fill: DARKER, r: 0.8 }) +
  dsub(x, y, pins, { vertical: true, length }) +
  label(x + 5.7, nameY, name, { size: 2, color: INK, anchor: 'middle', max: 15 })

const s7300: Template = ({ w, h, model, lamps, param }) => {
  const compact = param('compact', false)
  const cpu = compact ? 40 : w
  const leds = param<string[]>('leds', ['SF', 'MAINT', 'DC5V', 'FRCE', 'RUN', 'STOP'])
  const pn = portCount(model, 'ethernet')
  const dp = portCount(model, 'profibus')
  const ptp = portCount(model, 'rs422')
  const wide = cpu > 60
  const cut = 58.6
  const low = [['MAINT'], ['DC5V'], ['FRCE'], ['RUN'], ['STOP']]
  const names = model.ports.filter((p) => p.kind !== 'micro_sd').map((p) => p.label)
  const base =
    housing(0, 0, cpu, h, MID) +
    box(0.8, cut, cpu - 1.6, h - cut - 1, { fill: DARK, r: 0.6 }) +
    seam(0.6, cut, cpu - 0.6, cut) +
    label(3, 5, model.name, { size: 2.7, color: INK, weight: 600, max: cpu - 6 }) +
    (wide
      ? ladder(12, 11, 4, [['BF1'], ['BF2'], ['BF3'], [], [], [], [], []], leds, lamps) +
        ladder(49, 11, 4, [['SF'], [], ...low], leds, lamps) +
        cardAndSwitch(65, 8, 27, 45, lamps) +
        label(86, 13, 'S7-300', { size: 4.4, color: INK, weight: 600 })
      : ladder(6, 9.6, 3.7, [['SF'], ['BF', 'BF1'], ['BF2'], [], ...low], leds, lamps) +
        cardAndSwitch(20.5, 7.6, 27.6, 45.6, lamps) +
        label(27.4, 12, 'S7-300', { size: 2.6, color: INK, max: 11 }))

  // Two sockets one above the other with their port lamps in the strip on top.
  const net = (x: number, y: number, k: number) =>
    each(pn, (i) => rj45(x, y + i * (k * 0.88 + 1.4), { w: k, h: k * 0.88, link: lamps.link })) +
    each(pn, (i) => label(x - 1, y + 6 + i * (k * 0.88 + 1.4), `P${i + 1}`, { size: 1.9, color: INK, anchor: 'end' }))
  const portLamps = (x: number, y: number, name: string) =>
    each(
      pn,
      (i) =>
        led(x, y + i * 3.6, lamps.link, 'green', { w: 2.2, h: 1.4, name: `${name} P${i + 1}` }) +
        label(x + 2.2, y + 0.7 + i * 3.6, `${name} P${i + 1} R`, { size: 1.8, color: INK }),
    )
  const lower = wide
    ? box(6, cut + 6, 72, h - cut - 10, { fill: '#343A3F', r: 0.8 }) +
      upright(10, 76, 27, names[0] ?? '', 106.4) +
      upright(27, 76, 27, names[1] ?? '', 106.4) +
      net(55, 77, 15) +
      label(62.5, 108, 'X3 PN (LAN)', { size: 2, color: INK, anchor: 'middle' }) +
      portLamps(54, 68, 'X3') +
      s7300Plug(10, 109) +
      box(84, 70, 28, 14, { fill: '#525A60', r: 0.6 }) +
      label(86, 76, 'MAC ADD.', { size: 2, color: INK }) +
      vents(84, 92, 28, 18, 6)
    : pn
      ? portLamps(5, cut + 4, 'X2') +
        box(24, cut + 2.6, 12, 8, { fill: '#525A60', r: 0.5 }) +
        label(25.2, cut + 7.6, 'MAC', { size: 2, color: INK }) +
        net(9.4, 74.6, 13) +
        label(9.4, 103, 'X2 PN', { size: 2, color: INK }) +
        upright(26.4, 75, 27, names[0] ?? '', 106.6) +
        s7300Plug(5, 111.4)
      : upright(4.4, 74, 27, names[0] ?? '', cut + 11.4) +
        (dp || ptp
          ? upright(21.4, ptp ? 71 : 74, ptp ? 32 : 27, names[1] ?? '', ptp ? 69 : cut + 11.4, ptp ? 15 : 9)
          : '') +
        s7300Plug(4.4, 109)

  // The label strip on the door of the wide fail-safe CPU is yellow.
  const safe = wide && param('failsafe', false) ? box(1.6, 66, 3.4, 46, { fill: SAFE, r: 0.4 }) : ''

  // Every connector block of 40 mm has a labelled door between two rows of lamps.
  const blocks = param<string[]>('blocks', [])
  const io = blocks
    .map((text, i) => {
      const x = 40 + i * 40
      const rows = (cx: number) =>
        each(9, (k) => box(cx, 15 + k * 4.6, 1.5, 2.6, { fill: '#8E989E', r: 0.3 })) +
        each(9, (k) => box(cx, 67 + k * 4.6, 1.5, 2.6, { fill: '#8E989E', r: 0.3 }))
      return (
        housing(x, 0, 40, h, MID) +
        cover(x + 8, 1.4, 25, h - 2.8, '#6B7379') +
        box(x + 13, 16, 14.6, 88, { fill: '#E9ECEC', r: 0.4 }) +
        each(12, (k) => line(x + 13, 16 + k * 8 * 0.916, x + 27.6, 16 + k * 8 * 0.916, '#8E989E', 0.25)) +
        rows(x + 3.6) +
        (i || blocks.length > 1 ? rows(x + 35) : '') +
        label(x + 20.3, 9, text, { size: 2.3, anchor: 'middle', color: INK, max: 23 }) +
        label(x + 20.3, 112, `X1${i + 1}`, { size: 2.6, anchor: 'middle', color: INK })
      )
    })
    .join('')
  return base + safe + lower + io
}

const s7400: Template = ({ w, h, model, lamps, param }) => {
  const leds = param<string[]>('leds', ['INTF', 'EXTF', 'FRCE', 'RUN', 'STOP'])
  const wide = w > 30
  const pn = portCount(model, 'ethernet')
  const dp = portCount(model, 'profibus')
  const modules = param('modules', 0)
  const pair = param('redundant', false)
  const cut = 130
  const name = (kind: string) => model.ports.find((p) => p.kind === kind)?.label ?? ''
  const socket = (x: number, y: number, text: string) =>
    box(x - 1.6, y - 6, 15.6, 40.6, { fill: '#454C52', r: 0.8 }) +
    dsub(x, y, 9, { vertical: true, length: 28 }) +
    label(x + 6, y - 2, text, { size: 2, color: INK, anchor: 'middle', max: 14.6 })
  const net = (x: number, y: number) =>
    each(
      pn,
      (i) =>
        led(x + 1, y - 3.4 + i * 23, lamps.link, 'green', { w: 2, h: 1.3, name: `X5 P${i + 1} LINK` }) +
        led(x + 4.4, y - 3.4 + i * 23, false, 'yellow', { w: 2, h: 1.3 }) +
        label(x + 6.6, y - 2.6 + i * 23, `X5 P${i + 1} R`, { size: 2, color: INK, max: 9 }) +
        rj45(x, y + i * 23, { link: lamps.link, h: 13.6 }),
    )
  const bay = (x: number, y: number, bw: number, bh: number, i: number) =>
    cover(x, y, bw, bh, '#525A60', 0.8) +
    (pair
      ? each(2, (k) => disc(x + bw / 2, y + 5.4 + k * 6.4, 2.3, { fill: '#0B0E10', stroke: '#6FB7E8', sw: 0.7 }))
      : screw(x + bw / 2, y + 5, 1.6) + screw(x + bw / 2, y + bh - 5, 1.6)) +
    label(x + bw / 2, pair ? y - 1.4 : y + bh / 2 + 1, `IF${i + 1}`, { size: 2.3, anchor: 'middle', color: INK })
  const top = [
    ['INTF'],
    ['EXTF'],
    ['BUS1F'],
    pair ? [] : ['BUS2F', 'BUS5F'],
    ['IFM1F'],
    ['IFM2F'],
    ['FRCE'],
    ['MAINT'],
    ['RUN'],
    ['STOP'],
  ]
  const side = [['REDF'], [], ['BUS2F'], ['BUS5F'], [], [], [], ['MSTR'], ['RACK0'], ['RACK1']]
  return (
    housing(0, 0, w, h, '#666E74') +
    box(1, cut, w - 2, h - cut - 1, { fill: '#50585E', r: 0.6 }) +
    seam(0.6, cut, w - 0.6, cut) +
    label(2.4, 7, model.name, { size: 3, color: INK, weight: 700, max: w - 5 }) +
    screw(w / 2, 14, 2.4) +
    label(2.4, 23, (model.order_code ?? '').replace(/^6ES7/, ''), { size: 2.3, color: INK, max: w - 5 }) +
    recess(1.6, 28, w - 3.2, 62, '#3A4045') +
    ladder(13.4, 34, 5.6, top, leds, lamps, true) +
    (pair
      ? ladder(wide ? 34 : 22, 34, 5.6, side, leds, lamps)
      : wide
        ? each(10, (i) => box(39, 33.2 + i * 5.6, 2.2, 1.5, { fill: BLANK, r: 0.3 }))
        : '') +
    cardSlot(pair ? 22 : 17.4, 31, { w: 54, h: 4, vertical: true }) +
    slider(8, 111, 4.6, 14, lamps.run ? 0 : 0.5) +
    ['RUN', 'STOP', 'MRES'].map((t, i) => label(14, 114.6 + i * 4.2, t, { size: 2.1, color: INK, max: 9 })).join('') +
    socket(pair ? 8 : 6.4, 148, name('mpi')) +
    (dp ? (pair ? socket(30, 148, name('profibus')) : socket(6.4, 210, name('profibus'))) : '') +
    (pn ? net(pair ? 29.5 : 5.4, 207) : '') +
    (pair
      ? each(
          2,
          (i) =>
            led(5, 190 + i * 4, false, 'green', { w: 2, h: 1.3, name: `LINK${i + 1} OK` }) +
            label(7, 190.8 + i * 4, `LINK${i + 1} OK`, { size: 2, color: INK }),
        ) + each(2, (i) => bay(9, 205 + i * 24, 13, 17, i))
      : each(modules, (i) => bay(28, 134 + i * 69, 17, 64, i))) +
    disc(pair ? 12 : 10, 264, 3, { fill: '#8C959B', stroke: '#000000', sw: 0.25 }) +
    disc(pair ? 12 : 10, 264, 1.25, { fill: '#0C0F11' }) +
    label(pair ? 17 : 14.4, 263.6, 'EXT.-BATT', { size: 1.9, color: INK, max: w - (pair ? 19 : 15.4) }) +
    label(pair ? 17 : 14.4, 266.6, '5...15 V DC', { size: 1.7, color: INK, max: w - (pair ? 19 : 15.4) }) +
    screw(w / 2, h - 7, 2.4)
  )
}

const s7200: Template = ({ w, h, model, lamps, param }) => {
  const print = '#262D32'
  // Every port stands in a column of its own; the 224XP is as much wider than the 224 as its second column.
  const col = 19.2 * portCount(model, 'rs485')
  const lampRow = (count: number, y: number, name: 'I' | 'Q') =>
    label(col + 4.6, y + 0.8, name, { size: 2.2, color: print, anchor: 'middle' }) +
    each(count, (i) =>
      led(col + 7.4 + i * 3.36, y, false, 'green', { w: 1.8, h: 1.8, io: [name === 'I' ? 'in' : 'out', i] }),
    )
  return (
    housing(0, 0, w, h, '#454D53') +
    box(0.8, 0.8, col - 0.8, 40.4, { fill: '#C9CFD2', r: 0.6 }) +
    // The ports lie lower than the rest of the front.
    recess(0.8, 41.2, col - 0.8, h - 42, '#394147', 0.6) +
    box(col, 0.8, w - col - 0.8, h - 1.6, { fill: '#C9CFD2', r: 0.6 }) +
    seam(col, 0.8, col, h - 0.8) +
    cover(col + 0.4, 0.8, w - col - 1.2, 16.2, '#4E565C') +
    cover(col + 0.4, 63, w - col - 1.2, 16.2, '#4E565C') +
    label(col + 5, 41.4, 'S7-200', { size: 4, color: print, weight: 600 }) +
    label(w - 3, 22, model.name, { size: 2.8, color: print, anchor: 'end' }) +
    ledColumn(5.5, 17.3, 3.7, statusLeds(['SF/DIAG', 'RUN', 'STOP'], lamps), {
      size: 2,
      w: 2.4,
      h: 1.8,
      color: print,
    }) +
    // Place of the memory, clock or battery cartridge.
    cover(2, 28, 16.6, 12.4, '#B3BABE', 1.6) +
    line(3, 30.6, 17.6, 30.6, '#000000', 0.3, 0.25) +
    lampRow(model.digital_outputs ?? 6, 20.3, 'Q') +
    lampRow(model.digital_inputs ?? 8, 59.6, 'I') +
    // Mode switch, potentiometers and expansion socket are behind this door.
    cover(w - 31, 25, 30.2, 30, '#B3BABE', 0.6) +
    line(w - 29.2, 25.8, w - 29.2, 54.4, '#000000', 0.3, 0.3) +
    path(`M${mm(w - 6.6)} 38.6h2v-1.2l2.4 2.4l-2.4 2.4v-1.2h-2z`, { fill: print }) +
    // The row of five contacts is on the left, contact 1 on top.
    each(portCount(model, 'rs485'), (i) => dsub(3.8 + i * 19.2, 45.5, 9, { vertical: 'left' })) +
    (param('analog', false)
      ? terminals(3.6, 3, 6, {
          pitch: 5,
          height: 7.4,
          names: ['M', 'I', 'V', 'M', 'A+', 'B+'],
          nameSide: 'bottom',
          nameColor: print,
        })
      : '')
  )
}

/** Terminal strips of the S7-200 SMART by the width of the housing: middle of each strip and its contacts. */
const SMART_STRIPS: Record<number, { top: [number, number][]; bottom: [number, number][] }> = {
  90: {
    top: [
      [24.4, 8],
      [60, 8],
    ],
    bottom: [[60, 12]],
  },
  110: {
    top: [
      [24.4, 8],
      [72.7, 14],
    ],
    bottom: [
      [44, 8],
      [84.6, 10],
    ],
  },
  125: {
    top: [
      [21, 8],
      [79.5, 20],
    ],
    bottom: [
      [49, 11],
      [97, 11],
    ],
  },
  175: {
    top: [
      [47, 20],
      [129, 20],
    ],
    bottom: [
      [77, 20],
      [145, 12],
    ],
  },
}

/** Lamps of the S7-200 SMART: first lamp and how many groups of eight inputs stand in the upper row. */
const SMART_LAMPS: Record<number, [x: number, upper: number]> = {
  90: [66.5, 1],
  110: [63.3, 1],
  125: [69, 2],
  175: [69, 3],
}

/** Drawn without its two flaps, so that the terminals, the network socket and the card slot can be seen. */
const smart: Template = ({ w, h, model, lamps, param }) => {
  const eth = portCount(model, 'ethernet') > 0
  const di = model.digital_inputs ?? 12
  const dq = model.digital_outputs ?? 8
  const relay = param('output', 'relay') === 'relay'
  const { top, bottom } = SMART_STRIPS[w] ?? SMART_STRIPS[90]!
  const [x0, upper] = SMART_LAMPS[w] ?? SMART_LAMPS[90]!
  const digits = (count: number, from = 0) => Array.from({ length: count }, (_, i) => `.${(from + i) % 8}`)
  const inputs = ['1M', ...digits(di), ...(relay ? ['L1', 'N'] : ['L+', 'M']), '⏚']
  // One common for four relays, L+ and M for eight transistors.
  const size = relay ? 4 : 8
  const outputs = Array.from({ length: dq / size }, (_, i) => [
    ...(relay ? [`${i + 1}L`] : [`${i + 2}L+`, `${i + 2}M`]),
    ...digits(size, i * size),
  ]).flat()
  const places = bottom.reduce((sum, [, count]) => sum + count, 0)
  outputs.push(...Array.from({ length: places - outputs.length - 2 }, () => ''), 'L+', 'M')
  const strips = (rows: [number, number][], names: string[], y: number, textY: number) => {
    let first = 0
    return rows
      .map(([cx, count]) => {
        const from = first
        first += count
        const x = cx - count * 2
        return (
          terminals(x, y, count, { pitch: 4, height: 10, color: '#15191C' }) +
          each(count, (i) =>
            label(x + 2 + i * 4, textY, names[from + i] ?? '', { size: 1.9, color: INK, anchor: 'middle', max: 3.6 }),
          )
        )
      })
      .join('')
  }
  const upright = (x: number, y: number, text: string) => label(x, y, text, { size: 1.9, color: INK, rotate: -90 })
  const lampRow = (count: number, y: number, name: 'DI' | 'DQ') =>
    each(count, (i) => {
      const group = Math.floor(i / 8)
      const low = name === 'DI' && group >= upper
      const x = x0 + (low ? group - upper : group) * 25 + (i % 8) * 2.5
      const cy = low ? y + 8 : y
      const textY = name === 'DI' ? cy + 3.2 : cy - 1.8
      return (
        led(x, cy, false, 'green', { w: 1.5, h: 1.5, off: BLANK, io: [name === 'DI' ? 'in' : 'out', i] }) +
        label(x, textY, String(i % 8), { size: 1.7, color: INK, anchor: 'middle' }) +
        (i % 8 === 7 || i === count - 1
          ? label(x + 1.5, textY, `${name}${'abcde'[group]}`, { size: 1.7, color: INK })
          : '')
      )
    })
  const [first, last] = [top[0]!, top[top.length - 1]!]
  const right = last[0] + last[1] * 2
  const [out, sensor] = [bottom[0]!, bottom[bottom.length - 1]!]
  return (
    housing(0, 0, w, h, '#3B444A', 1.2) +
    recess(3, 1.4, w - 6, 13.2, '#20262A') +
    box(1, 14.8, w - 2, 6.6, { fill: '#343C41' }) +
    each(Math.floor((w - 32) / 4), (i) => box(27.6 + i * 4, 15.6, 2, 4.6, { fill: '#12171A', r: 0.3 })) +
    (eth
      ? rj45(10.6, 15, { w: 13, h: 6, link: lamps.link }) +
        label(4.6, 30, 'MAC ADDRESS', { size: 1.6, color: INK }) +
        label(4.6, 32.4, 'IE (LAN)', { size: 1.6, color: INK }) +
        label(4.6, 35.4, 'X1 P1', { size: 1.7, color: INK }) +
        led(23, 33.4, lamps.link, 'green', { w: 1.4, h: 1.4, name: 'LINK' }) +
        led(23, 35.9, false, 'yellow', { w: 1.4, h: 1.4, name: 'Rx/Tx' }) +
        label(21.6, 34, 'LINK', { size: 1.6, color: INK, anchor: 'end' }) +
        label(21.6, 36.5, 'Rx/Tx', { size: 1.6, color: INK, anchor: 'end' })
      : '') +
    strips(top, inputs, 4, 23.6) +
    line(first[0] - first[1] * 2 + 0.6, 24.6, right - 12.4, 24.6, PRINT, 0.2) +
    label((right - 12) / 2, 27, '24VDC INPUTS', { size: 1.8, color: INK, anchor: 'middle' }) +
    line(right - 11.4, 24.6, right - 0.6, 24.6, PRINT, 0.2) +
    label(right - 6, 27, relay ? '120-240VAC' : '24VDC', { size: 1.8, color: INK, anchor: 'middle', max: 10.6 }) +
    upright(3.4, 24, 'X10') +
    upright(w - 1.6, 24, 'X11') +
    // The middle stands out; the lamps are in its upper and lower edge.
    box(0.4, 37, w - 0.8, 30, { fill: '#48525A' }) +
    line(0.4, 37.2, w - 0.4, 37.2, '#FFFFFF', 0.5, 0.25) +
    line(0.4, 66.8, w - 0.4, 66.8, '#000000', 0.6, 0.3) +
    label(w - 3, 34.4, (model.order_code ?? '').replace(/^6ES7/, ''), {
      size: 1.8,
      color: INK,
      anchor: 'end',
      max: 26,
    }) +
    statusLeds(['RUN', 'STOP', 'ERROR'], lamps)
      .map(
        ([name, lit, color], i) =>
          led(8 + i * 2.6, 38.4, lit, color, { w: 1.5, h: 1.5, off: BLANK, name }) +
          label(8.6 + i * 2.6, 40.6, name, { size: 1.8, color: INK, rotate: -90, anchor: 'end' }),
      )
      .join('') +
    cover(26, 29.4, 34.9, 47.8, '#48525A', 0.4) +
    box(39, 29.4, 5, 1.6, { fill: '#14191C', r: 0.4 }) +
    recess(32.7, 69.8, 23, 6.3, '#20262A') +
    each(8, (i) => box(33.6 + i * 2.75, 70.8, 1.9, 4.2, { fill: '#12171A', r: 0.3 })) +
    lampRow(di, 38.4, 'DI') +
    lampRow(dq, 65.4, 'DQ') +
    label(w - 3, 52.4, model.name, { size: 2.5, color: INK, anchor: 'end' }) +
    box(0.4, 67.4, 18.4, h - 68, { fill: '#333B40' }) +
    dsub(4, 67, 9, { vertical: true, length: 29.4 }) +
    upright(3.2, 88, 'RS485 X20') +
    recess(22.4, 85.6, w - 24, 11.6, '#20262A') +
    strips(bottom, outputs, 86, 84.4) +
    label(out[0] - out[1] * 2 + 1, 81.2, relay ? 'RELAY OUTPUTS' : '24VDC OUTPUTS', { size: 1.7, color: INK }) +
    label(sensor[0] + sensor[1] * 2 - 4, 81.2, '24VDC', { size: 1.7, color: INK, anchor: 'middle' }) +
    upright(64, 75.6, 'X12') +
    (bottom.length > 1 ? upright(w - 26, 75.6, 'X13') : '') +
    // The economical type has the opening too, but nothing behind it.
    recess(w - 24.7, 67.8, 17.9, 10.7, '#20262A') +
    (portCount(model, 'micro_sd')
      ? label(w - 15.8, 71.4, 'X50 microSD', { size: 1.8, color: INK, anchor: 'middle' }) +
        cardSlot(w - 23, 73, { w: 14.4, h: 3.6 })
      : box(w - 23, 73, 14.4, 3.6, { fill: '#14191C', r: 0.4, stroke: '#4A545B', sw: 0.3 }))
  )
}

/** Screw heads of a LOGO! strip at the given places. */
const screwRow = (y: number, xs: number[]) =>
  part(
    'terminals',
    xs
      .map((x, i) =>
        contact(
          i,
          disc(x, y, 2.1, { fill: '#A9B1B6', stroke: '#0B0F12', sw: 0.35 }) +
            line(x - 1.3, y - 1.3, x + 1.3, y + 1.3, '#39424A', 0.55),
        ),
      )
      .join(''),
  )

/** Upper strip of a LOGO!: eleven places, the blind one is in the middle of the 230 V types and last on the others. */
const logoInputs = (power: string[], y: number, textY: number) => {
  const blind = power[0] === 'L1' ? 6 : 10
  const all = Array.from({ length: 11 }, (_, i) => 10.4 + i * 5.06)
  const xs = all.filter((_, i) => i !== blind)
  const names = [...power, ...Array.from({ length: 8 }, (_, i) => `I${i + 1}`)]
  return (
    disc(all[blind]!, y, 2.1, { fill: '#11161A' }) +
    xs.map((x, i) => label(x, textY, names[i] ?? '', { size: 2.1, color: INK, anchor: 'middle' })).join('') +
    screwRow(y, xs)
  )
}

/** Four relays: two screws each, the contact between them and the name of the output. */
const logoOutputs = (y: number, xs: number[]) =>
  xs
    .map(
      (x, i) =>
        screwRow(y, [x, x + 5.1]) +
        label(x - 1.8, y + 4.4, '1', { size: 1.9, color: INK, anchor: 'middle' }) +
        label(x + 6.9, y + 4.4, '2', { size: 1.9, color: INK, anchor: 'middle' }) +
        path(
          `M${mm(x)} ${mm(y + 2.4)}V${mm(y + 3.8)}H${mm(x + 1.4)}L${mm(x + 3.6)} ${mm(y + 2.6)}M${mm(x + 3.7)} ${mm(y + 3.8)}H${mm(x + 5.1)}V${mm(y + 2.4)}`,
          {
            stroke: INK,
            sw: 0.35,
          },
        ) +
        label(x + 2.55, y + 7.2, `Q${i + 1}`, { size: 2.1, color: INK, anchor: 'middle' }),
    )
    .join('')

/** Screw for functional earth with its sign; drawn last, so that the strips keep their numbers. */
const earthScrew = (x: number, y: number) =>
  part(
    'terminals',
    screw(x, y, 2.2, 0) +
      path(
        `M${mm(x)} ${mm(y + 2.8)}V${mm(y + 3.8)}M${mm(x - 1.4)} ${mm(y + 3.8)}H${mm(x + 1.4)}M${mm(x - 0.8)} ${mm(y + 4.5)}H${mm(x + 0.8)}`,
        { stroke: INK, sw: 0.35 },
      ),
    'FE',
  )

/** The network socket is on the underside at the right; the front only points at it. */
const logoNet = (x: number, y: number) =>
  label(x, y, 'X1 P1', { size: 1.7, color: INK, anchor: 'middle' }) +
  label(x, y + 2.3, 'IE(LAN)', { size: 1.7, color: INK, anchor: 'middle' }) +
  path(`M${mm(x - 0.9)} ${mm(y + 3.1)}H${mm(x + 0.9)}L${mm(x)} ${mm(y + 4.6)}Z`, { stroke: INK, sw: 0.25 })

/** Lamp of the types without display: green in RUN, red in every other state. */
const logoMode = (x: number, y: number, size: number, lamps: Lamps) =>
  led(x, y, lamps.run || lamps.stop, lamps.run ? 'green' : 'red', { w: 1.9, h: 1.9, name: 'RUN/STOP' }) +
  label(x + 2.2, y + size * 0.36, 'RUN/STOP', { size, color: INK })

const logo8: Template = ({ w, h, model, lamps, param }) => {
  const body = '#6A7883'
  const power = param<string[]>('power', ['L+', 'M'])
  const text = model.name.replace(/^LOGO!\s*/, '')
  const display = param('display', true)
  const key = (x: number, y: number, word = '', fill = '#A9BAC8') =>
    button(x - 3.4, y - 3.4, 6.8, 6.8, fill, word, '#26313A')
  const front = display
    ? seam(42.3, 22.9, 42.3, 67.3) +
      box(0.4, 23, 41.8, 44.2, { fill: '#0E1113' }) +
      box(4.2, 33.9, 33.7, 28.3, {
        fill: lamps.power ? (lamps.stop || lamps.error ? '#F0A548' : '#E7F1F4') : '#5E6A66',
      }) +
      (lamps.power
        ? each(6, (i) => box(6.6, 36.4 + i * 4.1, 26 - ((i * 7) % 16), 1.9, { fill: '#25323A', opacity: 0.85 }))
        : '') +
      [
        [56.4, 38.3],
        [64.4, 45.7],
        [56.4, 53.2],
        [48.5, 45.7],
      ]
        .map(([x, y], i) => key(x!, y!) + group(x!, y!, path('M0 -1.8L2 1.6H-2Z', { fill: '#26313A' }), i * 90))
        .join('') +
      key(48.5, 60.6, 'ESC') +
      key(64.4, 60.6, 'OK', '#22A862') +
      label(w - 1.4, 66.6, model.order_code ?? '', { size: 1.5, color: INK, anchor: 'end', max: 20 })
    : logoMode(5.6, 36.6, 3.4, lamps) +
      label(w - 1.6, 63.2, model.order_code ?? '', { size: 1.6, color: INK, anchor: 'end', max: 22 }) +
      label(w - 1.6, 65.6, 'OUTPUT 4xRELAY/10A', { size: 1.6, color: INK, anchor: 'end', max: 22 })
  return (
    railClip(12, -1.4) +
    railClip(w - 20, -1.4) +
    housing(0, 0, w, h, body, 1.2) +
    seam(0, 10.9, w, 10.9) +
    label(3.2, 8.9, 'X10', { size: 1.9, color: INK, max: 4 }) +
    logoInputs(power, 8.1, 4.6) +
    label(w - 1.6, 13.8, power[0] === 'L1' ? 'AC/DC 115...240V  INPUT 8xAC/DC' : 'DC 12/24V  INPUT 8xDC', {
      size: 1.7,
      color: INK,
      anchor: 'end',
      max: 30,
    }) +
    box(45.2, 14.9, 24.7, 5.2, { stroke: PRINT, sw: 0.25 }) +
    box(0.3, 22.8, w - 0.6, 44.6, { fill: '#75848F', stroke: '#0B0F12', sw: 0.3 }) +
    front +
    label(39.6, 28.8, 'LOGO!', { size: 4, color: INK, anchor: 'end' }) +
    part(
      'card',
      cover(43.9, 23.8, 22.1, 8.3, '#6A7883', 0.6) +
        path('M45.6 25.2H49L51 26.9V28.5H45.6ZM48.4 28.5L51 26.9', { stroke: INK, sw: 0.3 }) +
        box(52.2, 30.8, 5.6, 1.2, { fill: '#1B2328', r: 0.3 }),
      'X50',
    ) +
    label(45.2, 35, 'X50', { size: 1.9, color: INK }) +
    label(w - 1.6, 37, text, { size: 1.9, color: INK, anchor: 'end', max: 8.6 }) +
    label(4.2, 65.1, 'LAN', { size: 1.8, color: INK }) +
    led(5.3, 66.4, lamps.link, 'green', { w: 1.6, h: 1.2, name: 'LAN' }) +
    label(2.5, 72.2, 'MAC ADDRESS', { size: 1.7, color: INK }) +
    box(17, 70.7, 13.6, 1.8, { stroke: PRINT, sw: 0.25 }) +
    (display ? label(2.5, 75.8, 'OUTPUT 4xRELAY/10A', { size: 1.7, color: INK }) : '') +
    logoNet(58.4, 71.9) +
    seam(0, 79, w, 79) +
    label(3.2, 82.6, 'X11', { size: 1.9, color: INK, max: 4 }) +
    logoOutputs(81.7, [10.4, 25.6, 40.8, 56.2]) +
    earthScrew(43.4, 70.9)
  )
}

const logo9: Template = ({ w, h, model, lamps, param }) => {
  const power = param<string[]>('power', ['L+', 'M'])
  const ac = power[0] === 'L1'
  const text = model.name.replace(/^LOGO! 9\s*/, '')
  const small = { size: 1.7, color: INK }
  // Both strips are darker at the left, where their name stands, and lighter at the right.
  const strip = (y: number, height: number, name: string) =>
    box(0.3, y, 4.4, height, { fill: '#000000', opacity: 0.22 }) +
    box(w - 4.7, y, 4.4, height, { fill: '#FFFFFF', opacity: 0.08 }) +
    label(2.4, y + 4.4, 'X', { ...small, anchor: 'middle' }) +
    label(2.4, y + 6.7, name, { ...small, anchor: 'middle' })
  const front = param('display', true)
    ? box(0.7, 23.2, 61.3, 43.9, { fill: '#0A0D0F', r: 0.4 }) +
      box(9.3, 26.6, 49.1, 36.8, { fill: lamps.power ? '#16303F' : '#15191C' }) +
      (lamps.power
        ? box(9.3, 26.6, 49.1, 5, { fill: TEAL }) +
          label(11.3, 30.4, lamps.run ? 'RUN' : 'STOP', { size: 3.2, color: '#FFFFFF', weight: 700 }) +
          each(6, (i) =>
            box(12 + (i % 3) * 15.2, 34.1 + Math.floor(i / 3) * 11.6, 13, 9.4, { fill: '#2F5C76', r: 0.8 }),
          ) +
          box(9.3, 58.3, 49.1, 5.1, { fill: '#223A5C' }) +
          each(5, (i) => disc(13.8 + i * 10, 60.9, 1.2, { stroke: '#7FD3D3', sw: 0.4 }))
        : '')
    : logoMode(5.4, 36.4, 2.4, lamps) +
      // Printed code of the device, only hinted at.
      box(47.3, 39.2, 11.9, 11.8, { stroke: PRINT, sw: 0.35 }) +
      [
        [48.7, 40.6],
        [54.7, 40.6],
        [48.7, 46.5],
      ]
        .map(([x, y]) => box(x!, y!, 3, 3, { stroke: PRINT, sw: 0.6 }))
        .join('')
  return (
    railClip(12, -1.4) +
    railClip(w - 20, -1.4) +
    housing(0, 0, w, h, '#43525E', 1.2) +
    strip(0.3, 10.7, '10') +
    logoInputs(power, 7.5, 4.6) +
    seam(0, 11, w, 11) +
    label(w - 1.4, 14.3, ac ? 'AC/DC 115...240V  INPUT 8xAC/DC' : 'DC 12/24V  INPUT 8xDC', {
      ...small,
      anchor: 'end',
      max: 31,
    }) +
    box(45.7, 15.4, 24.5, 5.4, { stroke: PRINT, sw: 0.25 }) +
    (ac
      ? ''
      : label(1.6, 14.3, 'I1,I2 → AI3,AI4 (0..10V)', { size: 1.6, color: INK, max: 23 }) +
        label(1.6, 17, 'I7,I8 → AI1,AI2 (0..10V)', { size: 1.6, color: INK, max: 23 })) +
    box(0.3, 22.8, w - 0.6, 44.7, { fill: '#4B5B68', stroke: '#0B0F12', sw: 0.3 }) +
    front +
    label(7.1, 63.6, 'LOGO!', { size: 5.2, color: '#C9D3DA', rotate: -90 }) +
    // Flap of the micro SD slot, held at the top, with the sign of a card and the grip below.
    part(
      'card',
      cover(62.6, 23, w - 63, 34.8, '#4F606D', 0.4) +
        line(63.8, 23.2, 63.8, 27.4, '#0B0F12', 0.35) +
        line(69.9, 23.2, 69.9, 27.4, '#0B0F12', 0.35) +
        path('M66.9 56.1H65.9L65.3 55.4H64.4V52.5H69V56.1M67.1 54.1L68.7 55.8M68.8 54.5V56H67.4', {
          stroke: '#1B252C',
          sw: 0.35,
        }) +
        path('M64.2 57.6H69.6L68.6 58.8H65.2Z', { fill: '#10161A' }),
      'micro SD',
    ) +
    label(66.8, 61.7, text, { size: 1.7, color: INK, anchor: 'middle', max: 7.4 }) +
    label(66.8, 64.2, 'LAN', { ...small, anchor: 'middle' }) +
    led(66.3, 66, lamps.link, 'green', { w: 1.9, h: 1.7, name: 'LAN' }) +
    label(2.4, 73.2, 'MAC ADDRESS', small) +
    box(17, 71.7, 13.5, 1.8, { stroke: PRINT, sw: 0.25 }) +
    label(2.4, 77.2, 'OUTPUT 4xRELAY/10A', small) +
    logoNet(50.8, 73.2) +
    seam(0, 79.1, w, 79.1) +
    strip(79.3, 10.4, '11') +
    logoOutputs(82.1, [10.4, 25.6, 40.8, 56.2]) +
    earthScrew(66.2, 71.6)
  )
}

/** Plug of the 24 V supply with two contacts above each other for L+ and for M. */
function supplyPlug(x: number, y: number, w: number, h: number, red: (i: number) => boolean) {
  const r = w * 0.14
  return part(
    'terminals',
    box(x, y, w, h, { fill: '#0F1316', r: 0.6, stroke: '#0B0F12', sw: 0.3 }) +
      each(4, (i) => {
        const cx = x + w * (i % 2 ? 0.68 : 0.32)
        const low = i > 1
        return contact(
          i,
          disc(cx, y + h * (low ? 0.88 : 0.33), r, { fill: '#050708', stroke: '#6B767E', sw: 0.35 }) +
            box(cx - r * 0.7, y + h * (low ? 0.74 : 0.13), r * 1.4, h * 0.07, { fill: '#30383E', r: 0.2 }) +
            box(cx - r * 0.95, y + h * (low ? 0.63 : 0.45), r * 1.9, h * 0.08, {
              fill: red(i) ? '#D6342B' : '#2D55C4',
            }),
        )
      }),
  )
}

/** Plugged adapter with two sockets that point down; the front shows where they are. */
function busAdapter(x: number, y: number, h: number, lamps: Lamps) {
  const socket = (sy: number, name: string) =>
    path(`M${mm(x + 1.6)} ${mm(sy)}h6.4v4h-1.7v1.4h-3v-1.4h-1.7z`, { fill: '#2B343B', stroke: PRINT, sw: 0.3 }) +
    label(x + 8.8, sy + 3.4, name, { size: 1.8, color: INK })
  return (
    cover(x, y, 19.8, h, RAISED, 0.5) +
    screw(x + 3.8, y + 5, 2.1) +
    label(x + 7.4, y + 5.8, 'BA 2xRJ45', { size: 1.8, color: INK, max: 11 }) +
    label(x + 1.6, y + 38, 'X1 PROFINET', { size: 1.8, color: INK }) +
    label(x + 1.6, y + 40.6, '(LAN)', { size: 1.8, color: INK }) +
    socket(y + 44, 'P1 R') +
    socket(y + 51.4, 'P2 R') +
    path(`M${mm(x + 3.4)} ${mm(y + 59)}h2.8l-1.4 2.2z`, { fill: PRINT }) +
    each(
      2,
      (i) =>
        led(x + 18, y + 46.8 + i * 2.6, lamps.link, 'green', { w: 1.3, h: 1.3, name: `LK${i + 1}` }) +
        label(x + 16.8, y + 47.4 + i * 2.6, `LK${i + 1}`, { size: 1.5, color: INK, anchor: 'end' }),
    )
  )
}

/** Three lamps with their short names and the type above them, `x` is the first lamp. */
const shortLamps = (x: number, y: number, names: string[], lamps: Lamps) =>
  statusLeds(names, lamps)
    .map(
      ([name, lit, color], i) =>
        led(x + i * 2.7, y, lit, color, { w: 1.5, h: 1.5, off: BLANK, name }) +
        label(
          x + i * 2.7,
          y + 3.2,
          ({ 'RUN/STOP': 'R/S', ERROR: 'ER', MAINT: 'MT' } as Record<string, string>)[name] ?? name,
          {
            size: 1.4,
            color: INK,
            anchor: 'middle',
            max: 2.3,
          },
        ),
    )
    .join('')

/** Toggle switch in its recess with the three words at the left. */
const toggle = (x: number, y: number, lamps: Lamps) =>
  recess(x - 4.4, y - 7.4, 9, 14.6, LOWER) +
  part(
    'switch',
    disc(x, y, 2.7, { fill: '#0A0D0E', stroke: '#8A959D', sw: 0.3 }) +
      disc(x, y + (lamps.run ? -1 : 0), 1.5, { fill: '#59646C' }),
  ) +
  ['RUN', 'STOP', 'MRES']
    .map((t, i) => label(x - 5.6, y - 1.4 + i * 2.6, t, { size: 1.7, color: INK, anchor: 'end' }))
    .join('')

const et200sp: Template = ({ w, h, model, lamps, param }) => {
  const x3 = model.ports.find((p) => p.kind === 'ethernet' && !p.label.includes('BusAdapter'))
  return (
    housing(0, 0, w, h, SLATE, 1) +
    box(0.3, 0.3, w - 0.6, 3.2, { fill: LOWER }) +
    box(52.6, 0.2, 14.9, 3.2, { fill: '#23292E', r: 0.3 }) +
    box(0.3, 3.6, 22.1, h - 4, { fill: RAISED, stroke: '#0B0F12', sw: 0.25 }) +
    box(22.6, 3.6, 20.5, h - 4, { fill: LOWER }) +
    disc(33, 110.3, 1.4, { fill: '#0A0D0E' }) +
    busAdapter(23, 3, 69.3, lamps) +
    // Third port, upright with the latch at the left.
    (x3
      ? label(4, 12.8, 'LK3', { size: 1.7, color: INK }) +
        group(16.1, 14, rj45(0, 0, { w: 15.2, h: 12.6 }), 90) +
        box(4.3, 26.1, 2.2, 2.8, { fill: '#B9C0C5' }) +
        led(5.4, 15.7, lamps.link, 'green', { w: 1.8, h: 2.4, name: 'LK3' }) +
        label(9.8, 32.4, 'PROFINET', { size: 1.7, color: INK, anchor: 'middle' }) +
        label(9.8, 34.6, '(LAN)', { size: 1.7, color: INK, anchor: 'middle' }) +
        label(9.8, 36.9, x3.label, { size: 1.8, color: INK, anchor: 'middle', max: 12 })
      : '') +
    box(0.3, 59.7, 22.1, 10.1, { fill: LOWER, stroke: '#0B0F12', sw: 0.25 }) +
    each(3, (i) => box(1 + i * 7.4, 61.4, 4.6, 6.6, { fill: '#1D2328', r: 0.3 })) +
    label(15.7, 84.6, 'X80', { size: 1.8, color: INK, anchor: 'middle' }) +
    label(15.7, 87, '24VDC', { size: 1.8, color: INK, anchor: 'middle' }) +
    supplyPlug(8.4, 88.4, 14, 25.3, (i) => i % 2 === 0) +
    label(12.9, 115.8, '2L+', { size: 1.4, color: INK, anchor: 'middle' }) +
    label(18, 115.8, '2M', { size: 1.4, color: INK, anchor: 'middle' }) +
    cover(43.3, 3.8, w - 43.8, 67.4, RAISED, 0.4) +
    each(13, (i) => box(45 + i * 4.2, 3.9, 2.4, 1.1, { fill: '#2B343B' })) +
    box(48.6, 16.2, 13, 31.5, { fill: param('failsafe', false) ? SAFE : '#8FA8B8', stroke: '#2F383F', sw: 0.25 }) +
    label(47.6, 54, 'SIMATIC', { size: 3, color: INK }) +
    label(47.6, 57.4, 'ET 200SP', { size: 3, color: INK }) +
    label(w - 3, 9, model.name.replace(/^CPU\s*/, ''), { size: 2, color: INK, anchor: 'end', max: 20 }) +
    shortLamps(82, 11.8, param<string[]>('leds', ['RUN/STOP', 'ERROR', 'MAINT']), lamps) +
    led(82.2, 65.6, lamps.power, 'green', { w: 1.5, h: 1.5, off: BLANK, name: 'PWR' }) +
    label(83.8, 66.2, 'PWR', { size: 1.7, color: INK }) +
    toggle(91.4, 75.6, lamps) +
    cardSlot(90.4, 84, { w: 25.7, h: 4.1, vertical: true }) +
    label(80.4, 94.6, 'X50 MC', { size: 1.7, color: INK }) +
    path('M80.4 95.8H84L85.4 97V99.4H80.4Z', { stroke: PRINT, sw: 0.3 }) +
    label(80.4, 101.8, 'PUSH', { size: 1.6, color: INK })
  )
}

/** Open Controller: PC sockets at the left edge, cooling fins in the middle, cards and supply at the right. */
const openController: Template = ({ w, h, model, lamps, param }) => {
  const upright = (x: number, y: number, text: string) => label(x, y, text, { size: 1.7, color: INK, rotate: -90 })
  return (
    housing(0, 0, w, h, SLATE, 1) +
    box(0.3, 0.3, w - 0.6, 3, { fill: LOWER }) +
    box(0.3, 3.4, 21.2, h - 3.8, { fill: RAISED, stroke: '#0B0F12', sw: 0.25 }) +
    // DisplayPort, upright: the cut corner is at the lower right.
    part(
      'connector',
      path('M6.7 12.7H14.3V28.8L12 31.1H6.7Z', { fill: '#B4BBC0', stroke: '#000000', sw: 0.25 }) +
        path('M7.9 13.9H13.1V28.3L11.5 29.9H7.9Z', { fill: '#0C0F11' }) +
        box(10.8, 16, 1.2, 11.6, { fill: '#DDE2E5', r: 0.2 }) +
        each(10, (i) => line(12, 16.7 + i * 1.13, 12.6, 16.7 + i * 1.13, '#C9A24A', 0.4)),
      'DisplayPort',
    ) +
    label(10.5, 35, 'X70 DPP', { size: 1.8, color: INK, anchor: 'middle' }) +
    each(4, (i) => usb(6, [57.4, 65.6, 74.8, 83.8][i]!, 'a') + upright(4.2, [62.8, 71, 80.2, 89.2][i]!, `X6${i}`)) +
    label(12.4, 55.6, 'USB', { size: 1.8, color: INK, anchor: 'middle' }) +
    group(19.8, 93.2, rj45(0, 0, { w: 16.2, h: 13.6, link: lamps.link }), 90) +
    label(12.8, 112.6, 'X2 PN/IE (LAN)', { size: 1.7, color: INK, anchor: 'middle', max: 16 }) +
    box(21.7, 3.4, 20.8, h - 3.8, { fill: LOWER }) +
    busAdapter(22.2, 3.5, 69.7, lamps) +
    each(4, (i) =>
      box(26.8 + (i % 2) * 5.6, 80.6 + Math.floor(i / 2) * 5.6, 5, 5, { fill: '#23292E', stroke: PRINT, sw: 0.25 }),
    ) +
    path('M31.9 95.4L36 102.4H27.8Z', { fill: SAFE, stroke: BLACK, sw: 0.4 }) +
    path('M30.4 97.9q1 1 0 2t0 1.6M32 97.4q1 1 0 2t0 2.2M33.6 97.9q1 1 0 2t0 1.6', { stroke: BLACK, sw: 0.35 }) +
    recess(42.7, 3.6, 71.6, h - 4.2, '#23292E') +
    each(7, (i) => cover(44 + i * 10.1, 4.6, 6.6, h - 6.4, RAISED, 0.6)) +
    box(114.5, 3.4, w - 114.9, h - 3.8, { fill: RAISED, stroke: '#0B0F12', sw: 0.25 }) +
    label(135, 8.8, model.name.replace(/^.*CPU\s*/, ''), { size: 2, color: INK, anchor: 'end', max: 18 }) +
    shortLamps(128.8, 11.7, param<string[]>('leds', ['RUN/STOP', 'ERROR', 'MAINT']), lamps) +
    box(118.6, 16, 13.3, 32.1, { fill: '#8FA8B8', stroke: '#2F383F', sw: 0.25 }) +
    label(117, 54.6, 'SIMATIC', { size: 3, color: INK }) +
    label(117, 58, 'ET 200SP', { size: 3, color: INK }) +
    led(133.9, 65.4, lamps.power, 'green', { w: 1.5, h: 1.5, off: BLANK, name: 'PWR' }) +
    label(132.4, 66, 'PWR', { size: 1.7, color: INK, anchor: 'end' }) +
    cover(136.6, 12.5, 22.8, 56.2, SLATE, 0.5) +
    upright(139.4, 64, 'X50 CFast') +
    toggle(151.1, 75.7, lamps) +
    cardSlot(150.4, 83.6, { w: 26, h: 4.1, vertical: true }) +
    label(148.6, 95.4, 'X51 SD', { size: 1.7, color: INK, anchor: 'end' }) +
    label(148.6, 97.8, 'PUSH', { size: 1.6, color: INK, anchor: 'end' }) +
    label(126.7, 95.8, 'X80 24VDC', { size: 1.7, color: INK, anchor: 'middle' }) +
    supplyPlug(120.9, 97.4, 11.6, 16.4, (i) => i < 2)
  )
}

/** Box computer on the wall: every socket is on its underside, the front has lamps and a plan of the sockets. */
const boxComputer: Template = ({ w, h, lamps, param }) => {
  const frame = (x: number, y: number, bw: number, bh: number, text: string, dashed = false) =>
    box(x, y, bw, bh, { stroke: PRINT, sw: 0.25, opacity: dashed ? 0.5 : 1 }) +
    label(x + bw / 2, y + bh / 2 + 0.7, text, { size: 1.9, color: INK, anchor: 'middle', max: bw - 1 })
  return (
    housing(0, 0, w, h, '#3E464D', 1) +
    each(2, (i) => screw(4.7, 13.3 + i * 106.1, 2.2) + screw(w - 5.3, 13.3 + i * 106.1, 2.2)) +
    [10.6, 25.2, 29.2, 44, 48, 63, 72.6, 105.4].map((x) => seam(x, 0.4, x, h - 0.4)).join('') +
    cover(114.6, 0.4, 136.4, h - 0.8, '#4A545C', 0.3) +
    label(121, 14, 'SIMATIC IPC427E', { size: 5, color: INK, weight: 600 }) +
    box(129.4, 93.6, 109.3, 22.2, { stroke: PRINT, sw: 0.3 }) +
    label(133, 97.2, '24 V DC', { size: 1.9, color: INK }) +
    frame(131.6, 100.6, 3.4, 8, 'O I') +
    frame(138, 102, 9.4, 4.6, 'X80') +
    label(142.7, 109.6, 'L+  M', { size: 1.9, color: INK, anchor: 'middle' }) +
    label(155.6, 97.2, 'USB', { size: 1.9, color: INK }) +
    frame(155.4, 98.2, 7.6, 3.4, 'X60') +
    frame(163.8, 98.2, 7.6, 3.4, 'X62') +
    frame(155.4, 102.6, 7.6, 3.4, 'X61') +
    frame(163.8, 102.6, 7.6, 3.4, 'X63') +
    label(173.6, 97.2, 'DPP', { size: 1.9, color: INK }) +
    frame(173.4, 102.6, 7.8, 3.4, 'X71') +
    label(186.6, 97.2, 'DPP', { size: 1.9, color: INK }) +
    frame(186.4, 102.6, 7.8, 3.4, 'X70') +
    frame(155.4, 107.4, 23.4, 3.6, 'X50 CFast') +
    label(204, 97.2, 'PN/IE (LAN)', { size: 1.9, color: INK }) +
    frame(200, 101, 8.4, 5, 'X1 P1') +
    frame(209.6, 101, 8.4, 5, 'X2 P1') +
    frame(219.2, 101, 8.4, 5, 'X3 P1', true) +
    frame(209.6, 109.4, 8.4, 4, 'COM1', true) +
    frame(224.2, 109.4, 8.4, 4, 'COM2', true) +
    param<string[]>('leds', [])
      .map((l, i) => {
        const [, lit, color] = statusLed(l, lamps)
        const name = l === 'PC' ? 'PC ON/WD' : l
        const x = 131.7 + i * 12
        return (
          led(x, 130, lit, color, { w: 3.6, h: 4, off: '#1B2125', name }) +
          label(x, 125.6, name, { size: 1.9, color: INK, anchor: 'middle', max: 11 }) +
          (i ? label(x + 2.6, 131.4, `L${i}`, { size: 1.9, color: INK }) : '')
        )
      })
      .join('') +
    box(0.4, h - 1, w - 0.8, 0.7, { fill: '#AEB7BD' })
  )
}

const software: Template = (s) => (s.w > 200 ? boxComputer(s) : openController(s))

export const siemensPlc: Record<string, Template> = {
  'siemens-s7-1500': s71500,
  'siemens-s7-1500-rh': s71500,
  'siemens-s7-1200': s71200,
  'siemens-s7-1200-g2': s71200g2,
  'siemens-s7-300': s7300,
  'siemens-s7-400': s7400,
  'siemens-s7-200': s7200,
  'siemens-s7-200-smart': smart,
  'siemens-logo-8': logo8,
  'siemens-logo-9': logo9,
  'siemens-et200sp-cpu': et200sp,
  'siemens-s7-1500-software-controller': software,
}
