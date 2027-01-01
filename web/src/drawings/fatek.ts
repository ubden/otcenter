import {
  box,
  contact,
  cover,
  disc,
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
  recess,
  rj45,
  type Scene,
  screen,
  screw,
  seam,
  statusLeds,
  type Template,
  type Terminal,
} from './kit.ts'

const INK = '#2B2B2B'
const INK_LIGHT = '#E8E8E8'

/** Points of a model; the split is estimated where the library does not give one. */
function points({ model, param }: Scene) {
  const all = param('points', 14)
  const di = model.digital_inputs ?? Math.round(all * 0.6)
  return { di, dq: model.digital_outputs ?? all - di }
}

/** Terminals of an FBs stand 7.62 mm apart in two rows, the lower row half a step to the right. */
const STEP = 7.62
/** Terminals with a name in each row (hardware manual p. H1-10 to H1-12). */
const fbsColumns = (w: number) => (w < 80 ? 6 : w < 110 ? 9 : w < 150 ? 14 : 20)

/** Names of the upper and the lower row of a block; • is an empty contact. */
type Names = [string[], string[]]
const join = (...groups: Names[]): Names => [groups.flatMap((g) => g[0]), groups.flatMap((g) => g[1])]

/** Inputs of an FBs. The MN types take pairs of wires on the first two inputs of each fast group of 4. */
function fbsInputs(di: number, fast: number): Names {
  const rows: Names = [[], ['•']]
  for (let i = 0; i < di; i++) {
    if (i < fast * 4 && i % 4 < 2) {
      rows[0].push(`X${i}+`)
      rows[1].push(`X${i}−`)
    } else rows[i % 2]!.push(`X${i}`)
  }
  return rows
}

/** Outputs of an FBs: the groups are 2, 2, 2 and then 4 points, each behind its common. */
function fbsOutputs(dq: number, fast: number): Names {
  const four = (y: number): Names => [
    ['•', `Y${y}`, `Y${y + 2}`],
    [`C${y}`, `Y${y + 1}`, `Y${y + 3}`],
  ]
  const fours = (first: number) => Array.from({ length: Math.ceil((dq - first) / 4) }, (_, i) => four(first + i * 4))
  const axes = (y: number): Names => [
    ['•', `Y${y}−`, `Y${y + 1}−`, '•', `Y${y + 2}−`, `Y${y + 3}−`],
    ['•', `Y${y}+`, `Y${y + 1}+`, `SG${y}`, `Y${y + 2}+`, `Y${y + 3}+`],
  ]
  if (fast > 1) return join(...Array.from({ length: fast / 2 }, (_, i) => axes(i * 4)), [[], ['•']], ...fours(fast * 2))
  if (fast)
    return [
      ['•', 'Y0−', 'Y1−', '•', 'Y2', 'Y4', 'Y6'],
      ['SG0', 'Y0+', 'Y1+', '•', 'C2', 'Y3', 'Y5', 'Y7'],
    ]
  const two: Names = [
    ['•', 'Y1', 'Y2'],
    ['C0', 'Y0', 'C2', 'Y3'],
  ]
  if (dq <= 4) return two
  if (dq <= 6) return join(two, [['Y4'], ['Y5']])
  const eight = join(two, [
    ['Y4', 'Y5', 'Y6'],
    ['C4', 'C6', 'Y7'],
  ])
  return dq <= 8 ? eight : dq <= 10 ? join(eight, [['Y8'], ['Y9']]) : join(eight, ...fours(8))
}

const FBS_CASE = '#3B4246'
const FBS_PLATE = '#343B3F'
const FBS_LINE = '#15191B'
const FBS_PAPER = '#DAD7D2'

/**
 * A terminal block of an FBs with its name strips, measured in the front views of the hardware manual (p. H1-1)
 * and the catalogue (p. 21). The lower block is the upper one turned by half. The supply at the left end and the
 * points beside it are two connections, so each is a part of its own.
 */
function fbsBlock(w: number, h: number, top: boolean, supply: Names, io: Names, loose: boolean) {
  const cols = fbsColumns(w)
  const width = w - 11.5
  const x = top ? 9.4 : 2.1
  const y = top ? 0.5 : h - 14.9
  const middle = top ? 7.8 : h - 7.8
  const first = x + width / 2 - ((cols - 0.5) * STEP) / 2
  const screws = top ? [4.5, 12.3] : [h - 12.3, h - 4.5]
  const strips = top ? [15, 17.2] : [h - 19.4, h - 17.2]
  const at = (row: number, i: number) => first + (i + row / 2) * STEP
  const pocket = (row: number, i: number) =>
    box(at(row, i) - 3.1, (row ? middle : y) + 0.3, 6.2, (row ? y + 14.4 - middle : middle - y) - 0.6, {
      fill: '#0D0E10',
      r: 0.3,
    })
  const one = (row: number, i: number) => screw(at(row, i), screws[row]!, 2.6, 15 + (((i + 1) * 37 + row * 50) % 60))
  const rows = join(supply, io).map((names) => names.concat(Array(cols).fill('•')).slice(0, cols))
  /** The terminals from one place of both rows to another, counted row by row. */
  const block = (from: number[], to: number[], name = '') =>
    part(
      'terminals',
      [0, 1]
        .map((row) =>
          each(to[row]! - from[row]!, (i) => contact(i + (row ? to[0]! - from[0]! : 0), one(row, from[row]! + i))),
        )
        .join(''),
      name,
    )
  const begin = supply.map((names) => names.length)
  const text = (tx: number, ty: number, t: string, anchor: 'start' | 'middle' | 'end', size = 1.6) =>
    label(tx, ty, t, { size, color: INK_LIGHT, anchor, weight: 600 })
  const name = (row: number, i: number) => {
    const cx = at(row, i)
    const sy = strips[row]!
    const pair = !row && i < 2
    const paper = pair && !top
    return (
      box(cx - STEP / 2, sy, STEP, 2.2, { fill: paper ? FBS_PAPER : 'none', stroke: '#8C9498', sw: 0.15 }) +
      // 24V OUT stands between its two signs.
      label(pair && top ? cx + (i ? 1.9 : -1.9) : cx, sy + 1.75, rows[row]![i]!, {
        size: 1.8,
        color: paper ? INK : INK_LIGHT,
        anchor: 'middle',
        weight: 600,
      }) +
      (rows[row]![i] === '⏚' ? disc(cx, sy + 1.1, 1, { stroke: INK_LIGHT, sw: 0.15 }) : '')
    )
  }
  return (
    box(x, y, width, 14.4, { fill: '#242427', r: 0.4, stroke: '#000000', sw: 0.25 }) +
    line(x + 0.3, middle, x + width - 0.3, middle, '#55575B', 0.3) +
    // A block that comes off has one more screw at each end, without a name.
    (loose ? pocket(1, -1) + one(1, -1) + pocket(0, cols) + one(0, cols) : '') +
    each(2, (row) => each(cols, (i) => pocket(row, i) + name(row, i))) +
    block([0, 0], begin, top ? '24V OUT' : '') +
    block(begin, [cols, cols]) +
    (top
      ? box(first + 0.1, 15.3, STEP - 0.2, 1.6, { fill: FBS_CASE }) +
        text(first + STEP / 2, 16.75, '24V OUT', 'middle', 1.8) +
        text(first - 4.3, 16.7, 'max.', 'end') +
        text(first - 4.3, 18.7, '400mA', 'end', 1.4)
      : text(first - 1, h - 20, 'IN', 'end') +
        path(
          `M${first} ${h - 19.7}V${h - 20.6}H${first + 2.9}M${first + 4.7} ${h - 20.6}H${first + STEP}V${h - 19.7}`,
          { stroke: INK_LIGHT, sw: 0.2 },
        ) +
        disc(first + STEP / 2, h - 20.6, 0.9, { stroke: INK_LIGHT, sw: 0.2 }) +
        text(first + STEP / 2, h - 20.1, '~', 'middle') +
        text(first + STEP + 1, h - 20, 'AC100~240V', 'start'))
  )
}

/** Lamps of an FBs, each behind its number, which is dark while the lamp is off (photo on the cover of the catalogue). */
const fbsLamps = (x: number, y: number, count: number, cols: number, side: Terminal[0]) =>
  each(count, (i) => {
    const cx = x + (i % cols) * 3.02
    const cy = y + Math.floor(i / cols) * 3.5
    return (
      led(cx, cy, false, 'red', { w: 1.9, h: 2.2, off: '#1795AE', io: [side, i] }) +
      label(cx, cy + 0.54, String(i), { size: 1.5, color: '#06313B', anchor: 'middle', weight: 600, max: 1.7 })
    )
  })

/** FBs main units: dark case with the lamps on a blue field (hardware manual p. H1-1, H1-21; catalogue, cover and p. 9, 10, 21). */
const fbs: Template = (s) => {
  const { w, h, model, lamps, param } = s
  const { di, dq } = points(s)
  const all = param('points', 14)
  const fast = param('fast', 0)
  const slim = w < 80
  // The terminals of MC and MN come off, except on the smallest case (catalogue p. 9).
  const loose = param<string>('type', 'ma') !== 'ma' && !slim
  // The width of the lamp field follows from its columns; the front left of it is the same on every case.
  const cols = slim ? 2 : w < 110 ? 4 : w < 150 ? 6 : 9
  const px = 51.3
  const end = px + cols * 3 + 0.4
  const field = (y: number, t: string) => label(end, y, t, { size: 1.6, color: '#FFFFFF', anchor: 'end' })
  const arrow = (x: number, y: number, turn = 0) =>
    group(x, y, path('M-0.7 -0.6H0.7L0 0.6Z', { stroke: '#8C9498', sw: 0.2 }), turn)
  const corner =
    path('M0.4 0.4H8.2V6.6Q8.2 8 6.8 8H0.4Z', { fill: FBS_PLATE, stroke: FBS_LINE, sw: 0.25 }) +
    disc(4, 4, 2.25, { fill: '#C6CBCE', stroke: '#000000', sw: 0.3 }) +
    disc(6, 12.4, 1.7, { fill: '#23282B', stroke: '#000000', sw: 0.2 })
  const [nx, ny] = slim ? [4, 61.6] : [w - 21.8, 66]
  return (
    box(w / 2 - 10.5, h - 0.6, 21, 3.3, { fill: '#2B3033', r: 0.5, stroke: '#000000', sw: 0.2 }) +
    housing(0, 0, w, h, FBS_CASE, 1.2) +
    corner +
    group(w, h, corner, 180) +
    fbsBlock(w, h, true, [['+', '−'], ['S/S']], fbsInputs(di, fast), loose) +
    fbsBlock(w, h, false, [['L', 'N'], ['⏚']], fbsOutputs(dq, fast), loose) +
    // Cover plate of the communication board, cut out around PORT0.
    path('M0.4 20.5H50.4V50H34.7V67.1H0.4Z', { fill: FBS_PLATE, stroke: FBS_LINE, sw: 0.3 }) +
    line(0.6, 20.9, 50.2, 20.9, '#FFFFFF', 0.25, 0.18) +
    arrow(3.5, 43.8, -90) +
    label(15.6, 41.4, 'FATEK', { size: 3.9, color: INK_LIGHT, weight: 700, spacing: 0.3 }) +
    label(16.6, 44.4, 'PROGRAMMABLE', { size: 1.6, color: INK_LIGHT }) +
    label(16.6, 46.8, 'CONTROLLER', { size: 1.6, color: INK_LIGHT }) +
    statusLeds(['TX', 'RX'], lamps)
      .map(
        ([name, on, color], i) =>
          led(i ? 44.8 : 40.9, 51.3, on, color, { w: 1.7, h: 1.2, name }) +
          label(i ? 46.2 : 39.5, 51.9, name, { size: 1.7, color: INK_LIGHT, anchor: i ? 'start' : 'end' }),
      )
      .join('') +
    // The round socket of PORT0 is behind this cover.
    cover(35.2, 52.6, 15.2, 17.1, FBS_PLATE, 0.4) +
    arrow(42.8, 54.8) +
    label(42.8, 63.2, 'PORT0', { size: 2, color: INK_LIGHT, anchor: 'middle' }) +
    box(px, 21, cols * 3 + 2, 48, { fill: '#18A6C0', r: 0.3, stroke: '#0C5F70', sw: 0.2 }) +
    fbsLamps(px + 2.5, 23.6, di, cols, 'in') +
    line(px + 1.7, 35.8, end, 35.8, '#FFFFFF', 0.2) +
    field(37.9, 'IN(X)') +
    ledColumn(px + 1.9, 40.6, 3.5, statusLeds(['POW', 'RUN', 'ERR'], lamps), {
      size: 1.6,
      w: 1.3,
      h: 1.5,
      off: '#1D5560',
      color: '#FFFFFF',
    }) +
    field(57.1, 'OUT(Y)') +
    line(px + 1.7, 57.7, end, 57.7, '#FFFFFF', 0.2) +
    fbsLamps(px + 2.5, 59.6, dq, cols, 'out') +
    box(nx, ny, 19, 3.1, { fill: FBS_PAPER, r: 0.2 }) +
    label(nx + 9.5, ny + 2.35, model.name, { size: 2.3, color: INK, anchor: 'middle', weight: 700, max: 17.4 }) +
    // Cover of the header for expansion units; only units from 20 points up have it.
    (all >= 20
      ? box(w - 11, 29, 10.7, 32, { fill: FBS_PLATE, stroke: FBS_LINE, sw: 0.3 }) +
        line(w - 11, 30, w - 0.3, 30, FBS_LINE, 0.25) +
        arrow(w - 5.6, 31.9)
      : '')
  )
}

/** Terminals of a B1 in each of its two rows, 5 mm apart. */
const B1_PITCH = 5
const b1Terminals = (points: number) => (points <= 14 ? 11 : points <= 24 ? 17 : points <= 40 ? 27 : 39)

/** Upper row of a B1 for 24 V DC: supply, common, inputs and the empty contacts at the end. */
const b1Inputs = (di: number, count: number) =>
  ['+', '−', 'S/S', ...Array.from({ length: di }, (_, i) => `X${i}`)].concat(Array(count).fill('•')).slice(0, count)

/** Lower row of a B1 for 24 V DC: the first groups have 2 outputs, the last ones 4. */
function b1Outputs(dq: number, count: number) {
  const commons = [0, 2, 4, 6, 8, 12].slice(0, dq <= 6 ? 2 : dq <= 10 ? 4 : 6)
  const outputs = Array.from({ length: dq }, (_, i) => (commons.includes(i) ? [`C${i}`, `Y${i}`] : [`Y${i}`])).flat()
  const head = ['•', '•', '⏚', ...(dq > 10 ? ['•', '•'] : [])]
  return [...head, ...outputs].concat(Array(count).fill('•')).slice(0, count)
}

/** B1 and B1z: dark case, one row of terminals on each side and the lamps in a frame (catalogue, figures 1 to 7). */
function b1Body(s: Scene, second: boolean) {
  const { w, h, model, lamps, param } = s
  const { di, dq } = points(s)
  const all = param('points', 14)
  const count = b1Terminals(all)
  const large = all > 40
  const x0 = all > 24 ? 2.7 : 2.5
  const row = (from: number, n: number, y: number) =>
    each(n, (i) => {
      const cx = x0 + (from + i + 0.5) * B1_PITCH
      // No document gives the order of the contacts of the largest case, so they are not counted.
      const art = disc(cx, y, 2.2, { fill: '#17191C' }) + screw(cx, y, 1.5, 20 + (((from + i) * 37) % 60))
      return large ? art : contact(i, art)
    })
  const rows = (y: number, cut: number) =>
    box(0.5, y - 3.4, w - 1, 6.8, { fill: '#33363B' }) +
    (large ? row(0, count, y) : part('terminals', row(0, cut, y)) + part('terminals', row(cut, count - cut, y)))
  const strip = (names: string[], y: number, plate: number) =>
    each(count, (i) => {
      const x = x0 + i * B1_PITCH
      return (
        box(x, y, B1_PITCH, 3, { fill: i < plate ? '#C4C7CA' : 'none', stroke: '#9DA2A8', sw: 0.18 }) +
        label(x + B1_PITCH / 2, y + 2.1, names[i] ?? '', {
          size: 1.7,
          color: i < plate ? INK : INK_LIGHT,
          anchor: 'middle',
          max: 4.2,
        })
      )
    })
  const cols = all <= 14 ? 4 : all <= 24 ? 7 : all <= 40 ? 12 : 18
  const pitch = 3.5
  const gx = all <= 14 ? 37.7 : all <= 24 ? 53.5 : all <= 40 ? 86.2 : 125.1
  const fw = (cols - 1) * pitch + 4.2
  const px = large ? 11.1 : 9.9
  const points2 = (n: number, y: number, letter: 'X' | 'Y') =>
    each(n, (i) => {
      const cx = gx + (i % cols) * pitch
      const cy = y + Math.floor(i / cols) * 3.1
      const io: Terminal = [letter === 'X' ? 'in' : 'out', i]
      return (
        led(cx, cy, false, 'red', { w: 1.2, h: 0.8, off: '#1E2124', io }) +
        label(cx, cy - 0.8, i ? String(i) : `${letter}0`, { size: 1.3, color: INK_LIGHT, anchor: 'middle', max: 2.6 })
      )
    })
  const tx = all <= 14 ? 25.6 : all <= 24 ? 33.4 : 49.6
  const clip = (cx: number) => box(cx - 10.5, h - 0.6, 21, 2.8, { fill: '#2B2E32', r: 0.5, stroke: '#000000', sw: 0.2 })
  return (
    (large ? clip(60.1) + clip(140.3) : clip(w / 2)) +
    housing(0, 0, w, h, '#50545B', 1.5) +
    rows(7.4, 2) +
    rows(82.7, 3) +
    seam(0.4, 10.9, w - 0.4, 10.9) +
    seam(0.4, 79.3, w - 0.4, 79.3) +
    strip(large ? ['+', '−'] : b1Inputs(di, count), 11.9, 2) +
    label(x0 + 0.4, 17.4, '24VDC IN', { size: 1.7, color: INK_LIGHT }) +
    strip(large ? [] : b1Outputs(dq, count), 75.4, 0) +
    box(0.3, 31.6, w - 0.6, 1.9, { fill: '#0E1012' }) +
    line(0.3, 33.8, w - 0.3, 33.8, '#FFFFFF', 0.25, 0.2) +
    seam(0.3, 56.5, w - 0.3, 56.5) +
    // The round socket of PORT0 is behind this cover; its two lamps stand above it.
    statusLeds(['TX', 'RX'], lamps)
      .map(([name, on, color], i) => {
        const cx = px + 5.4 + i * 3.9
        return (
          led(cx, 36.1, on, color, { w: 1.6, h: 0.8, off: '#1E2124', name }) +
          label(i ? cx + 1.4 : cx - 1.4, 36.7, name, { size: 1.6, color: INK_LIGHT, anchor: i ? 'start' : 'end' })
        )
      })
      .join('') +
    box(px, 37.3, 15, 17.1, { fill: '#4B4F56', stroke: '#1A1C1F', sw: 0.4, r: 0.3 }) +
    path(`M${px + 6.6} 38.3H${px + 8.4}L${px + 7.5} 39.9Z`, { fill: '#1A1C1F' }) +
    label(px + 7.5, 45.8, 'PORT0', { size: 2.1, color: INK_LIGHT, anchor: 'middle', weight: 600 }) +
    label(px + 7.5, 48.6, '(RS232)', { size: 1.9, color: INK_LIGHT, anchor: 'middle' }) +
    box(4.3, 56.6, 4.6, 6.1, { fill: '#4B4F56', stroke: '#1A1C1F', sw: 0.3, r: 0.3 }) +
    // Small print along the left edge of the B1z; not legible in the catalogue, taken to be the name of its second port.
    (second ? label(6.4, 46, 'PORT2 (RS485)', { size: 1.7, color: INK_LIGHT, anchor: 'middle', rotate: -90 }) : '') +
    label(tx, 43.6, 'FATEK', { size: 2.5, color: INK_LIGHT, weight: 700 }) +
    label(tx, 45.6, 'PROGRAMMABLE', { size: 1.1, color: INK_LIGHT }) +
    label(tx, 47.1, 'CONTROLLER', { size: 1.1, color: INK_LIGHT }) +
    box(gx - 2.1, 35.1, fw, 20.1, { stroke: '#B9BEC2', sw: 0.25, r: 0.3 }) +
    line(gx - 2.1, 43.2, gx - 2.1 + fw, 43.2, '#B9BEC2', 0.2) +
    line(gx - 2.1, 47.7, gx - 2.1 + fw, 47.7, '#B9BEC2', 0.2) +
    points2(di, 38.6, 'X') +
    statusLeds(['POW', 'RUN', 'ERR'], lamps)
      .map(([name, on, color], i) => {
        const cx = gx - 2.1 + fw / 2 + (i - 1) * (all <= 14 ? 4.8 : 7)
        return (
          led(cx, 44.5, on, color, { w: 1.2, h: 0.8, off: '#1E2124', name }) +
          label(cx, 47, name, { size: 1.5, color: INK_LIGHT, anchor: 'middle' })
        )
      })
      .join('') +
    points2(dq, 50.4, 'Y') +
    box(w - 18.6, 69, 15.6, 3.2, { fill: '#C4C7CA', r: 0.3 }) +
    label(w - 10.8, 71.4, model.name, { size: 2.2, color: INK, anchor: 'middle', weight: 600, max: 14 })
  )
}

const b1: Template = (s) => b1Body(s, false)
const b1z: Template = (s) => b1Body(s, true)

const ORANGE = '#F0762B'
const PLUG = '#1C1E20'

/** Push-in plug with two columns of three contacts; each column is a port or a channel of its own. */
function pairPlug(x: number, left: string[], right: string[], name: string[]) {
  const ys = [70.5, 74.1, 77.7]
  const column = (cx: number, bx: number) =>
    part(
      'terminals',
      each(3, (i) =>
        contact(
          i,
          disc(cx, ys[i]!, 1.45, { fill: '#050607', stroke: '#5E6469', sw: 0.25 }) +
            box(bx - 1.15, ys[i]! - 1.4, 2.3, 2.8, { fill: ORANGE, r: 0.2, stroke: '#000000', sw: 0.15 }),
        ),
      ),
    )
  const print = (cx: number, names: string[]) =>
    each(3, (i) => {
      const long = names[i]!.length > 1
      return label(long ? cx - 0.25 : cx, ys[i]! + (long ? 0 : 0.65), names[i]!, {
        size: long ? 1.5 : 1.8,
        color: INK_LIGHT,
        anchor: 'middle',
        rotate: long ? 90 : 0,
      })
    })
  return (
    recess(x + 2.4, 64.7, 11.2, 18.8, '#17191B') +
    box(x + 6, 63.1, 3.2, 22.2, { fill: '#101214', r: 0.4, stroke: '#4A4F54', sw: 0.2 }) +
    box(x, 68.7, 15.6, 10.8, { fill: PLUG, r: 0.4, stroke: '#000000', sw: 0.25 }) +
    each(6, (i) => disc(x + 6.7 + (i % 2) * 1.9, ys[Math.floor(i / 2)]!, 0.5, { fill: '#050607' })) +
    column(x + 1.9, x + 4.3) +
    column(x + 13.4, x + 11.1) +
    print(x - 1.15, left) +
    print(x + 16.75, right) +
    name.map((t, i) => label(x + 7.8, 87.2 + i * 1.9, t, { size: 1.8, color: INK_LIGHT, anchor: 'middle' })).join('')
  )
}

/** Network socket on its side: latch on the left, contact 1 at the top, LINK/ACT above STATUS. */
const sideways = (x: number, name: string, print: string, link: boolean) =>
  group(x + 13.7, 42.8, rj45(0, 0, { w: 17, h: 13.7 }), 90) +
  led(x + 2.1, 44.7, link, 'yellow', { w: 1.9, h: 2.7, name: `${name} LINK/ACT` }) +
  led(x + 2.1, 57.9, link, 'green', { w: 1.9, h: 2.7, name: `${name} STATUS` }) +
  label(x - 2.9, 46.6, 'LINK/ACT', { size: 1.7, color: INK_LIGHT, anchor: 'middle', rotate: 90 }) +
  label(x - 2.9, 56.4, 'STATUS', { size: 1.7, color: INK_LIGHT, anchor: 'middle', rotate: 90 }) +
  label(x + 6.9, 62, print, { size: 1.8, color: INK_LIGHT, anchor: 'middle' })

/** Lamps of the 16 inputs and 16 outputs of an M series CPU along its right edge. The MQ has a dark red ground behind the outputs. */
const pointStrip = (red: boolean) =>
  box(57.2, 16.1, 5.3, 72.4, { fill: '#1C1E20', r: 0.4 }) +
  (red ? box(57.2, 52, 5.3, 36.5, { fill: '#4A2226', r: 0.4 }) : '') +
  each(32, (i) => {
    const y = 18.3 + i * 2.177
    const n = i % 16
    const io: Terminal = [i < 16 ? 'in' : 'out', n]
    return (
      led(58.9, y, false, 'green', { w: 1.3, h: 0.9, off: '#3A3F44', io }) +
      label(61, y + 0.5, n ? String(n) : i ? 'Y0' : 'X0', { size: 1.5, color: INK_LIGHT, anchor: 'middle' })
    )
  })

/** Header for a ribbon cable with a latch at each end: inputs on the left, outputs on the right. */
const boxHeader = () =>
  part(
    'connector',
    box(48.5, 17.7, 8.6, 70.7, { fill: '#101214', r: 0.5, stroke: '#4A4F54', sw: 0.25 }) +
      box(49.9, 28.1, 5.8, 49.9, { fill: '#050607', r: 0.3 }) +
      each(2, (i) => {
        const y = i ? 78.3 : 19.2
        return (
          box(49.1, y + 2, 7.4, 4.6, { fill: '#33373B', r: 0.4 }) +
          box(50.6, y, 4.4, 8.6, { fill: '#3F4449', r: 0.4, stroke: '#000000', sw: 0.2 })
        )
      }) +
      each(40, (i) =>
        contact(
          i,
          box((i % 2 ? 54.2 : 51.7) - 0.4, 29 + Math.floor(i / 2) * 2.537 - 0.4, 0.8, 0.8, { fill: '#D9C27A' }),
        ),
      ),
  )

/** Push-in plug with an orange lever at each end, as the MQ has it: 18 inputs and commons on the left, 18 outputs and commons on the right (catalogue p. 21). */
const leverPlug = () =>
  part(
    'connector',
    box(45, 19.6, 13.1, 66.2, { fill: PLUG, r: 0.4, stroke: '#000000', sw: 0.25 }) +
      path('M45 20.8V16.9Q45 16.2 45.8 16.2H50L58.3 18V20.8Z', { fill: ORANGE, stroke: '#000000', sw: 0.2 }) +
      path('M45 84.6V88.5Q45 89.2 45.8 89.2H50L58.3 87.4V84.6Z', { fill: ORANGE, stroke: '#000000', sw: 0.2 }) +
      each(36, (i) => {
        const right = i % 2
        const y = 23.1 + Math.floor(i / 2) * 3.49
        return contact(
          i,
          disc(right ? 53.3 : 49.8, y, 1.45, { fill: '#050607', stroke: '#4A4F54', sw: 0.2 }) +
            box(right ? 55.4 : 45.6, y - 1.35, 2.2, 2.7, { fill: ORANGE, r: 0.2, stroke: '#000000', sw: 0.15 }),
        )
      }),
  )

/** CPU of the M series (CPU manual p. 5-6, 6-15). The MQ has a bay for plug-in boards and another I/O plug (catalogue p. 16, 29). */
const mSeries: Template = ({ w, h, model, lamps, param }) => {
  const kind = param<string>('cpu_class', '')
  const compact = kind === 'MQ'
  const status: [string, number, number, boolean, 'green' | 'orange' | 'red'][] = [
    ['PWR', 60, 3.8, lamps.power, 'green'],
    ['RUN', 60, 6.6, lamps.run, 'green'],
    ['PO1', 60, 9.3, false, 'orange'],
    ['ERR1', 60, 12, lamps.error, 'red'],
    ['SD', 53.1, 6.6, false, 'green'],
    ['PO2', 53.1, 9.3, false, 'orange'],
    ['ERR2', 53.1, 12, false, 'red'],
  ]
  return (
    box(0.8, -2.9, 4, 3.4, { fill: '#1C1E20', r: 0.3 }) +
    box(0.8, h - 0.4, 4, 3.3, { fill: '#1C1E20', r: 0.3 }) +
    box(21.1, h - 0.4, 21.1, 3.3, { fill: '#1C1E20', r: 0.5 }) +
    housing(0, 0, w, h, '#33363A', 1.2) +
    label(3.1, 6.6, 'FATEK', { size: 4, color: '#C9CDD0', weight: 700 }) +
    label(3.2, 10.6, kind, { size: 2.3, color: INK_LIGHT }) +
    status
      .map(
        ([name, x, y, on, color]) =>
          led(x, y, on, color, { w: 2.6, h: 1.6, name }) +
          label(x - 1.9, y + 0.6, name, { size: 1.5, color: INK_LIGHT, anchor: 'end', max: 3.1 }),
      )
      .join('') +
    seam(0.3, 14, w - 0.3, 14) +
    // Under this cover: USB-C, the memory card and the RUN/STOP switch.
    cover(0.2, 14.6, 24.6, 24, '#2E3135', 0.5) +
    box(0.2, 16.7, 7.3, 0.9, { fill: '#0C0E0F', r: 0.4 }) +
    box(0.2, 35.6, 7.3, 0.9, { fill: '#0C0E0F', r: 0.4 }) +
    box(23.2, 20.4, 1.4, 12.3, { fill: '#0C0E0F', r: 0.4 }) +
    path('M20.8 25.3V27.7L18.8 26.5Z', { stroke: '#8A9096', sw: 0.3 }) +
    (compact
      ? recess(25.7, 14.4, 19.1, h - 14.8, '#2A2D30', 0.3) +
        cover(28.4, 14.8, 15.2, 3.5, '#3A3E42', 0.4) +
        cover(28.4, 84.6, 15.2, 4.6, '#3A3E42', 0.4) +
        label(35.7, 87.6, 'DOWN', { size: 2.2, color: '#1C1E20', weight: 700, anchor: 'middle' }) +
        box(25.7, 48, 1.4, 5, { fill: '#0C0E0F', r: 0.2 }) +
        path('M29.6 49.2V51.6L27.6 50.4Z', { stroke: '#8A9096', sw: 0.3 })
      : '') +
    sideways(10.3, 'ETHERNET', 'ETHERNET', lamps.link) +
    (portCount(model, 'ethernet') > 1 ? sideways(30.4, 'EtherCAT', 'EtherCAT', false) : '') +
    pairPlug(7.8, ['+', '−', 'G'], ['+', '−', compact ? 'RSV' : 'G'], ['PO1/PO2', '(RS485)']) +
    (/^M[SUE]/.test(kind) ? pairPlug(27.9, ['V', 'I', 'G'], ['V', 'I', 'G'], ['AI0/AI1']) : '') +
    pointStrip(compact) +
    (compact ? leverPlug() : boxHeader())
  )
}

/** P5 panels: a flat front with the screen and, below it, the name that is also the power lamp (installation guides p. 3). */
const p5: Template = (s) => {
  const { w, h, model, lamps } = s
  s.shadow.r = 3
  const { inches = 7, px_width, px_height } = model.screen ?? {}
  const ratio = (px_width ?? 4) / (px_height ?? 3)
  const full = (inches * 25.4) / Math.hypot(ratio, 1)
  const sh = full * Math.min(1, (w * 0.88) / (full * ratio), (h * 0.8) / full)
  const sw = sh * ratio
  const x = (w - sw) / 2
  const y = (h - sh) / 2
  const size = Math.min(5, (h - y - sh) * 0.13)
  return (
    housing(0, 0, w, h, '#2B2D30', 3) +
    box(1, 1, w - 2, h - 2, { fill: '#1A1C1E', stroke: '#6C7074', sw: 0.5, r: 2.4 }) +
    box(x - 0.6, y - 0.6, sw + 1.2, sh + 1.2, { fill: '#0D0F10', r: 0.4, stroke: '#3A3E42', sw: 0.3 }) +
    screen(x, y, sw, sh, lamps.power) +
    part(
      'lamp',
      label(w / 2, y + sh + (h - y - sh) * 0.47, 'FATEK', {
        size,
        color: lamps.power ? '#FFFFFF' : '#7D848A',
        anchor: 'middle',
        weight: 700,
      }),
      'Power',
      lamps.power,
    )
  )
}

export const fatek: Record<string, Template> = {
  'fatek-fbs': fbs,
  'fatek-b1': b1,
  'fatek-b1z': b1z,
  'fatek-m-series': mSeries,
  'fatek-p5': p5,
}
