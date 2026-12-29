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

/** Colour display of the S7-1500: status bar, CPU name and four menu tiles. */
function cpuDisplay(x: number, y: number, w: number, h: number, name: string, lamps: Lamps) {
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
        )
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
        label(5.5 + i * step - 1.3, 13.4, name, { size: narrow ? 1.7 : 2.1, color: INK, max: step - 1 })
      )
    }) +
    cpuDisplay(dx, 17, dw, dh, model.name, lamps) +
    keys +
    door +
    label(cpu / 2, h - 3, short, { size: narrow ? 3 : 3.8, color: INK, anchor: 'middle', weight: 600, max: cpu - 5 }) +
    (/\dH?F|F-/.test(short) ? box(3, h - 7.4, cpu - 6, 1.2, { fill: '#F2C500' }) : '')

  const io = param('onboardIo', false)
    ? each(2, (i) => {
        const x = 35 + (i * (w - 35)) / 2
        const mw = (w - 35) / 2
        return (
          housing(x, 0, mw, h, DARK) +
          label(x + mw / 2, 9, i ? 'DI 32 / DQ 32' : 'AI 5 / AQ 2', {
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
    cover(bx, 27.5, board.w, board.h, '#E5E8EA', 1.4) +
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
    (param('failsafe', false) ? box(3, 30.6, w - 6, 2, { fill: '#F2C500' }) : '') +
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

const s7300: Template = ({ w, h, model, lamps, param }) => {
  const compact = param('compact', false)
  const cpu = compact ? 40 : w
  const leds = param<string[]>('leds', ['SF', 'DC5V', 'FRCE', 'RUN', 'STOP'])
  const pn = portCount(model, 'ethernet')
  const dp = portCount(model, 'profibus')
  const wide = cpu > 60
  const pitch = Math.min(4.3, 30 / leds.length)
  const base =
    housing(0, 0, cpu, h, MID) +
    box(1.5, 1.5, cpu - 3, 7, { fill: LIGHT, r: 0.5 }) +
    label(cpu / 2, 6.4, model.name.replace(/^CPU\s*/, 'CPU '), {
      size: 3.2,
      anchor: 'middle',
      color: '#262D32',
      weight: 700,
      max: cpu - 6,
    }) +
    recess(3, 10.5, wide ? 34 : cpu - 6, 33, '#3A4045') +
    ledColumn(6.5, 14, pitch, statusLeds(leds, lamps), { size: 2.4, w: 2.8, h: 1.7, color: INK }) +
    cardSlot(wide ? 44 : 6, wide ? 20 : 46.5, { w: 26, h: 3 }) +
    disc(wide ? 74 : 35.5, wide ? 21.5 : 48, 1.4, { fill: '#D7DCDF', stroke: '#000000', sw: 0.2 }) +
    label(wide ? 44 : 6, wide ? 27 : 53, 'MMC', { size: 2, color: INK }) +
    slider(wide ? 44 : 17, wide ? 33 : 52, 14, 3.4, lamps.run ? 0 : 0.5) +
    label(wide ? 60 : 33, wide ? 35.8 : 54.8, wide ? 'RUN STOP MRES' : 'R S M', { size: 1.9, color: INK })
  const ports = wide
    ? recess(3, 48, w - 6, 60, '#3A4045') +
      dsub(9, 58) +
      label(9, 55.6, 'X1 MPI/DP', { size: 2.4, color: INK }) +
      dsub(9, 84) +
      label(9, 81.6, 'X2 DP', { size: 2.4, color: INK }) +
      each(
        pn,
        (i) =>
          rj45(60 + i * 20, 62, { link: lamps.link, w: 16, h: 14 }) +
          label(60 + i * 20, 59.6, `X3 P${i + 1}`, { size: 2.4, color: INK }),
      ) +
      vents(60, 88, w - 72, 14, 5)
    : dsub(4.5, 60, 9, { length: 31 }) +
      label(4.5, 58.8, dp || !pn ? 'X1 MPI' : 'X1 MPI/DP', { size: 2.1, color: INK }) +
      (dp ? dsub(4.5, 82, 9, { length: 31 }) + label(4.5, 80.8, 'X2 DP', { size: 2.1, color: INK }) : '') +
      each(
        pn,
        (i) =>
          rj45(4.5 + i * 16.5, 82, { link: lamps.link }) +
          label(4.5 + i * 16.5, 80.8, `X2 P${i + 1}`, { size: 2.1, color: INK }),
      ) +
      (!dp && !pn ? cover(3, 78, cpu - 6, 22, '#6B7379') : '')
  const power = group(
    (cpu - 26) / 2,
    110,
    terminals(0, 0, 5, { pitch: 5.2, height: 9, color: '#23282C', names: ['L+', 'M', 'L+', 'M', '⏚'], nameColor: INK }),
  )
  const io = compact
    ? each(
        2,
        (i) =>
          housing(40 + i * 40, 0, 40, h, MID) +
          box(41.5 + i * 40, 1.5, 37, 7, { fill: LIGHT, r: 0.5 }) +
          label(60 + i * 40, 6.4, i ? 'DI 24 / DO 16' : 'AI 5 / AO 2', {
            size: 2.6,
            anchor: 'middle',
            color: '#262D32',
          }) +
          each(16, (k) => led(45 + i * 40, 15 + k * 6, false, 'green', { r: 0.75 })) +
          cover(50 + i * 40, 11, 27, 104, '#6B7379') +
          box(53 + i * 40, 15, 21, 96, { fill: '#E9ECEC', r: 0.4 }) +
          each(20, (k) => line(53 + i * 40, 19.4 + k * 4.7, 74 + i * 40, 19.4 + k * 4.7, '#8E989E', 0.2)),
      )
    : ''
  return base + ports + power + io
}

const s7400: Template = ({ w, h, model, lamps, param }) => {
  const leds = param<string[]>('leds', ['INTF', 'EXTF', 'FRCE', 'RUN', 'STOP'])
  const wide = w > 30
  const pn = portCount(model, 'ethernet')
  const modules = param('modules', 0)
  const half = Math.ceil(leds.length / 2)
  const columns = wide ? [leds.slice(0, half), leds.slice(half)] : [leds]
  const x = wide ? 9.5 : 1
  return (
    housing(0, 0, w, h, '#666E74') +
    screw(w / 2, 6, 2.4) +
    screw(w / 2, h - 6, 2.4) +
    box(2, 12, w - 4, 15, { fill: LIGHT, r: 0.5 }) +
    label(w / 2, 18.4, model.name, { size: 3.4, anchor: 'middle', weight: 700, max: w - 6 }) +
    label(w / 2, 24, model.order_code ?? '', { size: 2.2, anchor: 'middle', color: '#4A535A', max: w - 6 }) +
    recess(2, 30, w - 4, 44, '#3A4045') +
    columns
      .map((names, i) =>
        ledColumn(5.5 + i * (w / 2 - 1), 35, 40 / Math.max(half, wide ? 1 : leds.length), statusLeds(names, lamps), {
          size: 2.3,
          w: 2.6,
          h: 1.6,
          color: INK,
        }),
      )
      .join('') +
    cardSlot(wide ? 8 : 5, 80, { w: 32, h: 4, vertical: true }) +
    dial(wide ? 32 : 17, 92, 4.4, lamps.run ? -40 : 0) +
    label(wide ? 32 : 17, 101, 'RUN STOP', { size: 1.8, anchor: 'middle', color: INK }) +
    dsub(x + (wide ? 8 : 5), 120, 9, { vertical: true, length: 31 }) +
    label(w / 2, 117.6, 'X1', { size: 2.6, anchor: 'middle', color: INK }) +
    (portCount(model, 'profibus')
      ? dsub(x + (wide ? 8 : 5), 162, 9, { vertical: true, length: 31 }) +
        label(w / 2, 159.6, 'X2', { size: 2.6, anchor: 'middle', color: INK })
      : '') +
    each(
      pn,
      (i) =>
        rj45(wide ? 18 : 6, (portCount(model, 'profibus') ? 200 : 162) + i * 16, { link: lamps.link }) +
        label(wide ? 34 : 6, (portCount(model, 'profibus') ? 208 : 170) + i * 16, wide ? `X5 P${i + 1}` : '', {
          size: 2.3,
          color: INK,
        }),
    ) +
    each(modules, (i) => {
      const y = 236 + i * 20
      return (
        cover(4, y, w - 8, 17, '#525A60') +
        (param('redundant', false)
          ? each(2, (k) => disc(w / 2 - 6 + k * 12, y + 8, 3.4, { fill: '#0B0E10', stroke: '#6FB7E8', sw: 0.8 }))
          : screw(8, y + 8.5, 1.5) + screw(w - 8, y + 8.5, 1.5)) +
        label(w / 2, y + 15.4, `IF${i + 1}`, { size: 2.1, anchor: 'middle', color: INK })
      )
    }) +
    (modules ? '' : cover(4, 214, w - 8, 56, '#5C646A'))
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
    box(6, 34, 34, 8, { fill: LIGHT, r: 0.6 }) +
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
