import {
  box,
  cardSlot,
  cover,
  dsub,
  each,
  group,
  housing,
  type Lamps,
  type LED,
  label,
  led,
  line,
  path,
  portCount,
  railClip,
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  statusLed,
  type Template,
  terminals,
  usb,
  vents,
} from './kit.ts'

const CHARCOAL = '#2C2E31'
const EDGE = '#17181A'
const ALUMINIUM = '#8D9296'
const GLASS = '#0E1012'
const IVORY = '#E4E5E3'
const TEXT = '#D8DADC'
const INK = '#2B2B2B'

interface Area {
  x: number
  y: number
  w: number
  h: number
}
type Row = [string, boolean, keyof typeof LED]

const f = (v: number) => Math.round(v * 100) / 100
const grow = (a: Area, d: number): Area => ({ x: a.x - d, y: a.y - d, w: a.w + 2 * d, h: a.h + 2 * d })
const field = (a: Area, fill: string, r = 1) => box(a.x, a.y, a.w, a.h, { fill, r })
const outline = (a: Area, stroke: string, sw = 0.4, r = 1) => box(a.x, a.y, a.w, a.h, { stroke, sw, r })

/** Visible picture in its true size. The wide panels are 16:9 even where their pixel count is not. */
function picture({ w, h, model }: Scene): Area {
  const inches = model.screen?.inches ?? 7
  const tall = !!model.screen?.px_width && model.screen.px_width / (model.screen.px_height ?? 1) === 1.6
  const ratio = tall ? 1.6 : [4.3, 7, 10, 10.1, 15.6, 21.5].includes(inches) ? 16 / 9 : 4 / 3
  const ph = (inches * 25.4) / Math.hypot(ratio, 1)
  const k = Math.min(1, (w * 0.92) / (ph * ratio), (h * 0.86) / ph)
  const a = { w: ph * ratio * k, h: ph * k }
  return { x: (w - a.w) / 2, y: (h - a.h) / 2, ...a }
}

const show = (s: Scene, a: Area) => screen(a.x, a.y, a.w, a.h, s.lamps.power)

/** The four slopes between an outer and an inner rectangle; light falls from above. */
function slopes(outer: Area, inner: Area) {
  const [l, t, r, b] = [outer.x, outer.y, outer.x + outer.w, outer.y + outer.h].map(f)
  const [il, it, ir, ib] = [inner.x, inner.y, inner.x + inner.w, inner.y + inner.h].map(f)
  const side = (d: string, fill: string, opacity: number) => path(`M${d}Z`, { fill, opacity })
  return (
    side(`${l} ${t}L${r} ${t}L${ir} ${it}L${il} ${it}`, '#000000', 0.34) +
    side(`${l} ${t}L${il} ${it}L${il} ${ib}L${l} ${b}`, '#000000', 0.2) +
    side(`${r} ${t}L${ir} ${it}L${ir} ${ib}L${r} ${b}`, '#FFFFFF', 0.08) +
    side(`${l} ${b}L${il} ${ib}L${ir} ${ib}L${r} ${b}`, '#FFFFFF', 0.2)
  )
}

/** Brand name as plain text in the middle of the strip below the picture. */
function brand({ w, h }: Scene, below: number, color: string) {
  const size = Math.min(4.6, h * 0.026, (h - below) * 0.4)
  return label(w / 2, (below + h) / 2 + size * 0.36, 'WEINTEK', {
    size,
    color,
    weight: 700,
    anchor: 'middle',
    spacing: size * 0.12,
  })
}

/** One lamp at the lower right: green in operation, orange with a fault. */
const panelLamp = ({ w, h, lamps }: Scene, y = h - 6) =>
  led(w - 10, y, lamps.power, lamps.error ? 'orange' : 'green', { r: 1, off: '#5E6266' })

/** One-piece plastic front with the touch glass set back a little. */
function framed(s: Scene, o: { frame: string; rim: number; step?: number; r?: number }) {
  const { w, h } = s
  const { frame, rim, step = 0, r = 4 } = o
  const a = picture(s)
  const g = grow(a, rim)
  return (
    housing(0, 0, w, h, frame, r) +
    outline({ x: 0.6, y: 0.6, w: w - 1.2, h: h - 1.2 }, EDGE, 1, r - 0.5) +
    (step
      ? outline({ x: step, y: step, w: w - 2 * step, h: h - 2 * step }, '#000000', 0.5, r - 1) +
        outline({ x: step + 0.5, y: step + 0.5, w: w - 2 * step - 1, h: h - 2 * step - 1 }, '#8A9096', 0.25, r - 1.4)
      : '') +
    outline(grow(g, 0.6), '#6A7076', 0.35, 1.6) +
    recess(g.x, g.y, g.w, g.h, '#111315', 1.2) +
    show(s, a) +
    brand(s, g.y + g.h, TEXT) +
    panelLamp(s, h - 6 - step * 0.6)
  )
}

/** Flush glass over the whole front; only a thin metal edge remains around it. */
function flush(s: Scene) {
  const { w, h } = s
  const a = picture(s)
  return (
    housing(0, 0, w, h, '#A9ADB1', 4) +
    box(2, 2, w - 4, h - 4, { fill: GLASS, r: 2.6, stroke: '#3A3D40', sw: 0.4 }) +
    path(`M${f(w * 0.62)} 2.4H${f(w * 0.8)}L${f(w * 0.62)} ${f(a.y)}H${f(w * 0.44)}Z`, {
      fill: '#FFFFFF',
      opacity: 0.035,
    }) +
    outline(grow(a, 0.8), '#23272A', 0.5, 0.6) +
    show(s, a) +
    brand(s, a.y + a.h, '#9CA2A7') +
    panelLamp(s, h - 9)
  )
}

/** Metal front: flat aluminium and a broad black band around the picture. */
function metal(s: Scene) {
  const { w, h } = s
  const a = picture(s)
  const g = grow(a, 6)
  return (
    housing(0, 0, w, h, ALUMINIUM, 3.4) +
    box(1.4, 1.4, w - 2.8, h - 2.8, { fill: '#9CA1A5', r: 2.6, stroke: '#C6CACD', sw: 0.4 }) +
    outline(grow(g, 0.9), '#3A3D40', 1, 1.8) +
    field(g, GLASS, 1.4) +
    show(s, a) +
    brand(s, g.y + g.h, INK) +
    panelLamp(s)
  )
}

const cmtX: Template = (s) => {
  const bezel = s.param<string>('bezel', 'framed')
  if (bezel === 'glass') return flush(s)
  return bezel === 'metal' ? metal(s) : framed(s, { frame: '#292B2E', rim: 4.4 })
}

const cmt: Template = (s) =>
  s.param<string>('bezel', 'framed') === 'metal' ? metal(s) : framed(s, { frame: '#3B3E42', rim: 3, step: 4.6 })
const ip: Template = (s) => framed(s, { frame: CHARCOAL, rim: 3, r: 5 })
const ie: Template = (s) => framed(s, { frame: '#313438', rim: 3, step: 2.6 })

/** Only the 15 inch XE has a metal case; the smaller ones are plastic. */
const xe: Template = (s) =>
  s.param<string>('bezel', 'metal') === 'metal' ? metal(s) : framed(s, { frame: '#313438', rim: 3, step: 2.6 })

/** Older metal front of the eMT series: a chamfer leads from the frame down to the glass. */
const emt: Template = (s) => {
  const { w, h } = s
  const a = picture(s)
  const g = grow(a, 3)
  const outer = grow(g, 4)
  return (
    housing(0, 0, w, h, '#7F858A', 4) +
    outline({ x: 1.6, y: 1.6, w: w - 3.2, h: h - 3.2 }, '#A9AEB2', 0.5, 3) +
    field(outer, '#6D7378', 0.6) +
    slopes(outer, g) +
    field(g, GLASS, 0.6) +
    show(s, a) +
    brand(s, outer.y + outer.h, '#F0F2F3') +
    panelLamp(s)
  )
}

/** i series: dark grey plastic, sloped inner edge and three named lamps at the lower right. */
const iSeries: Template = (s) => {
  const { w, h, lamps } = s
  const a = picture(s)
  const g = grow(a, 1.6)
  const outer = grow(g, 4)
  const rows: Row[] = [
    statusLed('PWR', lamps),
    // The processor lamp follows the answer on the network; orange is its usual colour.
    ['CPU', lamps.link, 'orange'],
    ['COM', false, 'orange'],
  ]
  const y = (outer.y + outer.h + h) / 2
  return (
    housing(0, 0, w, h, '#4B4E52', 5) +
    outline({ x: 2.4, y: 2.4, w: w - 4.8, h: h - 4.8 }, '#33363A', 0.5, 3.4) +
    field(outer, '#404347', 0.6) +
    slopes(outer, g) +
    field(g, GLASS, 0.6) +
    show(s, a) +
    brand(s, outer.y + outer.h, TEXT) +
    rows
      .map(([name, lit, color], i) => {
        const x = w - 30 + i * 9.6
        return (
          led(x, y - 1.4, lit, color, { r: 0.95, off: '#6B7074' }) +
          label(x, y + 3, name, { size: 2.2, color: TEXT, anchor: 'middle' })
        )
      })
      .join('')
  )
}

/** Lamps without names, because their names are not confirmed. */
const plainLamps = (x: number, y: number, pitch: number, lamps: Lamps) =>
  [lamps.power, lamps.run, lamps.error]
    .map((lit, i) => led(x + i * pitch, y, lit, i < 2 ? 'green' : 'orange', { r: 1, off: '#A6AAA8' }))
    .join('')

/** Nine pole D-sub port standing upright, with its name below. */
const serial = (x: number, y: number, length: number, name: string) =>
  dsub(x, y, 9, { vertical: true, length }) +
  label(x + (length / 31) * 6.25, y + length + 3.2, name, { size: 2.4, color: INK, anchor: 'middle' })

const ctrl: Template = ({ w, h, model, lamps }) => {
  const lans = model.ports.filter((p) => p.kind === 'ethernet')
  const portH = 13
  return (
    railClip(w / 2 - 4, -1.4) +
    railClip(w / 2 - 4, h - 0.8) +
    housing(0, 0, w, h, IVORY, 2) +
    box(0.6, 0.6, w * 0.95, 12, { fill: '#D3D5D3', r: 1.4 }) +
    seam(0.6, 12.6, w * 0.955, 12.6) +
    label(4, 6.4, model.name, { size: 3.4, color: INK, weight: 700, max: w - 10 }) +
    label(4, 10.4, 'WEINTEK', { size: 2, color: '#5B6063', weight: 700, spacing: 0.2 }) +
    plainLamps(6, 18.4, 5, lamps) +
    // Joint towards the first input and output module.
    line(w * 0.955, 1, w * 0.955, h - 1, '#8F9492', 0.4) +
    box(w * 0.96, h * 0.4, w * 0.036, h * 0.1, { fill: '#A5AAA8', r: 0.4, stroke: '#6B706E', sw: 0.2 }) +
    lans
      .map((p, i) => {
        const y = h * 0.265 + i * (portH + 6.4)
        return (
          label(5, y - 1.4, p.label, { size: 2.2, color: INK, max: 17 }) +
          rj45(5, y, { w: 16, h: portH, link: lamps.link })
        )
      })
      .join('') +
    serial(w * 0.57, h * 0.265, 34, 'COM1') +
    box(3.6, h * 0.63, w * 0.88, 0.3, { fill: '#8F9492' }) +
    label(5, h * 0.68, 'COM2 / COM3  RS-485', { size: 2.2, color: INK, max: w * 0.8 }) +
    terminals(5, h * 0.695, 6, { pitch: 5, height: 8, type: 'plug', color: '#3F8F55' }) +
    terminals(5, h * 0.83, 3, {
      pitch: 6.4,
      height: 9,
      color: '#23282C',
      names: ['+', '−', '⏚'],
      nameColor: INK,
    }) +
    label(27, h * 0.83 + 5.6, 'DC 24V', { size: 2.4, color: INK })
  )
}

/** HDMI socket with its slanted lower corners. */
const hdmi = (x: number, y: number) =>
  group(
    x,
    y,
    path('M0 0H15V3.6L13 6H2L0 3.6Z', { fill: '#B4BBC0', stroke: '#000000', sw: 0.3 }) +
      path('M1 1H14V3.2L12.5 5H2.5L1 3.2Z', { fill: '#0C0F11' }) +
      box(3, 2.2, 9, 1, { fill: '#DDE2E5' }),
  )

const headless: Template = ({ w, h, model, lamps, param }) => {
  const lans = portCount(model, 'ethernet') || 2
  if (w < 40) {
    return (
      railClip(w / 2 - 4, -1.4) +
      railClip(w / 2 - 4, h - 0.8) +
      housing(0, 0, w, h, IVORY, 2) +
      box(0.6, 0.6, w - 1.2, 13, { fill: '#D3D5D3', r: 1.4 }) +
      seam(0.6, 13.6, w - 0.6, 13.6) +
      label(w / 2, 6.4, model.name, { size: 3.2, color: INK, weight: 700, anchor: 'middle', max: w - 4 }) +
      label(w / 2, 10.6, 'WEINTEK', { size: 1.9, color: '#5B6063', weight: 700, anchor: 'middle', spacing: 0.2 }) +
      plainLamps(w / 2 - 5, 18.6, 5, lamps) +
      each(
        lans,
        (i) =>
          label(w / 2, 27 + i * 20, `LAN ${i + 1}`, { size: 2.3, color: INK, anchor: 'middle' }) +
          rj45((w - 16) / 2, 28.4 + i * 20, { w: 16, h: 13.6, link: lamps.link }),
      ) +
      (portCount(model, 'usb_a') ? usb(w / 2 - 6.6, 67.6, 'a') : '') +
      (param('hdmi', false)
        ? label(w / 2, 77.6, 'HDMI', { size: 2, color: INK, anchor: 'middle' }) + hdmi(w / 2 - 7.5, 78.4)
        : '') +
      (portCount(model, 'micro_sd') ? cardSlot(w / 2 - 6, 86, { w: 12, h: 2.4 }) : '') +
      label(w / 2, h - 38, portCount(model, 'rs485') ? 'COM1-3' : 'COM1', {
        size: 2.3,
        color: INK,
        anchor: 'middle',
      }) +
      terminals((w - 21) / 2, h - 36.6, 4, { pitch: 5.25, height: 8.4, type: 'plug', color: '#3F8F55' }) +
      terminals((w - 21) / 2, h - 16, 3, {
        pitch: 7,
        height: 10,
        color: '#23282C',
        names: ['+', '−', '⏚'],
        nameColor: INK,
      })
    )
  }
  const strip = h - 30
  return (
    housing(0, 0, w, h, IVORY, 3) +
    cover(4, 4, w - 8, strip - 7, '#EEEFED', 2.4) +
    label(9, 15, model.name, { size: 6, color: INK, weight: 700, max: w * 0.6 }) +
    label(9, 21, 'WEINTEK', { size: 3, color: '#5B6063', weight: 700, spacing: 0.4 }) +
    plainLamps(10.4, 28.4, 6, lamps) +
    vents(w * 0.62, 10, w * 0.38 - 12, strip - 20, Math.round((strip - 20) / 4), { color: '#7C8280' }) +
    box(4, strip, w - 8, 26, { fill: '#CDD0CE', r: 1.6, stroke: '#9DA2A0', sw: 0.3 }) +
    each(
      lans,
      (i) =>
        label(8 + i * 21, strip + 5, `LAN ${i + 1}`, { size: 2.6, color: INK }) +
        rj45(8 + i * 21, strip + 7, { w: 16, h: 14, link: lamps.link }),
    ) +
    (param('hdmi', false) ? label(52, strip + 5, 'HDMI', { size: 2.6, color: INK }) + hdmi(52, strip + 11) : '') +
    label(w - 28, strip + 5, 'POWER', { size: 2.6, color: INK }) +
    terminals(w - 28, strip + 9, 3, { pitch: 6.6, height: 11, type: 'plug', color: '#3F8F55' }) +
    each(2, (i) => screw(i ? w - 7.6 : 7.6, h - 37, 1.3))
  )
}

export const weintek: Record<string, Template> = {
  'weintek-cmt-x': cmtX,
  'weintek-cmt-x-codesys': cmtX,
  'weintek-cmt-ctrl': ctrl,
  'weintek-cmt': cmt,
  'weintek-cmt-headless': headless,
  'weintek-ip': ip,
  'weintek-ie': ie,
  'weintek-xe': xe,
  'weintek-emt': emt,
  'weintek-mt8000-i': iSeries,
}
