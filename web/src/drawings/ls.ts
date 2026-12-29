import {
  box,
  cardSlot,
  cover,
  disc,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  type LED,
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

/** Channel lamps with their hexadecimal numbers above. */
const channels = (
  x: number,
  y: number,
  count: number,
  side: 'in' | 'out',
  o: { perRow: number; pitch: number; row?: number; color?: string; off?: string },
) =>
  each(count, (i) => {
    const cx = x + (i % o.perRow) * o.pitch
    const cy = y + Math.floor(i / o.perRow) * (o.row ?? 4)
    const number = (i % 16).toString(16).toUpperCase()
    return (
      label(cx, cy - 1.1, number, { size: 1.5, color: o.color ?? INK, anchor: 'middle' }) +
      led(cx, cy, false, 'green', { r: Math.min(0.7, o.pitch * 0.3), off: o.off, io: [side, i] })
    )
  })

/** Round six pole socket of the programming cable. */
const miniDin = (cx: number, cy: number, r: number) =>
  disc(cx, cy, r, { fill: '#8E979D', stroke: '#000000', sw: 0.25 }) +
  disc(cx, cy, r * 0.84, { fill: '#14181B' }) +
  box(cx - r * 0.2, cy + r * 0.12, r * 0.4, r * 0.4, { fill: '#3A4247' }) +
  each(6, (i) => {
    const a = ((i < 3 ? 160 + i * 50 : -70 + (i - 3) * 45) * Math.PI) / 180
    return disc(cx + Math.cos(a) * r * 0.54, cy + Math.sin(a) * r * 0.5, r * 0.09, { fill: '#D9C27A' })
  })

/** Upright box header for a flat cable: two rows of pins and the key slot at the side. */
const milHeader = (x: number, y: number, w: number, h: number, pins: number) => {
  const step = (h - 7) / (pins / 2)
  return (
    box(x, y, w, h, { fill: '#17191B', r: 0.6, stroke: '#000000', sw: 0.25 }) +
    box(x + 0.4, y + 0.4, w - 0.8, 2, { fill: '#565D62', r: 0.4 }) +
    box(x + 0.4, y + h - 2.4, w - 0.8, 2, { fill: '#565D62', r: 0.4 }) +
    box(x + 1.4, y + 3, w - 2.8, h - 6, { fill: '#050607', stroke: '#454C51', sw: 0.3 }) +
    box(x + 0.3, y + h / 2 - 2, 1.4, 4, { fill: '#050607' }) +
    each(pins, (i) =>
      box(x + w / 2 + (i % 2 ? 0.8 : -1.5), y + 3.5 + (Math.floor(i / 2) + 0.5) * step - 0.35, 0.7, 0.7, {
        fill: '#D9C27A',
      }),
    )
  )
}

/** Upright pluggable terminal with one wire opening per pole and a release latch beside it. */
const plugColumn = (
  x: number,
  y: number,
  w: number,
  h: number,
  poles: number,
  o: { fill?: string; latch?: string } = {},
) => {
  const { fill = GREEN, latch = ORANGE } = o
  const step = (h - 1.6) / poles
  return (
    box(x + 0.4, y + 0.5, w, h, { fill: '#000000', r: 0.6, opacity: 0.25 }) +
    box(x, y, w, h, { fill, r: 0.6, stroke: '#0B0F12', sw: 0.25 }) +
    box(x + 0.4, y + 0.4, 0.8, h - 0.8, { fill: '#FFFFFF', opacity: 0.2 }) +
    each(poles, (i) => {
      const cy = y + 0.8 + i * step
      return (
        box(x + w * 0.14, cy + step * 0.2, w * 0.28, step * 0.6, { fill: latch, r: 0.3, stroke: '#000000', sw: 0.12 }) +
        box(x + w * 0.52, cy + step * 0.16, w * 0.34, step * 0.68, { fill: '#0C0F10', r: 0.3 }) +
        (i ? line(x + 0.8, cy, x + w - 0.8, cy, '#000000', 0.2, 0.3) : '')
      )
    })
  )
}

/** Compact K120S and GM7U. Crowded terminal strips have two staggered rows of screws. */
function blockUnit(s: Scene, series: string) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const strip = (y: number, need: number) => {
    const area = w - 15
    const single = Math.floor(area / 6.9)
    const staggered = need > single
    const count = Math.max(need, single)
    const pitch = area / count
    return (
      recess(6, y, w - 12, 11.6, '#121517') +
      each(count, (i) =>
        screw(7.5 + (i + 0.5) * pitch, staggered ? y + (i % 2 ? 8.5 : 3.6) : y + 5.9, staggered ? 1.75 : 2.3, 40),
      ) +
      (staggered
        ? line(7, y + 6, w - 7, y + 6, '#59646B', 0.25)
        : each(count - 1, (i) => line(7.5 + (i + 1) * pitch, y + 1, 7.5 + (i + 1) * pitch, y + 10.8, '#59646B', 0.35)))
    )
  }
  const perRow = w > 150 ? 16 : 8
  const pitch = Math.min(6, (w * 0.375) / perRow)
  const x = w * 0.5
  const outY = 47
  return (
    housing(0, 0, w, h, SLATE) +
    each(4, (i) => disc(i % 2 ? w - 3 : 3, i < 2 ? 4 : h - 4, 1.5, { fill: '#0E1315', stroke: '#6B7C86', sw: 0.3 })) +
    strip(1.8, di + Math.ceil(di / 12) + 3) +
    strip(h - 13.4, dq + Math.ceil(dq / 4) + 2) +
    cover(1.6, 15.6, w - 3.2, h - 31.2, '#3A515C', 1.2) +
    label(5.5, 23.5, series, {
      size: Math.min(4.6, (w * 0.355 - 9) / (series.length * 0.68)),
      color: '#86CBE6',
      weight: 700,
    }) +
    label(5.5, 28.4, model.name, { size: 3, color: WHITE, weight: 600, max: w * 0.27 }) +
    each(3, (i) =>
      label(5.5, 32.4 + i * 2.6, ['PROGRAMMABLE', 'LOGIC', 'CONTROLLER'][i]!, {
        size: 1.8,
        color: '#C2D0D7',
        spacing: 0.15,
      }),
    ) +
    cover(5, 42, w * 0.27, h - 61, '#334852') +
    openMark(7, 46.4, '#C2D0D7', 2) +
    label(7, h - 21, 'RS-232C', { size: 1.8, color: '#C2D0D7' }) +
    threeLamps(lamps)
      .map(([name, lit, color], i) => {
        const cy = 25 + i * 9
        return (
          box(w * 0.355 - 2.7, cy - 1.8, 5.4, 3.6, { fill: '#11181B', r: 1.8, stroke: '#7D8E97', sw: 0.25 }) +
          led(w * 0.355, cy, lit, color, { w: 3.4, h: 1.7 }) +
          label(w * 0.355, cy + 4.2, name, { size: 2, color: WHITE, anchor: 'middle' })
        )
      })
      .join('') +
    box(w * 0.425, 18.6, w * 0.44, h - 43, { fill: '#2B3C45', r: 1 }) +
    label(x - 2.2, 26.6, 'IN', { size: 1.9, color: '#86CBE6', anchor: 'end', weight: 700 }) +
    channels(x, 26.6, di, 'in', { perRow, pitch, row: 5.6, color: WHITE, off: '#7B878E' }) +
    label(x - 2.2, outY, 'OUT', { size: 1.9, color: '#86CBE6', anchor: 'end', weight: 700 }) +
    channels(x, outY, dq, 'out', { perRow, pitch, row: 5.6, color: WHITE, off: '#7B878E' }) +
    label(w * 0.86, h - 18.4, 'LS', { size: 4, color: WHITE, weight: 700, anchor: 'end' }) +
    cover(w * 0.885, 21, w * 0.085, h - 42, '#334852') +
    vents(w * 0.885 + 1.4, 25, w * 0.085 - 2.8, h - 50, 9)
  )
}

/** Blue rack module of K200S, K300S, GM6 and GM4 with the family name written upwards. */
function rackCpu(s: Scene, o: { word: string; band: number; doorAt: number }) {
  const { w, h } = s
  const size = Math.min(w * 0.3, (h * (o.doorAt - o.band) * 0.82) / (o.word.length * 0.66))
  const middle = (h * (o.doorAt + o.band)) / 2
  return (
    housing(0, 0, w, h, BLUE, 1.2) +
    box(0.4, 0.4, w - 0.8, h * o.band, { fill: BAND, r: 1 }) +
    box(0.4, h * o.band - 1, w - 0.8, 1.4, { fill: BAND }) +
    box(0.9, h * o.band + 0.6, 1, h * (1 - o.band) - 3, { fill: '#FFFFFF', opacity: 0.18 }) +
    label(w * 0.42 + size * 0.24, middle, o.word, {
      size,
      color: WHITE,
      weight: 700,
      anchor: 'middle',
      rotate: -90,
      max: h * (o.doorAt - o.band) * 0.86,
    }) +
    seam(0.6, h * o.doorAt, w - 0.6, h * o.doorAt)
  )
}

const masterK: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (param<string>('body', 'block') === 'block') return blockUnit(s, 'MASTER-K120S')
  return (
    rackCpu(s, { word: 'MASTER-K', band: 0.17, doorAt: 0.8 }) +
    label(3, 5.4, model.name.replace(' CPU', ''), { size: 3.8, color: WHITE, weight: 700, max: w - 6 }) +
    ledColumn(5, 9, (h * 0.17 - 10) / 2.6, [lamp('RUN', lamps), lamp('STOP', lamps, 'red'), lamp('ERR', lamps)], {
      size: 2.1,
      w: 2.6,
      h: 1.4,
      color: WHITE,
    }) +
    slider(w - 7, h * 0.23, 3.6, h * 0.1, lamps.run ? 0 : 1) +
    label(w - 5.2, h * 0.23 - 1, 'RUN', { size: 1.8, color: WHITE, anchor: 'middle' }) +
    label(w - 5.2, h * 0.33 + 2.4, 'STOP', { size: 1.8, color: WHITE, anchor: 'middle' }) +
    box(w - 9, h * 0.8 + 2.4, 6, 2.2, { fill: '#0F5F7D', r: 0.6 }) +
    label(3.4, h - 4.4, 'RS-232C', { size: 2.2, color: WHITE })
  )
}

const glofa: Template = (s) => {
  const { w, h, model, lamps, param } = s
  if (param<string>('body', 'block') === 'block') return blockUnit(s, 'GLOFA GM7U')
  const band = h * 0.25
  const key = { x: w * 0.5, y: band - 8.4, r: 4.2 }
  return (
    rackCpu(s, { word: 'GLOFA', band: 0.25, doorAt: 0.88 }) +
    label(3, 5.2, model.name.replace(' CPU', ''), { size: 3.4, color: WHITE, weight: 700, max: w - 6 }) +
    [lamp('RUN', lamps), lamp('STOP', lamps, 'red'), lamp('ERR', lamps)]
      .map(([name, lit, color], i) => {
        const x = 4.6 + (i * (w - 5)) / 3
        return led(x, 8.4, lit, color, { r: 0.85 }) + label(x + 1.5, 9.1, name, { size: 1.8, color: WHITE })
      })
      .join('') +
    disc(key.x, key.y, key.r + 0.7, { fill: '#8E979D' }) +
    disc(key.x, key.y, key.r, { fill: '#C6CCCF', stroke: '#000000', sw: 0.2 }) +
    group(
      key.x,
      key.y,
      box(-0.6, -2.6, 1.2, 5.2, { fill: '#15191B', r: 0.4 }) + disc(0, -1, 1.1, { fill: '#15191B' }),
      lamps.run ? -45 : 45,
    ) +
    label(key.x - 5.8, key.y - 2.6, 'RUN', { size: 1.7, color: WHITE, anchor: 'end' }) +
    label(key.x + 5.8, key.y - 2.6, 'STOP', { size: 1.7, color: WHITE }) +
    label(key.x, key.y + 6.8, 'PAU/REM', { size: 1.6, color: WHITE, anchor: 'middle' }) +
    openMark(3, h - 5, WHITE, 2.4)
  )
}

const xbmS: Template = ({ w, h, model, lamps, param }) => {
  const conn = param('conn', 1)
  const relay = /-DR/.test(model.name)
  const half = h * 0.48
  const low = h * 0.54
  const lowH = h * 0.43
  return (
    railClip(w / 2 - 4, h - 0.8) +
    housing(0, 0, w, h, '#3A3C40', 1.2) +
    box(0.5, 0.5, w - 1, half, { fill: '#CDCFDD', r: 0.9 }) +
    box(0.5, half - 0.8, w - 1, 0.8, { fill: '#000000', opacity: 0.18 }) +
    redTag(2.6, 1.8, 10, 4.4) +
    label(2.6, 10.2, model.name, { size: 2.6, weight: 700, color: INK, max: 18 }) +
    ledColumn(w - 4.4, 13, 4.4, threeLamps(lamps), { size: 2, r: 0.9, side: 'left', color: INK }) +
    miniDin(w * 0.36, h * 0.35, 5.5) +
    label(w * 0.36, h * 0.35 + 8.4, 'RS-232C', { size: 1.8, color: INK, anchor: 'middle' }) +
    slider(w - 6.4, h * 0.32, 3.4, 8.4, lamps.run ? 0 : 1) +
    label(w - 4.7, h * 0.32 - 1, 'RUN', { size: 1.7, color: INK, anchor: 'middle' }) +
    label(w - 4.7, h * 0.32 + 10.6, 'STOP', { size: 1.7, color: INK, anchor: 'middle' }) +
    (relay
      ? each(2, (i) => plugColumn(2.6 + i * 13, low, 11.8, lowH, i ? 9 : 10, { fill: '#1B1E20', latch: '#AEB6BB' }))
      : conn > 1
        ? each(2, (i) => milHeader(w * (i ? 0.53 : 0.07), low, w * 0.4, lowH, 20))
        : milHeader(w * 0.3, low, w * 0.4, lowH, 20))
  )
}

const xbmH: Template = ({ w, h, model, lamps, param }) => {
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const right = w * 0.54
  const rw = w * 0.42
  return (
    railClip(w / 2 - 4, h - 0.8) +
    housing(0, 0, w, h, '#5F6672', 1.2) +
    box(0.4, 0.4, w - 0.8, h * 0.18, { fill: '#16181A', r: 0.9 }) +
    redTag(2.2, 1.8, 8.4, 3.6) +
    ledColumn(3.6, 8.2, 3, threeLamps(lamps), { size: 1.8, r: 0.75, color: WHITE }) +
    label(w - 2, 4.6, model.name, { size: 2.5, color: WHITE, weight: 600, anchor: 'end', max: 25 }) +
    // Four rows of eight: inputs first, then outputs.
    each(4, (r) =>
      each(8, (c) => {
        const channel = (r % 2) * 8 + c
        return channel < (r < 2 ? di : dq)
          ? led(w - 21 + c * 2.6, 6.8 + r * 2.7, false, 'green', {
              r: 0.6,
              off: '#4F585E',
              io: [r < 2 ? 'in' : 'out', channel],
            })
          : ''
      }),
    ) +
    label(w - 22.6, 8.4, 'I', { size: 1.8, color: WHITE, anchor: 'end' }) +
    label(w - 22.6, 13.8, 'Q', { size: 1.8, color: WHITE, anchor: 'end' }) +
    cover(1.4, h * 0.2, w * 0.49, h * 0.2, '#6C7380') +
    label(3.2, h * 0.2 + 5.6, 'LS', { size: 3.4, color: WHITE, weight: 700 }) +
    openMark(11, h * 0.2 + 5.3, WHITE, 1.9) +
    label(3.2, h * 0.2 + 11, 'MODE S/W', { size: 1.7, color: WHITE }) +
    label(3.2, h * 0.2 + 14.4, 'USB', { size: 1.7, color: WHITE }) +
    rj45(4.6, h * 0.45, { link: lamps.link }) +
    plugColumn(5.6, h * 0.65, 9.6, h * 0.31, 5) +
    each(5, (i) =>
      label(16.4, h * 0.65 + 4.2 + i * 5.25, ['TX', 'RX', 'SG', '+', '-'][i]!, { size: 1.9, color: WHITE }),
    ) +
    (param<string>('conn', 'mil') === 'mil'
      ? milHeader(right + 3, h * 0.21, 12.5, h * 0.76, 40)
      : each(2, (i) => plugColumn(right + 0.6 + (i * rw) / 2, h * 0.21, rw / 2 - 1, h * 0.76, i ? 9 : 10)))
  )
}

const xbm: Template = (s) => (s.param<string>('gen', 's') === 's' ? xbmS(s) : xbmH(s))

/** Compact XBC and XEC of the E, SU and H types: closed terminal covers and a darker band between them. */
function xgbBlock(s: Scene) {
  const { w, h, model, lamps } = s
  const di = model.digital_inputs ?? 8
  const dq = model.digital_outputs ?? 6
  const flap = h * 0.28
  const usbPort = portCount(model, 'usb_mini') > 0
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
    label(4, h - band - 4.4, usbPort ? 'USB · RS-232C' : 'RS-232C', { size: 1.8, color: INK, max: w * 0.2 }) +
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

/** Compact U type: pale plain front on the left, dark connector side on the right. */
function xgbUltimate(s: Scene) {
  const { w, h, model, lamps } = s
  const split = w * 0.35
  const di = model.digital_inputs ?? 16
  const dq = model.digital_outputs ?? 16
  const eth = portCount(model, 'ethernet')
  return (
    railClip(w * 0.2, h - 0.8) +
    railClip(w * 0.75, h - 0.8) +
    housing(0, 0, w, h, '#5A5D61', 1.5) +
    box(0.4, 0.4, split, h - 0.8, { fill: '#D2D3D1', r: 1.2 }) +
    each(Math.floor((h - 34) / 2.6), (i) => line(4, 22 + i * 2.6, split - 3, 22 + i * 2.6, '#8F9391', 0.3, 0.5)) +
    box(split - 0.6, 0.4, 1, h - 0.8, { fill: '#000000', opacity: 0.35 }) +
    redTag(4, 4, 13, 5.6) +
    label(4, 16.4, model.name, { size: 4, weight: 700, color: INK, max: split - 8 }) +
    label(split - 4, h - 4, 'LS', { size: 5, weight: 700, color: INK, anchor: 'end' }) +
    box(split + 0.6, 0.6, w - split - 1.2, h * 0.14, { fill: '#141618', r: 0.8 }) +
    threeLamps(lamps)
      .map(([name, lit, color], i) => {
        const x = split + 5 + i * 11
        return led(x, 5, lit, color, { r: 1 }) + label(x, 10, name, { size: 2, color: WHITE, anchor: 'middle' })
      })
      .join('') +
    label(w * 0.61, 5.6, 'IN', { size: 1.9, color: WHITE, anchor: 'end' }) +
    channels(w * 0.62, 5.2, di, 'in', { perRow: 16, pitch: 4, color: WHITE, off: '#4F585E' }) +
    label(w * 0.61, 11, 'OUT', { size: 1.9, color: WHITE, anchor: 'end' }) +
    channels(w * 0.62, 10.6, dq, 'out', { perRow: 16, pitch: 4, color: WHITE, off: '#4F585E' }) +
    cover(w * 0.39, h * 0.17, w * 0.23, h * 0.33, '#696D72') +
    openMark(w * 0.39 + 2.4, h * 0.17 + 5.4, WHITE, 2.4) +
    label(w * 0.39 + 2.4, h * 0.5 - 8, 'MODE S/W', { size: 2, color: WHITE }) +
    label(w * 0.39 + 2.4, h * 0.5 - 4, 'USB', { size: 2, color: WHITE }) +
    each(
      eth,
      (i) =>
        rj45(w * 0.45, h * (0.54 + i * 0.22), { link: lamps.link, w: 15.5, h: 13.6 }) +
        label(w * 0.45 - 1.4, h * (0.54 + i * 0.22) + 8, `P${i + 1}`, { size: 2.3, color: WHITE, anchor: 'end' }),
    ) +
    each(2, (i) => {
      const x = w * (0.7 + i * 0.145)
      return (
        label(x + 11, h * 0.2 + 0.4, i ? 'OUT' : 'IN', { size: 2.1, color: WHITE, anchor: 'middle' }) +
        plugColumn(x, h * 0.22, 22, h * 0.75, i ? 20 : 18)
      )
    })
  )
}

const xgb: Template = (s) => (s.param<string>('body', 'h') === 'u' ? xgbUltimate(s) : xgbBlock(s))

/** The pale XGT module shared by XGK, XGI and XGR: release tab on top and a door below. */
function xgtModule(s: Scene, doorAt: number) {
  const { w, h } = s
  return (
    housing(0, 0, w, h, PALE, 1.2) +
    box(w / 2 - 4, 0, 8, 1.6, { fill: '#8C908E', r: 0.4, stroke: '#000000', sw: 0.15 }) +
    box(0.7, 2, 0.7, h - 5, { fill: '#FFFFFF', opacity: 0.45 }) +
    seam(0.6, doorAt, w - 0.6, doorAt)
  )
}

const xgk: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const door = h * 0.47
  const rows: Row[] = [runStop(lamps), ...['REM', 'ERR', 'PS', 'BAT', 'CHK'].map((x) => lamp(x, lamps))]
  return (
    xgtModule(s, door - 0.6) +
    label(2.4, 6.2, param('label', model.name), { size: 2.7, color: '#101416', weight: 700, max: w * 0.69 }) +
    box(w * 0.78, h * 0.03, w * 0.21, h * 0.4, { fill: '#2A2C2F', r: 0.8 }) +
    rows
      .map(([name, lit, color], i) => {
        const y = 11.4 + i * 5.6
        return (
          led(w * 0.88, y, lit, color, { w: 2.8, h: 1.7, off: '#6B7074' }) +
          label(w * 0.75, y + 0.75, name, { size: 2, color: INK, anchor: 'end' })
        )
      })
      .join('') +
    each(6, (i) => line(2.4, 14.4 + i * 5.6, w * 0.74, 14.4 + i * 5.6, '#7E8381', 0.2, 0.55)) +
    cover(1.2, door + 0.6, w - 2.4, h - door - 2.6, '#D4D6D3', 1) +
    box(3, door + 3, w - 6, h - door - 14, { fill: '#C3C6C2', r: 0.8, opacity: 0.8 }) +
    box(3, door + 3, w - 6, 0.4, { fill: '#000000', opacity: 0.18 }) +
    box(w - 9.4, h - 8.4, 6.2, 3.6, { fill: '#8C908E', r: 0.8 }) +
    box(w - 9.4, h - 8.4, 6.2, 0.9, { fill: '#000000', r: 0.4, opacity: 0.35 })
  )
}

/** One digit of a seven segment display; only the middle bar lights, because its text is not read. */
const digit = (x: number, y: number, w: number, h: number, lit: boolean) =>
  path(`M${f(x)} ${f(y)}h${f(w)}v${f(h)}h${f(-w)}Z`, { stroke: '#3A1C1E', sw: 0.8 }) +
  line(x + 0.5, y + h / 2, x + w - 0.5, y + h / 2, lit ? '#FF4A3E' : '#3A1C1E', 0.9)

const xgr: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const rows: Row[] = [runStop(lamps), ...['REM', 'ERR', 'RED', 'MASTER'].map((x) => lamp(x, lamps))]
  const fiber = param<string>('media', 'copper') === 'fiber'
  const count = portCount(model, 'ethernet', 'fiber') || 2
  return (
    xgtModule(s, h * 0.3) +
    line(w * 0.5, h * 0.3, w * 0.5, h - 1, '#000000', 0.3, 0.3) +
    label(3, 5, model.name, { size: 3, color: '#101416', weight: 700, max: w - 8 }) +
    box(3, 7, w - 6, h * 0.21, { fill: '#17191B', r: 1 }) +
    box(5, 9.4, 22, 11.4, { fill: '#0A0B0C', r: 0.5, stroke: '#3C4246', sw: 0.3 }) +
    each(4, (i) => digit(6.7 + i * 5, 11.2, 3.4, 7.6, lamps.power)) +
    ledColumn(31, 9.6, 3.7, rows, { size: 1.9, w: 2.4, h: 1.4, color: WHITE, off: '#5C6469' }) +
    cover(2.4, h * 0.32, w * 0.45, h * 0.28, '#D4D6D3') +
    slider(5, h * 0.36, 3.4, 9, lamps.run ? 0 : 1) +
    label(9.6, h * 0.36 + 2.6, 'RUN', { size: 1.8, color: INK }) +
    label(9.6, h * 0.36 + 8.4, 'STOP', { size: 1.8, color: INK }) +
    group(16.4, h * 0.35, usb(0, 0, 'mini', true)) +
    label(18.4, h * 0.35 + 10.4, 'USB', { size: 1.8, color: INK, anchor: 'middle' }) +
    label(5, h * 0.32 + 24, 'RST/D.CLR', { size: 1.8, color: INK }) +
    disc(20.6, h * 0.32 + 23.4, 1.3, { fill: '#565D60', stroke: '#000000', sw: 0.2 }) +
    dsub(8, h * 0.645, 9, { vertical: true, length: 29 }) +
    label(w * 0.25, h - 2.6, 'RS-232C', { size: 1.9, color: INK, anchor: 'middle' }) +
    each(count, (i) => {
      const y = h * (0.42 + i * 0.27)
      const x = w * 0.75 - 8
      return (
        label(w * 0.75, y - 2, `P${i + 1}`, { size: 2.4, color: INK, anchor: 'middle', weight: 600 }) +
        (fiber
          ? box(x, y, 16, 14, { fill: '#3B6FB0', r: 0.7, stroke: '#0B0F12', sw: 0.25 }) +
            each(
              2,
              (k) =>
                box(x + 1.5 + k * 7, y + 2, 6, 9, { fill: '#15191C', r: 0.4 }) +
                disc(x + 4.5 + k * 7, y + 6.8, 1.6, { fill: '#D9DDE0', stroke: '#5E676C', sw: 0.4 }) +
                label(x + 4.5 + k * 7, y + 13.2, k ? 'RX' : 'TX', { size: 1.6, color: WHITE, anchor: 'middle' }),
            )
          : rj45(x, y, { w: 16, h: 14 })) +
        // Ports to the expansion bases: their state is not read, so they stay dark.
        led(w - 3.4, y + 3, false, 'green', { r: 0.8 }) +
        led(w - 3.4, y + 7, false, 'yellow', { r: 0.8 })
      )
    })
  )
}

const xmc: Template = ({ w, h, model, lamps, param }) => {
  const split = w * 0.4
  const mid = split + 2
  const serial = param<string>('variant', 'a') === 'c'
  const rows: Row[] = [
    lamp('POWER', lamps),
    runStop(lamps),
    lamp('ERR', lamps),
    lamp('SD STATE', lamps),
    lamp('SD RD/WR', lamps),
  ]
  const nets = model.ports.filter((p) => p.kind === 'ethernet')
  const blocks: [string, number][] = [
    ['ENC', 12],
    ['IN', 10],
    ['OUT', 18],
    [serial ? 'COM' : 'ANALOG', serial ? 8 : 10],
  ]
  const bx = split + w * 0.165
  const bw = (w - bx - 3) / blocks.length
  return (
    railClip(w * 0.2, h - 0.8) +
    railClip(w * 0.7, h - 0.8) +
    housing(0, 0, w, h, '#4C5056', 1.6) +
    cover(2, 2, split - 4, h - 4, '#565B62', 1.4) +
    label(6.5, 12, model.name, { size: 5.6, color: WHITE, weight: 700, max: split - 14 }) +
    label(6.5, 17.6, 'Motion Controller', { size: 2.8, color: '#C5CBD0' }) +
    line(6.5, 21, split - 7, 21, '#9BA3A9', 0.3) +
    vents(6.5, 28, split - 13, 24, 8) +
    group(6.5, h - 21, box(0, 0, 33, 15, { fill: '#2A2E32', r: 0.8 })) +
    each(3, (i) =>
      group(
        8.5 + i * 10,
        h - 19,
        box(0, 0, 9, 11, { fill: '#14171A', r: 0.5, stroke: '#000000', sw: 0.2 }) +
          screw(4.5, 3.6, 2.1) +
          box(2.4, 7, 4.2, 2.8, { fill: '#050607', r: 0.3 }),
      ),
    ) +
    label(8.5, h - 22.6, 'AC 100-240V', { size: 2.2, color: WHITE }) +
    label(split - 7, h - 8, 'LS', { size: 5, color: WHITE, weight: 700, anchor: 'end' }) +
    recess(mid - 1, 3, w * 0.145, h - 6, '#33373C') +
    ledColumn(mid + 2, 7, 3.7, rows, { size: 2, w: 2.6, h: 1.5, color: WHITE }) +
    disc(mid + 3, 28.6, 1.5, { fill: '#B9C0C5', stroke: '#000000', sw: 0.2 }) +
    label(mid + 3, 32.6, 'SD', { size: 1.8, color: WHITE, anchor: 'middle' }) +
    slider(mid + 8, 27, 13, 3.2, lamps.run ? 0 : 0.5) +
    label(mid + 14.5, 32.6, 'RUN STOP RST', { size: 1.7, color: WHITE, anchor: 'middle', max: 14 }) +
    usb(mid + 0.8, 35.4, 'mini') +
    cardSlot(mid + 10.6, 36.2, { w: 13, h: 2.4 }) +
    nets
      .map((p, i) => {
        const y = 45 + i * 18.4
        // The state of the EtherCAT side is not read.
        const link = lamps.link && p.label !== 'EtherCAT'
        return (
          label(mid + 1, y - 1.4, p.label || 'Ethernet', { size: 2.1, color: WHITE }) +
          rj45(mid + 1, y, { w: 15.4, h: 13, link }) +
          led(mid + 19, y + 2.6, link, 'green', { r: 0.8 }) +
          label(mid + 19, y + 5.4, 'RUN', { size: 1.6, color: WHITE, anchor: 'middle' }) +
          led(mid + 19, y + 8.6, false, 'yellow', { r: 0.8 }) +
          label(mid + 19, y + 11.4, 'ACT', { size: 1.6, color: WHITE, anchor: 'middle' })
        )
      })
      .join('') +
    blocks
      .map(([name, poles], i) => {
        const x = bx + i * bw
        return (
          label(x + (bw - 2.5) / 2, 7.4, name, {
            size: 2.4,
            color: WHITE,
            anchor: 'middle',
            weight: 600,
            max: bw - 3,
          }) + plugColumn(x, 9.4, bw - 2.5, h - 14, poles, { fill: '#1B1E21', latch: '#C4CACE' })
        )
      })
      .join('')
  )
}

interface Area {
  x: number
  y: number
  w: number
  h: number
}

/** Visible picture in its true size; `cy` is the height of its middle as a share of the front. */
function picture({ w, h, model }: Scene, cy = 0.5): Area {
  const inches = model.screen?.inches ?? 7
  const wide = [4.3, 7, 10.2].includes(inches)
  const px = model.screen
  const ratio = wide ? 16 / 9 : px?.px_width && px.px_height ? px.px_width / px.px_height : 4 / 3
  const ph = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.9) / (ph * ratio), (h * 0.82) / ph)
  const a = { w: ph * ratio * k, h: ph * k }
  return { x: (w - a.w) / 2, y: h * cy - a.h / 2, ...a }
}

/** Dark surround and picture; `rim` is the part of the glass that shows around the picture. */
const glass = (a: Area, rim: number, lit: boolean, fill = '#0F1214') =>
  recess(a.x - rim, a.y - rim, a.w + 2 * rim, a.h + 2 * rim, fill, 1) + screen(a.x, a.y, a.w, a.h, lit)

/** One two-colour lamp: green while the panel works, red with a fault. */
const panelLamp = (x: number, y: number, r: number, lamps: Lamps) =>
  led(x, y, lamps.power, lamps.error ? 'red' : 'green', { r })

const roundKey = (cx: number, cy: number, r: number, fill: string, text: string, color: string) =>
  disc(cx + 0.2, cy + 0.5, r, { fill: '#000000', opacity: 0.3 }) +
  disc(cx, cy, r, { fill, stroke: '#2A3034', sw: 0.3 }) +
  disc(cx, cy - r * 0.12, r * 0.76, { fill: '#FFFFFF', opacity: 0.14 }) +
  label(cx, cy + 0.9, text, { size: 2.5, color, anchor: 'middle', weight: 700, max: r * 1.7 })

/** Small text panel XP10 with its keys. */
const xpKeys: Template = (s) => {
  const { w, h, lamps } = s
  const inches = s.model.screen?.inches ?? 3.7
  const lw = (inches * 25.4 * 3) / Math.hypot(3, 1)
  const lh = lw / 3
  const x = (w - lw) / 2
  const y = h * 0.42 - lh / 2
  const lit = lamps.power
  const bottom: [string, string, string][] = [
    ['ESC', RED, WHITE],
    ['ALM', '#59626A', WHITE],
    ['▲', '#59626A', WHITE],
    ['▼', '#59626A', WHITE],
    ['◀', '#59626A', WHITE],
    ['▶', '#59626A', WHITE],
    ['SET', '#59626A', WHITE],
    ['ENT', '#2F8F4C', WHITE],
  ]
  const step = (w - 16) / bottom.length
  return (
    housing(0, 0, w, h, '#B4BAC1', 4) +
    box(2, 2, w - 4, h - 4, { stroke: '#737B83', sw: 0.35, r: 2.6 }) +
    label(8, 10, 'XGT', { size: 4.4, color: '#2B3137', weight: 700 }) +
    label(w - 8, 10, 'LS', { size: 4, color: '#2B3137', weight: 700, anchor: 'end' }) +
    recess(x - 4, y - 4, lw + 8, lh + 8, '#23282C', 1.4) +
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
    each(4, (i) => roundKey(i < 2 ? 12 : w - 12, h * (i % 2 ? 0.55 : 0.29), 5, '#59626A', `F${i + 1}`, WHITE)) +
    bottom.map(([text, fill, color], i) => roundKey(8 + (i + 0.5) * step, h * 0.84, 5, fill, text, color)).join('') +
    panelLamp(w / 2, 8.4, 1, lamps)
  )
}

const xp: Template = (s) => {
  if (s.param('keys', false)) return xpKeys(s)
  const { w, h, model, lamps } = s
  const a = picture(s, 0.48)
  const rim = Math.min(5, a.x * 0.3, a.y * 0.4)
  const edge = Math.min(6, w * 0.022)
  const above = a.y - rim - 1.2 - edge
  const nameSize = Math.min(5.4, h * 0.03, above * 0.5)
  return (
    housing(0, 0, w, h, '#B9C0C9', 4) +
    box(edge, edge, w - 2 * edge, h - 2 * edge, { fill: '#C6CCD4', r: 3, stroke: '#8D96A0', sw: 0.4 }) +
    box(a.x - rim - 1.2, a.y - rim - 1.2, a.w + 2 * rim + 2.4, a.h + 2 * rim + 2.4, { fill: '#4A525A', r: 1.6 }) +
    glass(a, rim, lamps.power, '#1A1E22') +
    label(a.x - rim, edge + above / 2 + nameSize * 0.36, model.name.split('-')[0] ?? '', {
      size: nameSize,
      color: '#2E353C',
      weight: 700,
    }) +
    label(w / 2, h - (h - a.y - a.h - rim + edge) / 2 + h * 0.016, 'LS', {
      size: Math.min(7.6, h * 0.042),
      color: '#2E353C',
      weight: 700,
      anchor: 'middle',
    }) +
    panelLamp(w * 0.04 + edge * 0.6, h * 0.945, 1.3, lamps)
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
  const a = picture(s, 0.45)
  const edge = 3 + w * 0.006
  const large = (model.screen?.inches ?? 7) >= 7
  return (
    housing(0, 0, w, h, '#2C3440', 5) +
    box(edge, edge, w - 2 * edge, h - 2 * edge, { fill: '#0F1214', r: 2.6, stroke: '#566170', sw: 0.35 }) +
    box(a.x - 1, a.y - 1, a.w + 2, a.h + 2, { stroke: '#2B3138', sw: 0.4, r: 0.6 }) +
    screen(a.x, a.y, a.w, a.h, lamps.power) +
    label(w / 2, h * 0.92, 'LS', { size: h * 0.048, color: '#B8C0C8', weight: 700, anchor: 'middle' }) +
    (large ? rubberCap(w * 0.85, h * 0.85, w * 0.1, h * 0.075) : '') +
    panelLamp(w / 2, (edge + a.y) / 2, 1, lamps)
  )
}

const ixp: Template = (s) => {
  const { w, h, lamps, param } = s
  const second = param<number>('gen', 1) === 2
  const a = picture(s, 0.485)
  const rim = Math.min(5, a.x * 0.2)
  return (
    housing(0, 0, w, h, second ? '#22272E' : '#2C3440', 6) +
    (second
      ? box(1.6, 1.6, w - 3.2, h - 3.2, { stroke: '#6C7783', sw: 0.5, r: 4.8 })
      : box(4, 4, w - 8, h - 8, { fill: '#353E4B', r: 4, stroke: '#1A2028', sw: 0.5 })) +
    glass(a, rim, lamps.power, '#0B0D0F') +
    rubberCap(w * 0.945, h * 0.38, w * 0.036, h * 0.24) +
    (param('sensor', false)
      ? disc(w / 2, (a.y - rim) * 0.55, 3.4, { fill: '#15191E', stroke: '#5E6874', sw: 0.4 }) +
        disc(w / 2, (a.y - rim) * 0.55, 2, { fill: '#2D1A22' })
      : '') +
    label(w / 2, h - (h - a.y - a.h - rim) * 0.36, 'LS', {
      size: Math.min(8, h * 0.034),
      color: '#C5CCD3',
      weight: 700,
      anchor: 'middle',
    }) +
    panelLamp(w * 0.955, h * 0.055, 1.3, lamps)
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
