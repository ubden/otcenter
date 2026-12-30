import {
  box,
  cardSlot,
  cover,
  disc,
  each,
  group,
  housing,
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
  screen,
  screw,
  seam,
  slider,
  statusLeds,
  type Template,
  type Terminal,
  terminals,
  usb,
  vents,
} from './kit.ts'

const LIGHT = '#D9DAD6'
const PLATE = '#C9CBC7'
const DARK = '#4A4D51'
const INK = '#2B2B2B'
const INK_LIGHT = '#E8E8E8'

/** Terminals of the compact units stand 7.62 mm apart in two rows, the second one shifted by half. */
const PITCH = 7.62
const BLOCK_H = 12.6

/** Points of a model; the split is estimated where the library does not give one. */
function points({ model, param }: Scene) {
  const all = param('points', 14)
  const di = model.digital_inputs ?? Math.round(all * 0.6)
  return { di, dq: model.digital_outputs ?? all - di }
}

/** Names along the input side: sensor supply, common, then the inputs. */
const inputNames = (di: number) => ['24+', '24-', 'S/S', ...Array.from({ length: di }, (_, i) => `X${i}`)]

/** Names along the output side: supply, then every group behind its common. */
function outputNames(di: number, dq: number, supply?: string | null) {
  const size = Math.max(2, Math.ceil(dq / Math.max(1, di - dq)))
  const power = supply?.includes('VDC') ? ['V+', 'V-'] : ['L', 'N']
  return [...power, '⏚', ...Array.from({ length: dq }, (_, i) => (i % size ? [`Y${i}`] : [`C${i}`, `Y${i}`])).flat()]
}

/** Input side of an FBs. The MN types take pairs of wires on the first two inputs of each fast group. */
const fbsInputs = (di: number, fast: number) => [
  '24+',
  '',
  '24-',
  'S/S',
  ...Array.from({ length: di }, (_, i) => (i < fast * 4 && i % 4 < 2 ? [`X${i}+`, `X${i}-`] : [`X${i}`])).flat(),
]

/** Output side of an FBs: the groups are 2, 2, 2 and then 4 points, each behind its common. */
function fbsOutputs(dq: number, fast: number, supply?: string | null) {
  const [l, n, e] = supply?.includes('VDC') ? ['24+', '24-', ''] : ['L', 'N', '⏚']
  const four = (from: number) =>
    from < dq ? [`C${from}`, `Y${from}`, `Y${from + 1}`, `Y${from + 2}`, `Y${from + 3}`, ''] : []
  if (fast) {
    const pair = (i: number) => [`Y${i}+`, `Y${i}-`, `Y${i + 1}+`, `Y${i + 1}-`]
    const pairs = Array.from({ length: fast }, (_, i) =>
      i ? ['SG', '', ...pair(i * 2)] : ['SG', e!, ...pair(0)],
    ).flat()
    const rest = fast * 2
    const mixed = fast === 1 ? ['C2', 'Y2', 'Y3', 'Y4', 'Y5', 'Y6', 'Y7'] : four(rest)
    return [l!, n!, ...pairs, ...mixed, ...(fast === 1 ? [] : [...four(rest + 4)])]
  }
  const head = [l!, n!, 'C0', e!, 'Y0', 'Y1', 'C2', 'Y2', 'Y3']
  if (dq <= 4) return head
  if (dq <= 6) return [...head, 'Y4', 'Y5']
  const wide = dq > 10
  const six = [...head, 'Y4', 'C4', 'Y5', 'C6', 'Y6', ...(wide ? ['Y7', ''] : ['', '', 'Y7'])]
  if (!wide) return dq > 8 ? [...six, 'Y8', 'Y9'] : six
  return [...six, ...four(8), ...four(12), ...four(16), ...four(20)]
}

/** Both terminal blocks with their name strips. */
function blocks(
  w: number,
  h: number,
  upper: string[],
  lower: string[],
  o: { color: string; ink: string; loose?: boolean },
) {
  const cols = Math.floor((w - 12) / PITCH)
  const bw = (cols + 0.5) * PITCH
  const x = (w - bw) / 2
  const side = (names: string[], y: number, top: boolean) => {
    const at = (i: number) => x + (i / 2 + 0.5) * PITCH
    return (
      box(x - 0.6, y - 0.5, bw + 1.2, BLOCK_H + 1, { fill: '#000000', r: 0.8, opacity: 0.25 }) +
      box(x, y, bw, BLOCK_H, { fill: o.color, r: 0.6, stroke: '#000000', sw: 0.25 }) +
      line(x + 0.6, y + BLOCK_H / 2, x + bw - 0.6, y + BLOCK_H / 2, '#FFFFFF', 0.3, 0.14) +
      // A block that comes off has a captive screw at each end.
      (o.loose
        ? [x - 1.9, x + bw + 1.9]
            .map(
              (cx) =>
                box(cx - 1.9, y + 1.6, 3.8, BLOCK_H - 3.2, { fill: '#3D4043', r: 0.6 }) +
                screw(cx, y + BLOCK_H / 2, 1.4),
            )
            .join('')
        : '') +
      each(cols * 2, (i) => {
        // The outer row carries the even positions on both sides.
        const cy = i % 2 === (top ? 0 : 1) ? y + 3.4 : y + BLOCK_H - 3.4
        return (
          box(at(i) - 2.7, cy - 2.7, 5.4, 5.4, { fill: '#000000', r: 0.5, opacity: 0.35 }) +
          screw(at(i), cy, 2.15, 20 + ((i * 37) % 60))
        )
      }) +
      names
        .slice(0, cols * 2)
        .map((t, i) =>
          label(at(i), top ? y + BLOCK_H + 2.9 : y - 1.7, t, { size: 1.8, color: o.ink, anchor: 'middle', max: 3.5 }),
        )
        .join('')
    )
  }
  return side(upper, h * 0.03, true) + side(lower, h * 0.97 - BLOCK_H, false)
}

/** Point lamps in rows, counted in decimal. */
function pointLamps(
  x: number,
  y: number,
  count: number,
  cols: number,
  pitch: number,
  letter: 'X' | 'Y',
  s: { ink: string; round?: boolean; off?: string },
) {
  return each(count, (i) => {
    const cx = x + (i % cols) * pitch
    const cy = y + Math.floor(i / cols) * 5.2
    const io: Terminal = [letter === 'X' ? 'in' : 'out', i]
    return (
      led(cx, cy, false, 'red', s.round ? { r: 0.95, off: s.off, io } : { w: 1.9, h: 1.9, off: s.off, io }) +
      label(cx, cy - 1.5, i ? String(i) : `${letter}0`, { size: 1.6, color: s.ink, anchor: 'middle' })
    )
  })
}

/** Round four pin socket of PORT0. */
const miniDin = (cx: number, cy: number, r: number) =>
  disc(cx, cy, r, { fill: '#AEB6BB', stroke: '#000000', sw: 0.25 }) +
  disc(cx, cy, r * 0.8, { fill: '#101314' }) +
  box(cx - r * 0.24, cy - r * 0.82, r * 0.48, r * 0.3, { fill: '#AEB6BB' }) +
  box(cx - r * 0.2, cy + r * 0.28, r * 0.4, r * 0.24, { fill: '#5B646B' }) +
  [
    [-0.4, -0.08],
    [0.4, -0.08],
    [-0.26, 0.4],
    [0.26, 0.4],
  ]
    .map(([dx, dy]) => disc(cx + dx! * r, cy + dy! * r, r * 0.1, { fill: '#D9C27A' }))
    .join('')

/** Lamps of an FBs with the number to the right of each. */
const fbsLamps = (x: number, y: number, count: number, cols: number, letter: 'X' | 'Y', pitch: number, step: number) =>
  each(count, (i) => {
    const cx = x + (i % cols) * pitch
    const cy = y + Math.floor(i / cols) * step
    const io: Terminal = [letter === 'X' ? 'in' : 'out', i]
    return (
      led(cx, cy, false, 'red', { w: 1.8, h: 1.8, io }) +
      label(cx + 2.4, cy + 0.65, String(i), { size: 1.8, color: INK, anchor: 'middle', max: 2.4 })
    )
  })

const fbs: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const { di, dq } = points(s)
  const all = param('points', 14)
  const small = w < 80
  // MA has fixed terminals; MC and MN have removable ones and a connector for communication modules.
  const loose = param<string>('type', 'ma') !== 'ma'
  const top = h * 0.25
  const bottom = h * 0.75
  const cols = all > 44 ? 12 : all > 24 ? 8 : 4
  const pitch = small ? 5.6 : 6.4
  const gx = small ? 33.6 : Math.max(52, w * 0.52)
  const step = 3.9
  const inRows = Math.ceil(di / cols)
  const outRows = Math.ceil(dq / cols)
  const cw = small ? 26 : 29
  const portX = small ? 11.4 : 41
  const face = bottom - top
  const ledY = top + 3.4 + inRows * step
  const outY = bottom - 2.6 - (outRows - 1) * step
  const gap = Math.min(3.8, (outY - ledY - 2.2) / 3)
  return (
    railClip(w / 2 - 5, h - 0.4, 10) +
    housing(0, 0, w, h, LIGHT, 1.5) +
    [
      [2.8, 2.8],
      [w - 2.8, h - 2.8],
    ]
      .map(([x, y]) => disc(x!, y!, 1.7, { fill: '#6D706D', stroke: '#8E918E', sw: 0.4 }))
      .join('') +
    blocks(w, h, fbsInputs(di, param('fast', 0)), fbsOutputs(dq, param('fast', 0), model.supply), {
      color: '#2A2C2E',
      ink: INK,
      loose,
    }) +
    // Raised middle face with the cover plate of the communication board on the left.
    cover(2.2, top - 0.6, w - 4.4, face + 1.2, '#E2E3DF', 0.8) +
    cover(4, top + 1.2, cw, small ? 24.6 : face - 2.4, PLATE, 0.8) +
    label(4 + cw / 2, top + 7.4, 'FATEK', { size: small ? 4 : 5, color: '#5A5D5A', anchor: 'middle', weight: 700 }) +
    line(7, top + 10, 1 + cw, top + 10, '#8F928E', 0.35) +
    vents(8, top + 13.4, cw - 8, small ? 8.4 : 24, small ? 4 : 9, { color: '#5F625F' }) +
    // PORT0 with its two lamps, below the name.
    (small
      ? cover(4, top + 28, cw, face - 29.2, PLATE, 0.8) +
        miniDin(portX, top + 36, 5) +
        label(17.6, top + 32.6, 'PORT0', { size: 2, color: INK, weight: 600 }) +
        ledColumn(18.4, top + 36, 4, statusLeds(['TX', 'RX'], lamps), { size: 2, r: 0.9, color: INK })
      : label(35, top + 5.6, model.name, { size: 3.6, color: INK, weight: 700, max: gx - 38 }) +
        label(35, top + 9.6, 'PROGRAMMABLE', { size: 1.7, color: INK, max: gx - 38 }) +
        label(35, top + 12.2, 'CONTROLLER', { size: 1.7, color: INK, max: gx - 38 }) +
        [0, 1]
          .map((i) =>
            ledColumn(36.4 + i * 7, top + 19.4, 4, statusLeds([['TX', 'RX'][i]!], lamps), {
              size: 1.9,
              r: 0.9,
              color: INK,
            }),
          )
          .join('') +
        box(34.6, top + 24, 12.8, 14.6, { fill: '#B2B5B1', r: 0.8, stroke: '#7C7F7B', sw: 0.25 }) +
        miniDin(portX, top + 31.3, 5.2) +
        label(portX, top + 42, 'PORT0', { size: 2.2, color: INK, weight: 600, anchor: 'middle' })) +
    fbsLamps(gx, top + 3.4, di, cols, 'X', pitch, step) +
    ledColumn(gx, ledY + 1.1, gap, statusLeds(['POW', 'RUN', 'ERR'], lamps), { size: 1.9, r: 0.95, color: INK }) +
    label(gx + 14, ledY + 1.6, 'IN (X)', { size: 1.9, color: INK, weight: 700 }) +
    label(gx + 14, outY - 3.4, 'OUT (Y)', { size: 1.9, color: INK, weight: 700 }) +
    (small ? label(gx + 14, (ledY + outY) / 2, model.name, { size: 2, color: INK, weight: 700, max: 9.2 }) : '') +
    fbsLamps(gx, outY, dq, cols, 'Y', pitch, step) +
    (loose ? cover(0.6, h * 0.36, 3, h * 0.28, '#B2B5B1', 0.6) : '') +
    // Header for expansion units; only units from 20 points up have it.
    (all >= 20 ? cover(w - 3.8, h * 0.4, 3.2, h * 0.2, '#B2B5B1', 0.6) : '')
  )
}

/** B1 and B1z: dark case with one glossy face between the terminal blocks. */
function b1Body(s: Scene, expandable: boolean) {
  const { w, h, model, lamps } = s
  const { di, dq } = points(s)
  const small = w < 80
  const top = h * 0.245
  const face = h * 0.51
  const sx = small ? 24 : 29
  const px = sx + (small ? 10.6 : 15)
  const cols = Math.min(18, Math.max(4, Math.floor((w - px - 5) / 4.1)))
  const even = cols < 8 ? 4 : Math.floor(cols / 2) * 2
  const pitch = Math.min(6, (w - px - 6.4) / (even - 1))
  const second = portCount(model, 'rs485') > 0
  const portY = h * (second ? 0.422 : 0.52)
  return (
    railClip(w / 2 - 5, h - 0.4, 10) +
    housing(0, 0, w, h, DARK, 1.5) +
    blocks(w, h, inputNames(di), outputNames(di, dq, model.supply), { color: '#1F2123', ink: INK_LIGHT }) +
    box(3.4, top, w - 6.8, face, { fill: '#26282B', r: 1.6, stroke: '#0B0F12', sw: 0.3 }) +
    path(`M${w * 0.45} ${top + 0.4}H${w * 0.72}L${w * 0.58} ${top + face - 0.4}H${w * 0.31}Z`, {
      fill: '#FFFFFF',
      opacity: 0.045,
    }) +
    box(4, top + 0.5, w - 8, 0.5, { fill: '#FFFFFF', opacity: 0.28 }) +
    label(6, top + 6, model.name, { size: 3.6, color: '#FFFFFF', weight: 700, max: small ? 28 : 34 }) +
    label(w - 6, top + 5.8, 'FATEK', { size: small ? 2.6 : 3.2, color: '#B9BEC2', anchor: 'end', weight: 600 }) +
    line(6, top + 8.6, w - 6, top + 8.6, '#6D7276', 0.3) +
    recess(5.4, portY - 6.4, 13.2, 12.8, '#383B3F', 1.2) +
    miniDin(12, portY, 5.3) +
    label(12, portY + (second ? 8.6 : 9.4), 'PORT0', { size: 2.1, color: INK_LIGHT, anchor: 'middle' }) +
    (second
      ? terminals(6, portY + 13.2, 3, {
          pitch: 4,
          height: 6,
          color: '#5E6469',
        }) + label(12, portY + 21.6, 'PORT2', { size: 2.1, color: INK_LIGHT, anchor: 'middle' })
      : '') +
    ledColumn(sx, top + 15, 6.4, statusLeds(['POW', 'RUN', 'ERR'], lamps), {
      size: small ? 1.9 : 2.4,
      r: 1,
      color: INK_LIGHT,
    }) +
    pointLamps(px, top + 15, di, even, pitch, 'X', { ink: INK_LIGHT, round: true }) +
    pointLamps(px, top + 32, dq, even, pitch, 'Y', { ink: INK_LIGHT, round: true }) +
    // Modules plug in on both sides of the B1; the B1z has closed sides.
    (expandable
      ? cover(0.3, h * 0.38, 2.6, h * 0.24, '#6A6E72', 0.5) + cover(w - 3, h * 0.38, 2.6, h * 0.24, '#6A6E72', 0.5)
      : '')
  )
}

const b1: Template = (s) => b1Body(s, true)
const b1z: Template = (s) => b1Body(s, false)

/** Modular CPU. The front is drawn from a description, so classes differ only in their name. */
const mSeries: Template = ({ w, h, model, lamps, param }) => {
  const eth = portCount(model, 'ethernet') || 2
  const poles = 9
  const pitch = (h * 0.44) / poles
  const column = (x: number) =>
    group(
      x,
      h * 0.46,
      box(0, 0, poles * pitch, 11, { fill: '#26292C', r: 0.5, stroke: '#000000', sw: 0.2 }) +
        each(poles, (i) => {
          const cx = (i + 0.5) * pitch
          return (
            box(cx - 1.4, 1.2, 2.8, 2.6, { fill: '#E07B2A', r: 0.4, stroke: '#000000', sw: 0.15 }) +
            box(cx - 1.5, 5.6, 3, 3, { fill: '#050607', r: 0.3, stroke: '#5E6469', sw: 0.2 })
          )
        }),
      90,
    )
  return (
    railClip(w * 0.3, -1.8, 12) +
    railClip(w * 0.3, h - 0.4, 12) +
    housing(0, 0, w, h, '#3B3E42', 2) +
    box(0.6, 0.8, w - 1.2, h * 0.115, { fill: '#2C2F32', r: 1.4 }) +
    box(0.6, h * 0.12, w - 1.2, 0.9, { fill: '#8A9096' }) +
    label(4, h * 0.078, 'FATEK', { size: 3.4, color: '#B9BEC2', weight: 600 }) +
    label(w - 5, h * 0.084, param('cpu_class', ''), {
      size: 5,
      color: '#FFFFFF',
      anchor: 'end',
      weight: 700,
      max: w * 0.45,
    }) +
    recess(3.6, h * 0.15, w * 0.36, h * 0.185, '#26292C') +
    ledColumn(7, h * 0.182, 4.2, statusLeds(['PWR', 'RUN', 'ERR', 'BAT'], lamps), {
      size: 2.4,
      w: 2.6,
      h: 1.6,
      color: INK_LIGHT,
    }) +
    slider(w * 0.66, h * 0.16, 5, 12, lamps.run ? 0 : lamps.stop ? 1 : 0.5) +
    label(w * 0.66 + 7, h * 0.16 + 3.6, 'RUN', { size: 2.1, color: INK_LIGHT }) +
    label(w * 0.66 + 7, h * 0.16 + 10.6, 'STOP', { size: 2.1, color: INK_LIGHT }) +
    usb(w * 0.66, h * 0.345, 'c') +
    label(w * 0.66 + 10.4, h * 0.345 + 2.5, 'USB', { size: 2, color: INK_LIGHT }) +
    cardSlot(4.6, h * 0.385, { w: 24, h: 3 }) +
    label(30, h * 0.385 + 2.3, 'SD', { size: 2, color: INK_LIGHT }) +
    seam(0.6, h * 0.435, w * 0.97, h * 0.435) +
    each(Math.min(eth, 2), (i) => {
      const y = h * (0.47 + i * 0.185)
      return (
        rj45(8, y, { w: 16.4, h: 14.6, link: lamps.link }) +
        label(5.6, y + 7.3, `LAN${i + 1}`, { size: 2, color: INK_LIGHT, anchor: 'middle', rotate: -90 })
      )
    }) +
    column(w * 0.69) +
    column(w * 0.92) +
    vents(8, h * 0.865, 16.4, 7, 3) +
    seam(w * 0.97, 1.6, w * 0.97, h - 1.6)
  )
}

const p5: Template = (s) => {
  const { w, h, model, lamps } = s
  s.shadow.r = 4
  const { inches = 7, px_width, px_height } = model.screen ?? {}
  const ratio = (px_width ?? 4) / (px_height ?? 3)
  const full = (inches * 25.4) / Math.hypot(ratio, 1)
  const sh = full * Math.min(1, (w * 0.88) / (full * ratio), (h * 0.8) / full)
  const sw = sh * ratio
  const x = (w - sw) / 2
  const y = (h - sh) / 2 - 2
  return (
    housing(0, 0, w, h, '#2B2D30', 4) +
    box(1, 1, w - 2, h - 2, { stroke: '#6C7074', sw: 0.6, r: 3.2 }) +
    // The front steps down towards the glass.
    box(x - 6, y - 6, sw + 12, sh + 12, { fill: '#232527', r: 2, stroke: '#4A4D50', sw: 0.5 }) +
    box(x - 2, y - 2, sw + 4, sh + 4, { fill: '#0D0F10', r: 1, stroke: '#4A4D50', sw: 0.35 }) +
    screen(x, y, sw, sh, lamps.power) +
    label(x - 5, y - 6 - (y - 6) * 0.3, 'FATEK', {
      size: Math.min(5, (y - 6) * 0.42),
      color: '#C5C9CC',
      weight: 700,
    }) +
    led(x + sw + 3, h - (h - y - sh - 6) / 2, lamps.power, 'green', { r: 1 })
  )
}

export const fatek: Record<string, Template> = {
  'fatek-fbs': fbs,
  'fatek-b1': b1,
  'fatek-b1z': b1z,
  'fatek-m-series': mSeries,
  'fatek-p5': p5,
}
