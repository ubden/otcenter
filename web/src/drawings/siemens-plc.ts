import {
  box,
  button,
  cardSlot,
  cover,
  dial,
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

/** Colour display of the S7-1500: status bar, CPU name and four menu tiles. */
function cpuDisplay(x: number, y: number, w: number, h: number, name: string, lamps: Lamps, safe = false) {
  const lit = lamps.power
  const bar = lamps.error ? '#D6342B' : lamps.stop || lamps.warning ? '#E0A100' : TEAL
  return (
    recess(x - 1.2, y - 1.2, w + 2.4, h + 2.4, '#0B0E10', 1) +
    box(x, y, w, h, { fill: lit ? '#1C2A33' : '#15191C' }) +
    (lit
      ? box(x, y, w, h * 0.2, { fill: bar }) +
        label(x + w * 0.05, y + h * 0.15, lamps.run ? 'RUN' : lamps.stop ? 'STOP' : '', {
          size: h * 0.14,
          color: '#FFFFFF',
          weight: 700,
        }) +
        label(x + w * 0.05, y + h * 0.42, name, {
          size: Math.min(h * 0.16, w * 0.15),
          color: '#FFFFFF',
          max: w * 0.9,
        }) +
        each(4, (i) =>
          box(x + w * (0.05 + i * 0.235), y + h * 0.62, w * 0.19, h * 0.24, { fill: i ? '#35505E' : TEAL, r: 0.4 }),
        ) +
        (safe ? box(x, y + h * 0.91, w, h * 0.09, { fill: SAFE }) : '')
      : '')
  )
}

const s71500: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const cpu = param('onboardIo', false) ? 35 : w > 100 ? 105 : w
  const large = param<string>('display', 'small') === 'large'
  const short = model.name.replace(/^CPU\s*/, '')
  const sync = param('sync', false)
  const rj = portCount(model, 'ethernet')
  const dp = portCount(model, 'profibus') > 0
  const narrow = cpu < 60
  const dw = narrow ? cpu - 9 : Math.min(cpu - 14, 56)
  const dh = large ? 34 : 21
  const dx = (cpu - dw) / 2
  const keysY = 19 + dh

  const keys = narrow
    ? each(3, (i) => button(dx + i * (dw / 3) + 0.4, keysY, dw / 3 - 0.8, 4.6, '#4B5359', ['ESC', '◂▸', 'OK'][i], INK))
    : each(6, (i) =>
        button(dx + i * (dw / 6) + 0.5, keysY, dw / 6 - 1, 5.4, '#4B5359', ['ESC', '◂', '▴', '▾', '▸', 'OK'][i], INK),
      )

  const bayTop = keysY + (narrow ? 8 : 10)
  const bay = h - 8 - bayTop
  const perRow = narrow ? 1 : 2
  const portNames = model.ports
    .filter((p) => p.kind === 'ethernet')
    .flatMap((p) => Array.from({ length: p.count }, (_, i) => `${p.label.split(' ')[0]} P${i + 1}`))
  const portAt = (i: number) => {
    const col = i % perRow
    const row = Math.floor(i / perRow)
    const px = narrow ? (cpu - 14) / 2 + 2.5 : 8 + col * 26
    const py = bayTop + 5 + row * 17
    return (
      rj45(px, py, { link: lamps.link }) +
      label(narrow ? px - 1.2 : px, narrow ? py + 7 : py - 1.2, portNames[i] ?? '', {
        size: 2.1,
        color: INK,
        anchor: narrow ? 'end' : 'start',
        max: narrow ? 8 : 14,
      })
    )
  }

  const door =
    recess(3, bayTop, cpu - 6, bay, '#262B2F') +
    each(rj, portAt) +
    (dp && !narrow ? dsub(cpu > 90 ? 62 : 8, cpu > 90 ? bayTop + 7 : h - 27, 9, { length: 30 }) : '') +
    (sync
      ? each(2, (i) => {
          const x = cpu - 46 + i * 15
          return (
            box(x, bayTop + 26, 13, 22, { fill: '#50585E', r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
            each(2, (k) => disc(x + 6.5, bayTop + 32 + k * 9, 2.6, { fill: '#0B0E10', stroke: '#6FB7E8', sw: 0.7 }))
          )
        })
      : '') +
    cardSlot(narrow ? 6 : cpu - 9, bayTop + (narrow ? 42 : 5), { w: narrow ? 22 : 24, h: 3, vertical: true }) +
    (narrow ? '' : label(cpu - 7.4, bayTop + 33, 'SMC', { size: 2, color: INK, anchor: 'middle' })) +
    group(cpu - 27, h - 19, terminals(0, 0, 4, { pitch: 5, height: 9, type: 'push', color: '#1D2225' }))

  const front =
    housing(0, 0, cpu, h, DARK) +
    box(0.6, 0.6, cpu - 1.2, 4, { fill: '#6E777D', opacity: 0.55 }) +
    each(3, (i) => {
      const [name, lit, color] = statusLed(param<string[]>('leds', ['RUN/STOP', 'ERROR', 'MAINT'])[i] ?? '', lamps)
      const step = (cpu - 8) / 3
      return (
        led(5.5 + i * step, 9, lit, color, { w: 2.6, h: 1.5 }) +
        label(5.5 + i * step - 1.3, 13.4, name, { size: narrow ? 1.5 : 2.1, color: INK, max: step - (narrow ? 2 : 1) })
      )
    }) +
    cpuDisplay(dx, 17, dw, dh, model.name, lamps, /\d[TH]?F/.test(short)) +
    keys +
    door +
    label(cpu / 2, h - 3, short, { size: narrow ? 3 : 3.8, color: INK, anchor: 'middle', weight: 600, max: cpu - 5 })

  const io = param('onboardIo', false)
    ? each(2, (i) => {
        const x = 35 + (i * (w - 35)) / 2
        const mw = (w - 35) / 2
        return (
          housing(x, 0, mw, h, DARK) +
          label(x + mw / 2, 9, param<string[]>('blocks', ['AI 5 / AQ 2', 'DI 32 / DQ 32'])[i] ?? '', {
            size: 2.6,
            color: INK,
            anchor: 'middle',
            max: mw - 4,
          }) +
          recess(x + 3, 13, 9, h - 22, '#23282C') +
          each(
            16,
            (k) =>
              led(x + 6, 18 + k * 7, false, 'green', { r: 0.7 }) + led(x + 9, 18 + k * 7, false, 'green', { r: 0.7 }),
          ) +
          cover(x + 13, 13, mw - 16, h - 22, '#454C52') +
          each(20, (k) => box(x + 15, 17 + k * 5.7, mw - 20, 3.4, { fill: '#2A3034', r: 0.3 }))
        )
      })
    : ''

  // The widest CPUs carry blank fronts to the right of the display section.
  const side =
    !io && w > cpu
      ? housing(cpu, 0, w - cpu, h, DARK) +
        cover(cpu + 4, 8, w - cpu - 8, h - 16, '#434A50', 1.5) +
        vents(cpu + 10, h - 40, w - cpu - 20, 22, 7) +
        label(cpu + 9, 20, 'S7-1500', { size: 5, color: INK, weight: 600 })
      : ''
  return front + io + side
}

const s71200: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const board = { w: 38, h: 46 }
  const bx = (w - board.w) / 2 + (w > 100 ? 4 : 8)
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
    ledColumn(6.5, 37, 6, statusLeds(['RUN/STOP', 'ERROR', 'MAINT'], lamps), {
      size: 2,
      w: 2.8,
      h: 1.5,
      color: '#333B41',
    }) +
    (param('failsafe', false) ? each(2, (i) => box(i ? w - 2 : 0, 38, 2, 24, { fill: SAFE, r: 0.3 })) : '') +
    cover(bx, 27.5, board.w, board.h - 2, '#E5E8EA', 1.4) +
    box(bx + 4, 33, board.w - 8, 8, { fill: '#C4CACD', r: 0.8 }) +
    label(bx + board.w / 2, 38.4, 'SB', { size: 3.4, color: '#7B858B', anchor: 'middle', weight: 600 }) +
    vents(bx + 6, 52, board.w - 12, 14, 5, { color: '#6C767C' }) +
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

const s71200g2: Template = ({ w, h, model, lamps, param }) => {
  const boards = param('boards', 1)
  const bx = w - 7 - boards * 16.5
  return (
    housing(0, 0, w, h, DARK, 2) +
    each(
      2,
      (i) =>
        box(6 + i * 18, 1.2, 15, 6, { fill: '#B9C0C5', r: 0.5, stroke: '#000000', sw: 0.25 }) +
        box(8 + i * 18, 2.4, 11, 3.6, { fill: '#0C0F11' }) +
        led(8 + i * 18, 9.6, lamps.link, 'green', { r: 0.7 }) +
        label(10 + i * 18, 10.4, `P${i + 1}`, { size: 2, color: INK }),
    ) +
    cover(3, 13, w - 6, 21, '#4A5157') +
    label(7, 21, 'S7-1200 G2', { size: 3.6, color: INK, weight: 600 }) +
    label(7, 27.5, model.name, { size: 3.2, color: INK, max: w - 14 }) +
    (param('failsafe', false) ? box(3, 30.6, w - 6, 2, { fill: SAFE }) : '') +
    ledColumn(7.5, 42, 6.4, statusLeds(['RUN/STOP', 'ERROR', 'MAINT'], lamps), {
      size: 2.2,
      w: 3,
      h: 1.6,
      color: INK,
    }) +
    each(
      boards,
      (i) =>
        cover(bx + i * 16.5, 38, 15, 56, '#51595F') +
        box(bx + 2.5 + i * 16.5, 42, 10, 6, { fill: '#6B747A', r: 0.6 }) +
        vents(bx + 3.5 + i * 16.5, 78, 8, 12, 5),
    ) +
    recess(5, 62, bx - 9, 32, '#2B3135') +
    each(14, (i) =>
      led(9 + (i % 7) * ((bx - 17) / 6), 68 + Math.floor(i / 7) * 6, false, 'green', { r: 0.75, io: ['in', i] }),
    ) +
    each(10, (i) =>
      led(9 + (i % 5) * ((bx - 17) / 6), 83 + Math.floor(i / 5) * 6, false, 'green', { r: 0.75, io: ['out', i] }),
    ) +
    label(6.5, 66, 'DI', { size: 1.7, color: INK }) +
    label(6.5, 81, 'DQ', { size: 1.7, color: INK }) +
    cover(3, 98, w - 6, 24, '#4A5157') +
    each(Math.floor((w - 14) / 4.5), (i) => box(7.5 + i * 4.5, 114, 2.4, 4, { fill: '#1F2428', r: 0.4 })) +
    path(`M${w - 13} 107a3 3 0 0 1 0 5M${w - 11} 105.4a5.4 5.4 0 0 1 0 8.2M${w - 15} 108.4a1.2 1.2 0 0 1 0 2.2`, {
      stroke: '#AEB6BB',
      sw: 0.6,
    })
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

/** 24 V plug at the bottom left of the S7-300 CPUs. */
const s7300Plug = (x: number, y: number) =>
  terminals(x, y, 4, { pitch: 5, height: 9.4, type: 'plug', color: '#1D2225' }) +
  label(x + 21, y + 2.6, 'L+', { size: 1.9, color: INK }) +
  label(x + 21, y + 5.7, 'X20', { size: 1.9, color: INK }) +
  label(x + 21, y + 8.8, 'M', { size: 1.9, color: INK })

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
        label(x + 6.6, y - 2.6 + i * 23, `X5 P${i + 1}`, { size: 2, color: INK, max: 9 }) +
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
    label(4, 262, 'EXT.-BATT.', { size: 2, color: INK, max: w - 8 }) +
    disc(8, 268, 3, { fill: '#8C959B', stroke: '#000000', sw: 0.25 }) +
    disc(8, 268, 1.5, { fill: '#0C0F11' }) +
    screw(w / 2, h - 7, 2.4)
  )
}

function brick(s: Scene, o: { flap: string; body: string; face: string; inkOnFace: string; flapH: number }) {
  const { w, h } = s
  return (
    housing(0, 0, w, h, o.body) +
    box(1, o.flapH, w - 2, h - 2 * o.flapH, { fill: o.face }) +
    cover(1, 1, w - 2, o.flapH - 1, o.flap) +
    cover(1, h - o.flapH, w - 2, o.flapH - 1, o.flap) +
    each(
      Math.floor((w - 12) / 5.4),
      (i) =>
        box(7 + i * 5.4, o.flapH - 5, 3, 2.6, { fill: '#1F2428', r: 0.4 }) +
        box(7 + i * 5.4, h - o.flapH + 2.4, 3, 2.6, { fill: '#1F2428', r: 0.4 }),
    )
  )
}

const s7200: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const di = { 90: 8, 120.5: 14, 140: 14, 190: 24 }[w] ?? 8
  return (
    brick(s, { flap: '#4E565C', body: '#454D53', face: '#C9CFD2', inkOnFace: '#262D32', flapH: 18 }) +
    label(6, 10, 'S7-200', { size: 4, color: INK, weight: 600 }) +
    label(w - 6, 10, model.name, { size: 3.6, color: INK, anchor: 'end', max: w * 0.45 }) +
    ledColumn(8, 25, 5, statusLeds(['SF/DIAG', 'RUN', 'STOP'], lamps), { size: 2.4, w: 3, h: 1.8, color: '#262D32' }) +
    each(di, (i) =>
      led(w * 0.36 + (i * (w * 0.4)) / 24 + (i * 26) / di, 26, false, 'green', { r: 0.8, io: ['in', i] }),
    ) +
    each(Math.round(di * 0.7), (i) =>
      led(w * 0.36 + (i * (w * 0.4)) / 24 + (i * 26) / di, 37, false, 'green', { r: 0.8, io: ['out', i] }),
    ) +
    label(w * 0.36 - 2, 30.6, 'I', { size: 2.2, color: '#262D32' }) +
    label(w * 0.36 - 2, 41.6, 'Q', { size: 2.2, color: '#262D32' }) +
    cover(w - 20, 21, 16, h - 42, '#B3BABE') +
    slider(w - 15, 26, 3.4, 11, lamps.run ? 0 : 1) +
    dial(w - 8, 32, 2.2, 40) +
    each(portCount(model, 'rs485'), (i) => dsub(6 + i * 28, h - 34, 9, { length: 25 })) +
    (param('analog', false) ? terminals(w * 0.5, 44, 8, { pitch: 4, height: 7, type: 'plug' }) : '')
  )
}

const smart: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const eth = portCount(model, 'ethernet')
  return (
    brick(s, { flap: '#4A5258', body: '#545C62', face: '#DDE1E3', inkOnFace: '#262D32', flapH: 21 }) +
    label(eth ? 24 : 6, 11, 'S7-200 SMART', { size: 3.6, color: INK, weight: 600, max: w * 0.4 }) +
    label(w - 6, 11, model.name, { size: 3.6, color: INK, anchor: 'end', max: w * 0.3 }) +
    (eth ? rj45(6, 3, { link: lamps.link }) : '') +
    ledColumn(7.5, 32, 5.6, statusLeds(['RUN', 'STOP', 'ERROR'], lamps), {
      size: 2.4,
      w: 3,
      h: 1.8,
      color: '#262D32',
    }) +
    (param('board', true)
      ? cover(w * 0.36, 29, 38, 38, '#EEF0F1', 1.4) +
        box(w * 0.36 + 5, 34, 28, 6, { fill: '#C9CFD2', r: 0.8 }) +
        vents(w * 0.36 + 7, 50, 24, 11, 4, { color: '#6C767C' })
      : '') +
    each(model.digital_inputs ?? 12, (i) => led(w * 0.36 + i * 3.4, 25, false, 'green', { r: 0.75, io: ['in', i] })) +
    each(model.digital_outputs ?? 8, (i) =>
      led(w * 0.36 + i * 3.4, h - 25, false, 'green', { r: 0.75, io: ['out', i] }),
    ) +
    dsub(6, h - 38, 9, { length: 26 })
  )
}

const logo: Template = ({ w, h, model, lamps, param }) => {
  const display = param('display', true)
  const nine = model.id.includes('logo-9')
  const power = param<string[]>('power', ['L+', 'M'])
  const names = [...power, ...Array.from({ length: 8 }, (_, i) => `I${i + 1}`)]
  const pitch = (w - 7) / names.length
  return (
    railClip(12, -1.4) +
    railClip(w - 20, -1.4) +
    housing(0, 0, w, h, '#DFE3E3', 2) +
    terminals(3.5, 5, names.length, { pitch, height: 8.5, color: '#C3C9CA', names }) +
    seam(0, 16, w, 16) +
    seam(0, h - 17, w, h - 17) +
    box(3, 17.5, w - 6, h - 36, { fill: '#EDF0F0', r: 1.5, stroke: '#7A858A', sw: 0.25 }) +
    label(6, 22.4, model.name, { size: 2.7, color: '#333B41', weight: 600, max: w - 22 }) +
    (display
      ? nine
        ? recess(9, 25, 53.5, 41, '#101417') +
          box(11.4, 27.2, 48.8, 36.6, { fill: lamps.power ? '#1D3D52' : '#15191C' }) +
          (lamps.power
            ? box(11.4, 27.2, 48.8, 6, { fill: TEAL }) +
              label(14, 31.6, lamps.run ? 'RUN' : 'STOP', { size: 3.4, color: '#FFFFFF', weight: 700 }) +
              each(6, (i) =>
                box(14 + (i % 3) * 15, 36 + Math.floor(i / 3) * 12, 12.6, 9.4, { fill: '#2F5C76', r: 0.8 }),
              )
            : '')
        : recess(7, 24.5, 43, 27, '#20272B') +
          box(8.6, 26, 39.8, 24, {
            fill: lamps.power ? (lamps.stop || lamps.error ? '#F0A548' : '#E7F1F4') : '#6D787C',
          }) +
          (lamps.power
            ? each(6, (i) => box(11, 28 + i * 3.6, 30 - ((i * 7) % 16), 1.7, { fill: '#25323A', opacity: 0.85 }))
            : '') +
          button(8, 56, 11, 7, '#8E999F', 'ESC') +
          button(25, 53.6, 6.4, 5, '#8E999F', '▴') +
          button(25, 64, 6.4, 5, '#8E999F', '▾') +
          button(20, 58.8, 6.4, 5, '#8E999F', '◂') +
          button(30, 58.8, 6.4, 5, '#8E999F', '▸') +
          button(38, 56, 11, 7, '#8E999F', 'OK') +
          cover(53, 25, 13, 24, '#DCE1E2') +
          cardSlot(56, 30, { w: 13, h: 2.2, vertical: true }) +
          rj45(53, 53, { link: lamps.link, w: 13, h: 11.5 })
      : led(10, 32, lamps.run || lamps.stop, lamps.run ? 'green' : 'orange', { r: 1.6 }) +
        label(13.6, 33.2, 'RUN/STOP', { size: 2.8, color: '#333B41' }) +
        rj45(w - 21, 52, { link: lamps.link }) +
        vents(8, 44, w - 36, 16, 5, { color: '#7A858A' })) +
    each(
      4,
      (i) =>
        terminals(4 + i * ((w - 8) / 4) + 1.2, h - 12.5, 2, { pitch: 6.6, height: 8, color: '#C3C9CA' }) +
        label(4 + i * ((w - 8) / 4) + 7.8, h - 14, `Q${i + 1}`, { size: 2.2, anchor: 'middle' }),
    )
  )
}

const et200sp: Template = ({ w, h, model, lamps, param }) => {
  const x3 = model.ports.find((p) => p.kind === 'ethernet' && !p.label.includes('BusAdapter'))
  return (
    housing(0, 0, w, h, DARK, 2) +
    box(2, 2, w - 4, 11, { fill: DARKER, r: 1 }) +
    param<string[]>('leds', ['RUN/STOP', 'ERROR', 'MAINT'])
      .map((l, i) => {
        const [name, lit, color] = statusLed(l, lamps)
        return led(7 + i * 17, 6, lit, color, { w: 3, h: 1.6 }) + label(5.5 + i * 17, 11, name, { size: 2, color: INK })
      })
      .join('') +
    led(60, 6, lamps.power, 'green', { w: 3, h: 1.6 }) +
    label(58.5, 11, 'PWR', { size: 2, color: INK }) +
    label(6, 24, model.name, { size: 4.6, color: INK, weight: 600, max: w * 0.56 }) +
    label(6, 30.4, 'ET 200SP', { size: 3.4, color: '#B9C1C6' }) +
    box(6, 34, 34, 8, { fill: param('failsafe', false) ? SAFE : LIGHT, r: 0.6 }) +
    label(8, 39.4, model.order_code ?? '', { size: 2.3, color: '#262D32', max: 30 }) +
    cover(4, 50, 40, 58, '#4A5157') +
    label(7, 56, 'BusAdapter', { size: 2.4, color: INK }) +
    each(
      2,
      (i) =>
        rj45(7 + i * 17.5, 72, { link: lamps.link, w: 15.5, h: 14 }) +
        label(7 + i * 17.5, 70.4, `P${i + 1}R`, { size: 2.3, color: INK }),
    ) +
    (x3
      ? rj45(50, 72, { link: lamps.link, w: 15.5, h: 14 }) +
        label(50, 70.4, x3.label, { size: 2.3, color: INK, max: 16 })
      : '') +
    cover(70, 18, w - 74, 40, '#464D53') +
    cardSlot(74, 26, { w: 24, h: 3, vertical: true }) +
    slider(86, 28, 4, 14, lamps.run ? 0 : 0.5) +
    ['RUN', 'STOP', 'MRES'].map((t, i) => label(85, 31 + i * 5, t, { size: 1.8, color: INK, anchor: 'end' })).join('') +
    recess(72, 66, w - 77, 40, '#262B2F') +
    each(2, (i) => terminals(75, 72 + i * 15, 3, { pitch: 6, height: 10, type: 'push', color: '#1D2225' })) +
    label(75, 105, '24 V DC', { size: 2.3, color: INK })
  )
}

const software: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (w > 200) {
    return (
      housing(0, 0, w, h, '#B4BABD', 2) +
      vents(8, 6, w - 16, 62, 44, { vertical: true, color: '#3A4247' }) +
      box(4, 74, w - 8, h - 80, { fill: '#8F989D', r: 1 }) +
      label(12, 84, model.name, { size: 5, weight: 600, max: 110 }) +
      param<string[]>('leds', [])
        .map((l, i) => {
          const [name, lit, color] = statusLed(l, lamps)
          return led(14 + i * 24, 92, lit, color, { r: 1.5 }) + label(17.6 + i * 24, 93.2, name, { size: 3 })
        })
        .join('') +
      each(3, (i) => rj45(14 + i * 20, 106, { link: lamps.link, w: 16, h: 14 })) +
      each(4, (i) => usb(82 + (i % 2) * 17, 104 + Math.floor(i / 2) * 9, 'a')) +
      each(2, (i) => box(124 + i * 24, 108, 18, 7, { fill: '#0C0F11', stroke: '#DDE2E4', sw: 0.6, r: 0.8 })) +
      dsub(178, 105, 9, { male: true }) +
      terminals(218, 104, 4, { pitch: 7, height: 14, type: 'plug' })
    )
  }
  return (
    et200sp({ ...s, w: 100 }) +
    housing(100, 0, w - 100, h, DARK, 2) +
    label(106, 11, 'PC', { size: 4, color: INK, weight: 600 }) +
    each(4, (i) => usb(106 + (i % 2) * 17, 20 + Math.floor(i / 2) * 11, 'a')) +
    rj45(106, 48, { link: lamps.link, w: 15.5, h: 14 }) +
    box(126, 50, 18, 7, { fill: '#0C0F11', stroke: '#AEB6BB', sw: 0.6, r: 0.8 }) +
    label(126, 47.6, 'DP', { size: 2.3, color: INK }) +
    cover(105, 70, w - 110, 36, '#464D53') +
    cardSlot(110, 80, { w: 36, h: 3.4, name: 'CFast' }) +
    cardSlot(110, 95, { w: 26, h: 3, name: 'SD' })
  )
}

export const siemensPlc: Record<string, Template> = {
  'siemens-s7-1500': s71500,
  'siemens-s7-1500-rh': s71500,
  'siemens-s7-1200': s71200,
  'siemens-s7-1200-g2': s71200g2,
  'siemens-s7-300': s7300,
  'siemens-s7-400': s7400,
  'siemens-s7-200': s7200,
  'siemens-s7-200-smart': smart,
  'siemens-logo-8': logo,
  'siemens-logo-9': logo,
  'siemens-et200sp-cpu': et200sp,
  'siemens-s7-1500-software-controller': software,
}
