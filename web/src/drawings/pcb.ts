/**
 * Parts of a bare circuit board, seen from above. Unlike the fronts of housed devices, sockets
 * show the top of their shell here, with the opening at the edge of the board.
 */
import type { Pin, PinRow } from '../api/types.ts'
import { box, disc, each, group, type Lamps, LED, label, led, line, type PartKind, part, path, recess } from './kit.ts'

export const METAL = '#C3C9CD'
const GOLD = '#D9B45B'
const BLACK = '#1A1D20'

/** One part of a board as `drawing.params.parts` lists it; millimetres from the corner of the drawing. */
export interface BoardPart {
  /** Kind of the part, a key of `PARTS`. */
  k: string
  x: number
  y: number
  w: number
  h: number
  /** Printed on it or next to it. */
  t?: string
  /** Where its opening, antenna or wire side points. */
  side?: 'top' | 'right' | 'bottom' | 'left'
  /** Colour of the body, or the lamp colour. */
  c?: string
  /** Second colour: the latch of an upright ribbon socket, the body of a button at the edge. */
  c2?: string
  /** Number of contacts, or of small parts side by side. */
  n?: number
  /** Depth of the antenna area of a radio module, millimetres. */
  a?: number
  /** Turn around its own middle, degrees. */
  turn?: number
  /** What a lamp shows. Lamps without it cannot be read and stay dark. */
  on?: keyof Lamps
  /** What sits on a mounted board; places from its own corner, as it lies when its name can be read. */
  parts?: BoardPart[]
}

type Draw = (w: number, h: number, p: BoardPart, lamps: Lamps) => string

const edge = { stroke: '#000000', sw: 0.12 }

/** A metal can: bright top edge, darker lower edge. */
const can = (x: number, y: number, w: number, h: number, r = 0.4, fill = METAL) =>
  box(x, y, w, h, { fill, r, ...edge }) +
  box(x + 0.25, y + 0.25, w - 0.5, Math.min(0.5, h * 0.1), { fill: '#FFFFFF', opacity: 0.55, r: 0.2 }) +
  box(x + 0.25, y + h - Math.min(0.6, h * 0.12), w - 0.5, Math.min(0.4, h * 0.08), { fill: '#000000', opacity: 0.18 })

/** Draws in a frame whose opening points down, then turns it to `side`. */
const turned = (p: BoardPart, draw: (w: number, h: number) => string, natural: BoardPart['side'] = 'bottom') => {
  const turns = { bottom: 0, left: 1, top: 2, right: 3 } as const
  const turn = (turns[p.side ?? natural] - turns[natural] + 4) % 4
  if (turn === 0) return draw(p.w, p.h)
  if (turn === 2) return group(p.w, p.h, draw(p.w, p.h), 180)
  return turn === 1 ? group(p.w, 0, draw(p.h, p.w), 90) : group(0, p.h, draw(p.h, p.w), 270)
}

/** Shell of a socket from above: folded sheet with two springs, the mouth at the lower edge. */
const shell = (p: BoardPart, springs = 2) =>
  turned(
    p,
    (w, h) =>
      can(0, 0, w, h, 0.35) +
      each(springs, (i) => {
        const cx = (w * (i + 1)) / (springs + 1)
        const s = Math.min(w / (springs + 2) / 2, 1.1)
        return path(
          `M${(cx - s).toFixed(2)} ${(h * 0.38).toFixed(2)}V${(h * 0.72).toFixed(2)}H${(cx + s).toFixed(2)}V${(h * 0.38).toFixed(2)}`,
          { stroke: '#7D868C', sw: 0.22 },
        )
      }) +
      box(0, h - 0.7, w, 0.7, { fill: '#8E979D', r: 0.25 }) +
      box(w * 0.12, h - 0.45, w * 0.76, 0.3, { fill: '#1B2023', r: 0.1 }),
  )

/**
 * USB-A or HDMI socket from above: plain sheet with two long springs that reach to the mouth. Through
 * their openings the plastic inside shows, blue (`c`) on USB 3 sockets.
 */
const springShell = (p: BoardPart, from: number, to: number, slots = false) =>
  turned(p, (w, h) => {
    const s = Math.min(w * 0.075, 1)
    const at = (v: number) => (h * v).toFixed(2)
    return (
      can(0, 0, w, h, 0.35) +
      [0.27, 0.73]
        .map((m) => {
          const cx = w * m
          const x = (v: number) => (cx + v).toFixed(2)
          return (
            (slots ? box(cx - s * 0.7, h * 0.12, s * 1.4, Math.min(0.8, h * 0.08), { fill: '#33393D', r: 0.15 }) : '') +
            path(`M${x(-s * 1.05)} ${at(from)}H${x(s * 1.05)}L${x(s * 1.45)} ${at(to)}H${x(-s * 1.45)}Z`, {
              fill: p.c ?? '#33393D',
              stroke: '#5B646A',
              sw: 0.1,
            }) +
            path(`M${x(-s * 0.6)} ${at(from)}H${x(s * 0.6)}L${x(s * 0.75)} ${at(to - 0.05)}H${x(-s * 0.75)}Z`, {
              fill: '#D3D8DB',
            })
          )
        })
        .join('') +
      box(0, h - 0.7, w, 0.7, { fill: '#8E979D', r: 0.25 }) +
      box(w * 0.08, h - 0.45, w * 0.84, 0.3, { fill: '#1B2023', r: 0.1 })
    )
  })

/** Network socket from above: a plain can with a folded seam, latches at both sides and the wide mouth. */
const rj45Shell = (p: BoardPart) =>
  turned(
    p,
    (w, h) =>
      box(-0.35, h * 0.3, w + 0.7, h * 0.12, { fill: '#9AA3A8', r: 0.15 }) +
      can(0, 0, w, h, 0.35) +
      line(0.3, h * 0.2, w - 0.3, h * 0.2, '#8B949A', 0.15) +
      line(w * 0.5, 0.4, w * 0.5, h * 0.2, '#8B949A', 0.15) +
      [0.8, w - 2].map((x) => box(x, h * 0.68, 1.2, h * 0.16, { fill: '#A8B0B5', r: 0.15, ...edge })).join('') +
      box(0, h - 0.8, w, 0.8, { fill: '#8E979D', r: 0.25 }) +
      box(w * 0.08, h - 0.5, w * 0.84, 0.35, { fill: '#1B2023', r: 0.1 }),
  )

/** Small USB sockets: solder tails at the back and the punched openings of the shell. */
const usbShell = (p: BoardPart, tails: number, pitch: number, holes: [number, number, number, number][]) =>
  turned(
    p,
    (w, h) =>
      each(tails, (i) =>
        box(w / 2 + (i - (tails - 1) / 2) * pitch - pitch * 0.28, -0.9, pitch * 0.56, 1.1, { fill: '#D5DADD' }),
      ) +
      can(0, 0, w, h, 0.35) +
      holes
        .map(
          ([x, y, a, b]) =>
            box(w * x - a / 2, h * y - b / 2, a, b, { fill: '#33393D', r: 0.15 }) +
            box(w * x - a * 0.22, h * y - b / 2, a * 0.44, b * 0.8, { fill: '#AEB6BB' }),
        )
        .join('') +
      box(0, h - 0.6, w, 0.6, { fill: '#8E979D', r: 0.25 }) +
      box(w * 0.12, h - 0.4, w * 0.76, 0.26, { fill: '#1B2023', r: 0.1 }),
  )

/** Lettering on a part, left out where it would have to be squeezed beyond reading. */
const print = (x: number, y: number, text: string | undefined, size: number, color: string, room: number) =>
  !text || text.length * size * 0.56 > room * 1.6 ? '' : label(x, y, text, { size, anchor: 'middle', color, max: room })

const contacts = (w: number, y: number, count: number, h: number, fill = GOLD) => {
  const pitch = w / count
  return each(count, (i) => box(i * pitch + pitch * 0.25, y, pitch * 0.5, h, { fill }))
}

/** Ribbon cable socket: housing, contacts and the latch at the mouth. */
const ribbon: Draw = (_, __, p) =>
  turned(
    p,
    (w, h) =>
      contacts(w * 0.84, 0, p.n ?? 15, h * 0.3) +
      box(0, h * 0.18, w, h * 0.5, { fill: p.c ?? '#E9E5D8', r: 0.2, ...edge }) +
      box(-0.2, h * 0.66, w + 0.4, h * 0.34, { fill: '#2B3035', r: 0.2, ...edge }),
  )

/**
 * Upright ribbon cable socket from above: solder tails on both long sides, the slot with its contacts and
 * the latch (`c2`) along `side`.
 */
const ribbonUpright: Draw = (_, __, p) =>
  turned(p, (w, h) => {
    const count = p.n ?? 15
    const wide = w * 0.68
    const comb = (y: number, tall: number, fill: string) =>
      group((w - wide) / 2, 0, contacts(wide, y, count, tall, fill))
    return (
      comb(0, h, '#C9CFD3') +
      box(0, h * 0.24, w, h * 0.52, { fill: p.c ?? '#2B3035', r: 0.2, ...edge }) +
      box(w * 0.12, h * 0.31, w * 0.76, h * 0.15, { fill: '#0E1113' }) +
      comb(h * 0.31, h * 0.15, GOLD) +
      box(-0.15, h * 0.46, w + 0.3, h * 0.3, { fill: p.c2 ?? '#2B3035', r: 0.2, ...edge }) +
      box(0.2, h * 0.49, w - 0.4, 0.2, { fill: '#FFFFFF', opacity: 0.2 })
    )
  })

/** Small white plug socket with its wires leaving at the open side. */
const plug: Draw = (_, __, p) =>
  turned(
    p,
    (w, h) =>
      box(0, 0, w, h, { fill: p.c ?? '#EFEDE4', r: 0.3, ...edge }) +
      box(w * 0.08, h * 0.34, w * 0.84, h * 0.66, { fill: '#D5D1C3', r: 0.2 }) +
      contacts(w * 0.8, h * 0.44, p.n ?? 4, h * 0.42, '#B79A4E').replace(
        /^/,
        `<g transform="translate(${(w * 0.1).toFixed(2)} 0)">`,
      ) +
      '</g>',
  )

/** Screw terminal seen from above; wires enter at the open side. */
const terminal: Draw = (_, __, p) =>
  turned(p, (w, h) => {
    const count = p.n ?? Math.max(1, Math.round(w / 5.08))
    const pitch = w / count
    const r = Math.min(pitch * 0.34, h * 0.26)
    const names = (p.t ?? '').split('|')
    return (
      box(0, 0, w, h, { fill: p.c ?? '#2E9E5B', r: 0.3, ...edge }) +
      box(0, h * 0.74, w, h * 0.26, { fill: '#000000', opacity: 0.18 }) +
      each(count, (i) => {
        const cx = (i + 0.5) * pitch
        return (
          disc(cx, h * 0.4, r, { fill: '#C9CFD3', ...edge }) +
          line(cx - r * 0.65, h * 0.4 + r * 0.35, cx + r * 0.65, h * 0.4 - r * 0.35, '#4A5359', r * 0.28) +
          box(cx - pitch * 0.28, h * 0.84, pitch * 0.56, h * 0.16, { fill: '#121517' }) +
          (i ? line(i * pitch, 0.2, i * pitch, h - 0.2, '#000000', 0.15, 0.4) : '') +
          (names.length === count
            ? label(cx, h * 0.1 + 0.9, names[i] ?? '', {
                size: 1.3,
                anchor: 'middle',
                color: '#0B0F12',
                max: pitch * 0.9,
              })
            : '')
        )
      })
    )
  })

/**
 * Integrated circuit with leads on two or four sides and a mark at pin 1. With `side` the leads stand on
 * that side and the opposite one only, `n` on each. `n` 0 has none to see: they are below the chip.
 */
const chip: Draw = (w, h, p) => {
  if (p.side) {
    const lying = p.side === 'left' || p.side === 'right'
    const len = lying ? h : w
    const count = p.n ?? Math.max(2, Math.floor(len / 1.27))
    const step = count > 1 ? Math.min(1.27, (len * 0.94) / count) : 0
    const out = Math.min(1, step)
    return (
      each(count, (i) => {
        const at = len / 2 + (i - (count - 1) / 2) * step - step * 0.18
        return lying
          ? box(-out, at, w + 2 * out, step * 0.36, { fill: '#C9CFD3' })
          : box(at, -out, step * 0.36, h + 2 * out, { fill: '#C9CFD3' })
      }) +
      box(0, 0, w, h, { fill: '#23272A', r: 0.2, ...edge }) +
      box(0.15, 0.15, w - 0.3, 0.3, { fill: '#FFFFFF', opacity: 0.12 }) +
      disc(0.6, lying ? 0.7 : h - 0.7, 0.25, { fill: '#7C858B' }) +
      print(w / 2, h / 2 + 0.45, p.t, Math.min(h * 0.22, 1.5), '#AEB6BB', w * 0.82)
    )
  }
  const small = Math.min(w, h) < 4.6
  const lead = small ? 0.25 : 0.5
  const pitch = 0.8
  const side = (len: number) => (p.n === 0 ? 0 : Math.max(2, Math.floor((len - 1) / pitch)))
  const row = (len: number, draw: (at: number) => string) =>
    each(side(len), (i) => draw((len - (side(len) - 1) * pitch) / 2 + i * pitch - 0.2))
  return (
    row(w, (at) => box(at, -lead, 0.4, h + 2 * lead, { fill: '#B9C0C5' })) +
    (w / h < 1.7 && h / w < 1.7 ? row(h, (at) => box(-lead, at, w + 2 * lead, 0.4, { fill: '#B9C0C5' })) : '') +
    box(0, 0, w, h, { fill: '#23272A', r: 0.2, ...edge }) +
    box(0.15, 0.15, w - 0.3, 0.3, { fill: '#FFFFFF', opacity: 0.12 }) +
    disc(Math.min(w, h) * 0.16, Math.min(w, h) * 0.16, Math.min(w, h) * 0.055, { fill: '#7C858B' }) +
    print(w / 2, h / 2 + Math.min(h * 0.22, 1.9) * 0.36, p.t, Math.min(h * 0.22, 1.9), '#AEB6BB', w * 0.82)
  )
}

/**
 * Regulator or transistor: a wide tab at `side`, three legs on the other. Small ones have single legs
 * instead of the tab: one, or two with `n` 5 and three with `n` 6.
 */
const regulator: Draw = (_, __, p) =>
  turned(
    { ...p, side: p.side ?? (p.h > p.w ? 'right' : 'top') },
    (w, h) => {
      const leg = (at: number, y: number) => box(w * at, y, w * 0.16, h * 0.24, { fill: '#C9CFD3' })
      const tab =
        Math.max(w, h) > 4.6
          ? box(w * 0.24, 0, w * 0.52, h * 0.24, { fill: '#C9CFD3' })
          : (p.n === 6 ? [0.12, 0.42, 0.72] : p.n === 5 ? [0.12, 0.72] : [0.42]).map((at) => leg(at, 0)).join('')
      return (
        tab +
        (p.n ? [0.12, 0.42, 0.72] : Math.max(w, h) > 4.6 ? [0.12, 0.42, 0.72] : [0.12, 0.72])
          .map((at) => leg(at, h * 0.76))
          .join('') +
        box(0, h * 0.18, w, h * 0.62, { fill: '#23272A', r: 0.15, ...edge }) +
        print(w / 2, h * 0.56, p.t, Math.min(h * 0.2, 1.4), '#AEB6BB', w * 0.85)
      )
    },
    'top',
  )

/**
 * Radio module on its own small board: antenna track, shield with its name, solder pads at the edge.
 * The track lies under the black mask, as on Espressif's modules; `c` "copper" is a bare golden one,
 * "blank" leaves the field empty for an `antenna` part and "none" is a module without that field.
 */
const module: Draw = (_, __, p) =>
  turned(
    p,
    (w, h) => {
      const antenna = p.c === 'none' ? 0 : (p.a ?? h * 0.24)
      const pads = p.n ?? Math.floor((h - antenna - 1) / 1.27)
      const below = pads ? Math.max(0, Math.floor((w - 4) / 1.27)) : 0
      const bends = Math.max(3, Math.round(w / 3.2))
      const step = (w * 0.86) / bends
      const track = `M${(w * 0.07).toFixed(2)} ${(antenna - 0.6).toFixed(2)}${Array.from({ length: bends }, (_, i) => {
        const x0 = w * 0.07 + i * step
        return `V0.9H${(x0 + step / 2).toFixed(2)}V${(antenna - 1.4).toFixed(2)}H${(x0 + step).toFixed(2)}`
      }).join('')}`
      // Two feeds at the right, the folds run to the left.
      const folds = w > 14 ? 3 : 2
      const fold = (w * 0.74) / folds / 2
      const masked = `M${(w * 0.92).toFixed(2)} ${antenna.toFixed(2)}V0.9H${(w * 0.82).toFixed(2)}V${antenna.toFixed(2)}M${(w * 0.82).toFixed(2)} 0.9${Array.from(
        { length: folds },
        (_, i) => {
          const x0 = w * 0.82 - i * 2 * fold
          return `H${(x0 - fold).toFixed(2)}V${(antenna * 0.62).toFixed(2)}H${(x0 - 2 * fold).toFixed(2)}V0.9`
        },
      ).join('')}`
      return (
        box(0, 0, w, h, { fill: '#15181A', r: 0.3, stroke: '#3A4145', sw: 0.15 }) +
        (!antenna || p.c === 'blank'
          ? ''
          : p.c === 'copper'
            ? path(track, { stroke: GOLD, sw: 0.55 })
            : path(masked, { stroke: '#343C40', sw: 0.6 })) +
        each(pads, (i) =>
          [0, w - 0.9].map((x) => box(x, antenna + 0.9 + i * 1.27, 0.9, 0.7, { fill: GOLD })).join(''),
        ) +
        each(below, (i) => box(w / 2 + (i - (below - 1) / 2) * 1.27 - 0.35, h - 0.9, 0.7, 0.9, { fill: GOLD })) +
        can(1.1, antenna + 0.5, w - 2.2, h - antenna - (below ? 1.6 : 1.3), 0.6) +
        label(w / 2, antenna + (h - antenna) * 0.42, p.t ?? '', {
          size: Math.min(1.9, w * 0.1),
          anchor: 'middle',
          color: '#4B545A',
          weight: 600,
          max: w - 4.6,
        }) +
        line(w * 0.2, antenna + (h - antenna) * 0.52, w * 0.8, antenna + (h - antenna) * 0.52, '#8B949A', 0.2)
      )
    },
    'top',
  )

/** Resistors and capacitors: silver ends, ceramic body. `side` left or right lays them down, `n` stand side by side. */
const small: Draw = (w, h, p) => {
  const lying = p.side ? p.side === 'left' || p.side === 'right' : w > h
  const count = p.n ?? 1
  const [long, across] = lying ? [w, h] : [h, w]
  const step = across / count
  const wide = count > 1 ? step * 0.72 : step
  return each(count, (i) => {
    const at = i * step + (step - wide) / 2
    const bar = (from: number, size: number, fill: string) =>
      lying ? box(from, at, size, wide, { fill }) : box(at, from, wide, size, { fill })
    return bar(0, long, '#C9CFD3') + bar(long * 0.24, long * 0.52, p.c ?? '#2A2E31')
  })
}

const header: Draw = (_, __, p) =>
  turned(p, (w, h) => {
    const count = p.n ?? Math.max(1, Math.round(w / 2.54))
    const rows = Math.max(1, Math.round(h / 2.54))
    return (
      box(0, 0, w, h, { fill: BLACK, r: 0.2, ...edge }) +
      each(rows, (r) =>
        each(Math.ceil(count / rows), (i) =>
          box(((i + 0.5) * w) / Math.ceil(count / rows) - 0.32, ((r + 0.5) * h) / rows - 0.32, 0.64, 0.64, {
            fill: GOLD,
          }),
        ),
      )
    )
  })

/** Everything a board can carry, by the kind that the library names. */
const PARTS: Record<string, { draw: Draw; is?: PartKind }> = {
  usb_micro: {
    draw: (_, __, p) =>
      usbShell(p, 5, 0.65, [
        [0.2, 0.72, 0.9, 1.4],
        [0.8, 0.72, 0.9, 1.4],
      ]),
    is: 'usb_micro',
  },
  usb_mini: { draw: (_, __, p) => shell(p), is: 'usb_mini' },
  usb_c: {
    draw: (_, __, p) =>
      usbShell(p, 12, 0.5, [
        [0.25, 0.16, 1.4, 0.75],
        [0.75, 0.16, 1.4, 0.75],
        [0.5, 0.33, 1.2, 0.5],
      ]),
    is: 'usb_c',
  },
  usb_a: { draw: (_, __, p) => springShell(p, 0.52, 0.93), is: 'usb_a' },
  hdmi: { draw: (_, __, p) => springShell(p, 0.42, 0.84, true), is: 'hdmi' },
  ethernet: { draw: (_, __, p) => rj45Shell(p), is: 'ethernet' },
  card: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          can(0, 0, w, h, 0.3) +
          path(`M${(w * 0.2).toFixed(2)} ${(h * 0.25).toFixed(2)}H${(w * 0.8).toFixed(2)}V${(h * 0.6).toFixed(2)}`, {
            stroke: '#8B949A',
            sw: 0.22,
          }) +
          box(w * 0.1, h - 0.6, w * 0.8, 0.45, { fill: '#1B2023', r: 0.1 }),
      ),
    is: 'card',
  },
  ribbon: { draw: ribbon, is: 'connector' },
  ribbon_upright: { draw: ribbonUpright, is: 'connector' },
  plug: { draw: plug, is: 'connector' },
  terminal: { draw: terminal, is: 'terminals' },
  header: { draw: header, is: 'connector' },
  small: { draw: small },
  /** Bare solder pads, such as those for a longer module. */
  pads: {
    draw: (w, h, p) => {
      const count = p.n ?? 1
      const step = Math.max(w, h) / count
      const size = count > 1 ? step * 0.72 : step
      return each(count, (i) =>
        w > h
          ? box(i * step + (step - size) / 2, 0, size, h, { fill: p.c ?? GOLD })
          : box(0, i * step + (step - size) / 2, w, size, { fill: p.c ?? GOLD }),
      )
    },
  },
  /** Plain moulded part, such as a jumper cap. */
  block: {
    draw: (w, h, p) =>
      box(0, 0, w, h, { fill: p.c ?? BLACK, r: 0.3, stroke: '#3A4145', sw: 0.15 }) +
      box(0.25, 0.25, w - 0.5, 0.3, { fill: '#FFFFFF', opacity: 0.18 }) +
      print(w / 2, h / 2 + 0.5, p.t, Math.min(1.5, h * 0.4), '#C9CFD3', w * 0.85),
  },
  /** Round metal part or test point. */
  round: { draw: (w, h, p) => disc(w / 2, h / 2, Math.min(w, h) / 2, { fill: p.c ?? METAL, ...edge }) },
  /** Printed frame around a part. */
  frame: { draw: (w, h, p) => box(0, 0, w, h, { stroke: p.c ?? '#E8ECEE', sw: 0.15, r: 0.15 }) },
  /** Round 3.5 mm socket. */
  audio: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          box(0, 0, w, h * 0.8, { fill: p.c ?? BLACK, r: 0.3, ...edge }) +
          box(w * 0.14, h * 0.78, w * 0.72, h * 0.22, { fill: p.c ?? '#2C3236', r: 0.4, ...edge }) +
          box(w * 0.2, h * 0.12, w * 0.6, h * 0.5, { fill: '#2C3236', r: 0.3 }),
      ),
    is: 'connector',
  },
  /** Video socket of the first boards: coloured body, metal barrel out of the edge. */
  rca: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          box(0, 0, w, h * 0.54, { fill: p.c ?? '#E3B71E', r: 0.3, ...edge }) +
          box(w * 0.12, h * 0.06, w * 0.76, h * 0.08, { fill: '#FFFFFF', opacity: 0.3, r: 0.2 }) +
          can(w * 0.1, h * 0.53, w * 0.8, h * 0.47, 0.6) +
          each(3, (i) => line(w * (0.3 + i * 0.2), h * 0.56, w * (0.3 + i * 0.2), h * 0.98, '#8B949A', 0.18)),
      ),
    is: 'connector',
  },
  /** Plated holes without a fitted header, 2.54 mm apart; the first one is square. `side` left or right counts from there. */
  holes: {
    draw: (w, h, p) => {
      const cols = Math.max(1, Math.round(w / 2.54))
      const rows = Math.max(1, Math.round(h / 2.54))
      const square = p.side === 'right' ? cols - 1 : p.side === 'bottom' ? cols * (rows - 1) : 0
      return each(rows * cols, (i) => {
        const [cx, cy] = [((i % cols) + 0.5) * (w / cols), (Math.floor(i / cols) + 0.5) * (h / rows)]
        return (
          (i === square
            ? box(cx - 0.8, cy - 0.8, 1.6, 1.6, { fill: p.c ?? GOLD })
            : disc(cx, cy, 0.82, { fill: p.c ?? GOLD })) + disc(cx, cy, 0.46, { fill: '#1A1D20' })
        )
      })
    },
    is: 'connector',
  },
  /** Round supply socket. */
  barrel: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          box(0, h * 0.72, w, h * 0.28, { fill: BLACK, r: 0.3, ...edge }) +
          box(w * 0.06, 0, w * 0.88, h * 0.76, { fill: BLACK, r: w * 0.18, ...edge }) +
          box(w * 0.2, h * 0.08, w * 0.2, h * 0.6, { fill: '#FFFFFF', opacity: 0.1, r: 0.5 }),
      ),
    is: 'connector',
  },
  /** Tiny round antenna socket. */
  coax: {
    draw: (w, h) =>
      box(0, 0, w, h, { fill: '#E7E3D6', r: 0.2, ...edge }) +
      disc(w / 2, h / 2, Math.min(w, h) * 0.4, { fill: GOLD, ...edge }) +
      disc(w / 2, h / 2, Math.min(w, h) * 0.14, { fill: '#7A6430' }),
    is: 'connector',
  },
  /** Threaded antenna socket. */
  sma: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          box(0, 0, w, h * 0.32, { fill: GOLD, r: 0.3, ...edge }) +
          box(w * 0.12, h * 0.3, w * 0.76, h * 0.7, { fill: '#CFA94F', r: 0.4, ...edge }) +
          each(6, (i) => line(w * 0.12, h * (0.38 + i * 0.1), w * 0.88, h * (0.38 + i * 0.1), '#7A6430', 0.2)),
      ),
    is: 'connector',
  },
  dsub: {
    draw: (_, __, p) =>
      turned(
        p,
        (w, h) =>
          can(w * 0.02, h * 0.3, w * 0.96, h * 0.16, 0.2) +
          box(w * 0.16, 0, w * 0.68, h * 0.34, { fill: BLACK, r: 0.3, ...edge }) +
          can(w * 0.2, h * 0.44, w * 0.6, h * 0.56, 0.5),
      ),
    is: 'serial',
  },
  slot: {
    draw: (w, h) =>
      box(0, 0, w, h, { fill: BLACK, r: 0.3, ...edge }) +
      (w > h
        ? box(w * 0.03, h * 0.38, w * 0.94, h * 0.24, { fill: '#050607' })
        : box(w * 0.38, h * 0.03, w * 0.24, h * 0.94, { fill: '#050607' })),
    is: 'connector',
  },
  module: { draw: module },
  shield: {
    draw: (w, h, p) => can(0, 0, w, h, 0.6) + print(w / 2, h * 0.56, p.t, Math.min(1.8, h * 0.2), '#5B646A', w * 0.8),
  },
  /** Processor with a metal lid. */
  lid: {
    draw: (w, h, p) =>
      box(0, 0, w, h, { fill: '#1D5A3C', r: 0.2, ...edge }) +
      can(w * 0.06, h * 0.06, w * 0.88, h * 0.88, 0.8, '#B4BBC0') +
      print(w / 2, h * 0.54, p.t, Math.min(2, h * 0.14), '#5B646A', w * 0.76),
  },
  /** Processor whose metal lid covers all of it: a raised square, or with `n` 2 a step at the top and the bottom. */
  cap: {
    draw: (w, h, p) =>
      box(0, 0, w, h, { fill: '#CFC9C0', r: 0.6, ...edge }) +
      (p.n === 2
        ? [0.13, 0.82]
            .map(
              (at) =>
                box(0.2, h * at, w - 0.4, h * 0.03, { fill: '#7E7A73' }) +
                box(0.2, h * (at + 0.03), w - 0.4, h * 0.02, { fill: '#F3F0EA' }),
            )
            .join('')
        : box(w * 0.07, h * 0.07, w * 0.86, h * 0.86, { fill: '#8B867E', r: 1.1 }) +
          box(w * 0.1, h * 0.1, w * 0.8, h * 0.8, { fill: '#D9D4CB', r: 0.8 }) +
          box(w * 0.12, h * 0.12, w * 0.76, 0.3, { fill: '#FFFFFF', opacity: 0.7, r: 0.15 })) +
      disc(w * 0.07 + 0.3, h * 0.07 + 0.2, 0.28, { fill: '#4A4741' }) +
      print(w / 2, h * 0.52, p.t, Math.min(1.7, h * 0.12), '#6B665E', w * 0.7),
  },
  chip: { draw: chip },
  regulator: { draw: regulator },
  inductor: {
    draw: (w, h, p) =>
      box(0, 0, w, h, { fill: p.c ?? '#3A3F43', r: Math.min(w, h) * 0.2, ...edge }) +
      (p.t
        ? print(w / 2, h / 2 + 0.5, p.t, Math.min(1.4, h * 0.3), '#AEB6BB', w * 0.8)
        : disc(w / 2, h / 2, Math.min(w, h) * 0.34, { fill: '#2A2E31', stroke: '#565D62', sw: 0.2 })),
  },
  crystal: {
    draw: (w, h) => can(0, 0, w, h, Math.min(w, h) * 0.3),
  },
  capacitor: {
    draw: (w, h) =>
      disc(w / 2, h / 2, Math.min(w, h) / 2, { fill: '#C9CFD3', ...edge }) +
      path(
        `M${(w * 0.18).toFixed(2)} ${(h * 0.78).toFixed(2)}A${(w / 2).toFixed(2)} ${(h / 2).toFixed(2)} 0 0 0 ${(w * 0.82).toFixed(2)} ${(h * 0.78).toFixed(2)}Z`,
        { fill: '#23272A' },
      ),
  },
  relay: {
    draw: (w, h, p) =>
      box(0.3, 0.5, w, h, { fill: '#000000', r: 0.5, opacity: 0.3 }) +
      box(0, 0, w, h, { fill: p.c ?? '#1F6FC4', r: 0.5, ...edge }) +
      box(0.5, 0.5, w - 1, 0.6, { fill: '#FFFFFF', opacity: 0.25, r: 0.2 }) +
      print(w / 2, h / 2 + 0.9, p.t, Math.min(2.6, h * 0.24), '#F2F6FA', w * 0.8),
  },
  coin: {
    draw: (w, h) =>
      box(0, 0, w, h, { fill: BLACK, r: 0.6, ...edge }) +
      disc(w / 2, h / 2, Math.min(w, h) * 0.46, { fill: '#C9CFD3', ...edge }) +
      label(w / 2, h / 2 + 1.4, '+', { size: 4, anchor: 'middle', color: '#7D868C' }),
    is: 'battery',
  },
  /** Antenna cut into the copper of the board: a field of a lighter colour that gets narrow toward `side`. */
  delta: {
    draw: (_, __, p) =>
      turned(p, (w, h) => {
        const at = (x: number, y: number) => `${(w * x).toFixed(2)} ${(h * y).toFixed(2)}`
        return (
          path(
            `M${at(0, 0)}H${w.toFixed(2)}V${(h * 0.1).toFixed(2)}L${at(0.62, 1)}H${(w * 0.38).toFixed(2)}L${at(0, 0.1)}Z`,
            {
              fill: p.c ?? '#1B8A58',
              stroke: '#FFFFFF',
              sw: 0.08,
            },
          ) + line(w / 2, h * 0.72, w / 2, h, GOLD, 0.35)
        )
      }),
  },
  /** Bar antenna or ceramic antenna. */
  /** `side`: where its feed goes into the board; at the bottom the track runs back under its folds. */
  antenna: {
    draw: (w, h, p) =>
      p.side === 'bottom'
        ? path(
            [1, 0.64, 0.64, 0.53, 0.53, 0.43, 0.43, 0.32, 0.32, 0.23, 0.23, 0.12, 0.12, 0.03, 0.03, 0.62]
              .map((x, i) => {
                const y = i > 13 ? 0.95 : i % 4 === 2 || i % 4 === 3 ? 0.65 : 0.06
                return `${i ? 'L' : 'M'}${(x * w).toFixed(2)} ${(y * h).toFixed(2)}`
              })
              .join(''),
            { stroke: p.c ?? GOLD, sw: 0.6 },
          )
        : p.side
          ? group(
              p.side === 'right' ? w : 0,
              0,
              `<g transform="scale(${p.side === 'right' ? -1 : 1} 1)">${path(
                `M2.4 ${h}V0.4M0.5 ${h}V0.4H4.6${each(5, (i) => {
                  const x = 4.6 + ((w - 4.9) / 4) * i
                  return i < 4
                    ? `V${i % 2 ? 0.4 : (h * 0.66).toFixed(2)}H${(x + (w - 4.9) / 4).toFixed(2)}`
                    : `V${(h * 0.86).toFixed(2)}`
                })}`,
                { stroke: p.c ?? GOLD, sw: 0.55 },
              )}</g>`,
            )
          : p.c === 'ceramic'
            ? box(0, 0, w, h, { fill: '#E8EDF0', r: 0.2, ...edge })
            : path(
                w > h
                  ? `M0.3 ${(h - 0.3).toFixed(2)}${each(Math.max(3, Math.round(w / 2.4)), (i) => {
                      const s = (w - 0.6) / Math.max(3, Math.round(w / 2.4))
                      return `V0.3H${(0.3 + (i + 0.5) * s).toFixed(2)}V${(h - 0.3).toFixed(2)}H${(0.3 + (i + 1) * s).toFixed(2)}`
                    })}`
                  : `M0.3 0.3${each(Math.max(3, Math.round(h / 2.4)), (i) => {
                      const s = (h - 0.6) / Math.max(3, Math.round(h / 2.4))
                      return `H${(w - 0.3).toFixed(2)}V${(0.3 + (i + 0.5) * s).toFixed(2)}H0.3V${(0.3 + (i + 1) * s).toFixed(2)}`
                    })}`,
                { stroke: GOLD, sw: 0.5 },
              ),
  },
  /** With `side` it is pressed from that side of the board. */
  button: {
    draw: (w, h, p) =>
      p.side
        ? turned(
            p,
            (a, b) =>
              box(0.2, -0.7, 1, b * 0.8, { fill: '#C9CFD3' }) +
              box(a - 1.2, -0.7, 1, b * 0.8, { fill: '#C9CFD3' }) +
              box(a * 0.29, b - 0.2, a * 0.42, 1.4, { fill: p.c ?? '#3A4148', r: 0.15, ...edge }) +
              box(0, 0, a, b, { fill: p.c2 ?? '#DDD8CB', r: 0.25, ...edge }) +
              box(a * 0.06, 0.2, a * 0.88, 0.25, { fill: '#FFFFFF', opacity: 0.6 }),
          )
        : can(0, 0, w, h, 0.3) +
          (Math.max(w, h) / Math.min(w, h) > 1.35
            ? box(w * 0.22, h * 0.22, w * 0.56, h * 0.56, { fill: p.c ?? BLACK, r: 0.3, ...edge })
            : disc(w / 2, h / 2, Math.min(w, h) * 0.29, { fill: p.c ?? BLACK, ...edge })),
    is: 'button',
  },
  display: {
    draw: (w, h, p, lamps) =>
      recess(0, 0, w, h, '#0B0E10', 0.6) +
      (lamps.power
        ? box(w * 0.05, h * 0.06, w * 0.9, h * 0.88, { fill: '#10243A' }) +
          line(w * 0.12, h * 0.72, w * 0.36, h * 0.5, '#3D9BFF', 0.5) +
          line(w * 0.36, h * 0.5, w * 0.58, h * 0.62, '#3D9BFF', 0.5) +
          line(w * 0.58, h * 0.62, w * 0.88, h * 0.28, '#3D9BFF', 0.5) +
          label(w * 0.12, h * 0.26, p.t ?? '', { size: Math.min(h * 0.12, 3), color: '#DCE8F5', max: w * 0.5 })
        : ''),
    is: 'display',
  },
  camera: {
    draw: (w, h) =>
      box(0, 0, w, h, { fill: '#23272A', r: 0.4, ...edge }) +
      disc(w / 2, h / 2, Math.min(w, h) * 0.38, { fill: '#0B0E10', stroke: '#4A5359', sw: 0.3 }) +
      disc(w / 2, h / 2, Math.min(w, h) * 0.18, { fill: '#1C3350' }) +
      disc(w / 2 - 0.4, h / 2 - 0.4, 0.3, { fill: '#FFFFFF', opacity: 0.7 }),
  },
  /** Compute module or another board mounted on the carrier. `side` is where its lower edge points, `n` the radius of its corners. */
  board: {
    draw: (_, __, p, lamps) =>
      turned(
        p,
        (w, h) =>
          box(0.4, 0.5, w, h, { fill: '#000000', r: 1, opacity: 0.35 }) +
          box(0, 0, w, h, { fill: p.c ?? '#0D5F38', r: p.n ?? (p.parts ? 2.5 : 1), ...edge }) +
          (p.parts
            ? p.parts.map((o) => boardPart(o, lamps)).join('')
            : box(0.4, 0.4, w - 0.8, h - 0.8, { stroke: '#FFFFFF', sw: 0.15, r: 0.8, opacity: 0.3 }) +
              label(w / 2, h / 2, p.t ?? '', { size: 2.6, anchor: 'middle', color: '#DDEBE3', max: w * 0.8 })),
      ),
  },
  /** Lettering on a mounted board, on its lower edge. */
  text: {
    draw: (w, h, p) => label(0, h, p.t ?? '', { size: h, color: p.c ?? '#E8ECEE', weight: 600, max: w }),
  },
}

export const partKinds = Object.keys(PARTS)

/** Colour lamp or flash light: white body with a round lens (`c2`) and four legs. Nobody can read it, so it stays dark. */
const rgb = (p: BoardPart) => {
  const lying = p.side === 'left' || p.side === 'right'
  const legs = [0.2, 0.8]
    .map((at) =>
      lying
        ? box(p.x - 0.6, p.y + p.h * at - 0.45, p.w + 1.2, 0.9, { fill: '#C9CFD3' })
        : box(p.x + p.w * at - 0.45, p.y - 0.6, 0.9, p.h + 1.2, { fill: '#C9CFD3' }),
    )
    .join('')
  const [cx, cy] = [p.x + p.w / 2, p.y + p.h / 2]
  return (
    legs +
    led(cx, cy, false, 'white', { w: p.w, h: p.h, off: '#EEF0EC', name: p.t }) +
    disc(cx, cy, Math.min(p.w, p.h) * 0.38, { fill: p.c2 ?? '#D9DBD0', stroke: '#A9AC9F', sw: 0.15 })
  )
}

export function boardPart(p: BoardPart, lamps: Lamps): string {
  if (p.k === 'led' && p.c === 'rgb') return rgb(p)
  if (p.k === 'led')
    return led(
      p.x + p.w / 2,
      p.y + p.h / 2,
      p.on ? lamps[p.on] : false,
      p.c && p.c in LED ? (p.c as keyof typeof LED) : 'green',
      {
        w: p.w,
        h: p.h,
        off: '#DDE2DA',
        name: p.t,
      },
    )
  const kind = PARTS[p.k]
  if (!kind) throw new Error(`unknown board part "${p.k}"`)
  const flat = kind.draw(p.w, p.h, p, lamps)
  const art = p.turn
    ? group(p.x + p.w / 2, p.y + p.h / 2, group(-p.w / 2, -p.h / 2, flat), p.turn)
    : group(p.x, p.y, flat)
  return kind.is ? part(kind.is, art, p.t) : art
}

/**
 * `soldered` is a header fitted from below: its joints show on top. `screw` is the screw of a terminal.
 * `castellated` pads run from their hole to half a hole at the edge of the board; those for ground are square.
 */
export type RowStyle = 'header' | 'socket' | 'pads' | 'bare' | 'soldered' | 'edge' | 'screw' | 'castellated' | 'tinned'

/** What a contact is called when a person points at it. */
export const pinTitle = (p: Pin) => `${p.name}${p.address && p.address !== p.name ? ` (${p.address})` : ''}`

/** One contact with a name a person can point at. */
export function pin(p: Pin, x: number, y: number, style: RowStyle = 'header', first = false): string {
  const name = pinTitle(p)
  if (style === 'soldered')
    return part(
      'pin',
      disc(x, y, 0.88, { fill: '#8E979D' }) +
        disc(x, y, 0.74, { fill: '#C3C9CD' }) +
        box(x - 0.32, y - 0.32, 0.64, 0.64, { fill: '#F1F4F5', stroke: '#6E787E', sw: 0.1 }),
      name,
    )
  if (style === 'screw')
    return part(
      'pin',
      disc(x, y, 1.5, { fill: '#0F1214', opacity: 0.55 }) +
        disc(x, y, 1.25, { fill: '#C9CFD3', stroke: '#000000', sw: 0.12 }) +
        line(x - 0.85, y + 0.45, x + 0.85, y - 0.45, '#4A5359', 0.36),
      name,
    )
  const metal = p.kind === 'unused' ? '#8E979D' : GOLD
  const ring =
    style === 'pads' || first
      ? box(x - 0.8, y - 0.8, 1.6, 1.6, { fill: metal, r: first ? 0.1 : 0.8 })
      : disc(x, y, 0.85, { fill: metal })
  const inner =
    style === 'header'
      ? box(x - 0.32, y - 0.32, 0.64, 0.64, { fill: '#F3DFA2', stroke: '#6E5A26', sw: 0.12 })
      : disc(x, y, 0.48, { fill: style === 'socket' ? '#0A0C0D' : '#1A1D20' })
  return part('pin', ring + inner, name)
}

/** Pad from the hole of a pin to the edge of the board; a column (`upright`) reaches to the left or right one. "tinned" ones are silver. */
function castellated(
  p: Pin & { x: number; y: number },
  board: { x: number; y: number; w: number; h: number },
  upright: boolean,
  metal: string,
) {
  const ways = [p.x - board.x, p.y - board.y, board.x + board.w - p.x, board.y + board.h - p.y]
  const gap = Math.min(...ways.filter((_, i) => (i % 2 === 0) === upright))
  const inner = p.kind === 'ground' ? 'H0.95V0.8' : 'H0.15A0.8 0.8 0 0 1 0.15 0.8'
  const art =
    path(`M${(-gap).toFixed(2)} -0.8${inner}H${(-gap).toFixed(2)}Z`, { fill: metal }) +
    path(`M${(-gap).toFixed(2)} -0.5A0.5 0.5 0 0 1 ${(-gap).toFixed(2)} 0.5Z`, { fill: '#1A1D20' }) +
    disc(0, 0, 0.5, { fill: '#1A1D20' })
  return part('pin', group(p.x, p.y, art, ways.indexOf(gap) * 90), pinTitle(p))
}

/** All contacts of a row, with the plastic strip that a fitted header has. */
export function pinRow(row: PinRow, style: RowStyle, board?: { x: number; y: number; w: number; h: number }): string {
  const placed = row.pins.filter((p) => p.x != null && p.y != null) as (Pin & { x: number; y: number })[]
  if (!placed.length) return ''
  const xs = placed.map((p) => p.x)
  const ys = placed.map((p) => p.y)
  const [x0, y0, x1, y1] = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)]
  if ((style === 'castellated' || style === 'tinned') && board)
    return placed.map((p) => castellated(p, board, y1 - y0 > x1 - x0, style === 'tinned' ? '#C9CFD3' : GOLD)).join('')
  const strip =
    style === 'header' || style === 'socket'
      ? box(x0 - 1.27, y0 - 1.27, x1 - x0 + 2.54, y1 - y0 + 2.54, { fill: BLACK, r: 0.25, stroke: '#3A4145', sw: 0.15 })
      : ''
  // Pads with half a hole at the edge, as modules have them that are soldered onto another board.
  if (style === 'edge') {
    // One row around the whole board: the pads reach inward from its outline.
    if (x1 - x0 > 3 && y1 - y0 > 3)
      return placed
        .map((p) => {
          const upright = p.x < x0 + 0.1 || p.x > x1 - 0.1
          const [w, h] = upright ? [1.1, 0.62] : [0.62, 1.1]
          const x = upright ? (p.x < x0 + 0.1 ? p.x : p.x - w) : p.x - w / 2
          const y = upright ? p.y - h / 2 : p.y < y0 + 0.1 ? p.y : p.y - h
          return part(
            'pin',
            box(x, y, w, h, { fill: p.kind === 'unused' ? '#8E979D' : GOLD }) +
              disc(p.x, p.y, 0.2, { fill: '#1A1D20' }),
            pinTitle(p),
          )
        })
        .join('')
    const lying = y1 - y0 < x1 - x0
    return placed
      .map((p) =>
        part(
          'pin',
          box(p.x - (lying ? 0.45 : 0.75), p.y - (lying ? 0.75 : 0.45), lying ? 0.9 : 1.5, lying ? 1.5 : 0.9, {
            fill: GOLD,
          }) + disc(p.x, p.y, 0.27, { fill: '#1A1D20' }),
          pinTitle(p),
        ),
      )
      .join('')
  }
  return strip + placed.map((p) => pin(p, p.x, p.y, style, p.number === 1)).join('')
}
