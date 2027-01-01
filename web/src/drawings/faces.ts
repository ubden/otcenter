/**
 * The sides of a device that its front does not show, and what lies under the covers of its front.
 * Drawn from the places in `technical`, with the measures of the device.
 */
import type { Model } from '../api/types/Model.ts'
import type { At, Face, Socket, Turn } from '../technical/types.ts'
import {
  box,
  button,
  contact,
  disc,
  dsub,
  each,
  group,
  housing,
  label,
  line,
  path,
  recess,
  rj45,
  screw,
  terminals,
  usb,
  vents,
} from './kit.ts'

/** What this drawing has to know of a connection. */
export interface Placed {
  id: string
  label: string
  is?: string
  socket: Socket
  /** Left out where nobody knows it; then it is not drawn. */
  face?: Face
  at?: At
  turned?: Turn
  pitch?: number
  covered?: boolean
  /** Comes with a part that is bought separately. */
  optional?: boolean
  rows: { name: string }[][]
}

export interface FaceSize {
  w: number
  h: number
  /** The library has no depth for this model, so a usual one is drawn. */
  guessed: boolean
}

const isPanel = (m: Pick<Model, 'screen'>) => !!m.screen
/** A panel in a door; controllers and boards with a display and panels for the hand have no frame around them. */
const inDoor = (m: Model) => isPanel(m) && !/^(siemens\.(logo|mobile-panels)|norvi|m5stack|lilygo)/.test(m.id)

/** Makers and families whose devices hang on a rail; boards, sensors and plugs do not. */
const RAIL =
  /^(abb|delta|fatek|generic\.(?!zigbee)|industrial-shields|kunbus|ls|mitsubishi|norvi|omron|rockwell|schneider|sfera-labs|siemens(?!\.(key-panels|mobile-panels))|weintek|nous\.(zigbee-)?din|onlogic|seeed\.recomputer|shelly\.pro|sonoff\.(4ch|pow|th)|waveshare)\b/

/** Round from the front and from behind. */
const ROUND = /^m5stack\.dial\./

/** Modules of these families hang in a rack, on a base unit or on a rail of the maker instead. */
const RACKED =
  /^(abb\.ac500-s|delta\.ah500|ls\.(xgk|xgi|xgr|master-k\.k[23]00s|glofa-gm\.gm\d[\w-]*)|mitsubishi\.(a|q|iq-r|mx-r)|omron\.(cs1|ny)|rockwell\.(plc-5|slc-500|controllogix|guardlogix)|schneider\.(m340|m580|premium|quantum)|siemens\.(s7-300|s7-400|s7-1500(-rh)?|s7-1500-software-controller\.ipc427e-cpu-1507s))(\.|$)/

/** Width and height of a side as one sees it. */
export function faceSize(model: Pick<Model, 'size' | 'screen'>, face: Face): FaceSize {
  const { width, height, depth } = model.size
  const deep = depth ?? (isPanel(model) ? 50 : 70)
  const guessed = depth === null || depth === undefined
  if (face === 'front' || face === 'back') return { w: width, h: height, guessed: false }
  if (face === 'top' || face === 'bottom') return { w: width, h: deep, guessed }
  return { w: deep, h: height, guessed }
}

/** Width and height of a socket that lies, without its name. */
const SOCKET: Record<Socket, [number, number]> = {
  rj45: [14, 12],
  rj11: [11, 10],
  rj9: [9, 9],
  m12: [14, 14],
  db9_female: [31, 12.5],
  db9_male: [31, 12.5],
  db15_female: [39, 12.5],
  db25_female: [53, 12.5],
  db25_male: [53, 12.5],
  mini_din: [11, 11],
  usb_a: [13, 5.8],
  usb_b: [12, 11],
  usb_mini: [7.8, 4],
  usb_micro: [7.4, 2.9],
  usb_c: [9, 3.4],
  hdmi: [15, 5.5],
  dvi: [37, 11],
  vga: [31, 12.5],
  displayport: [16, 5],
  audio: [7, 7],
  dc_jack: [9, 9],
  sd: [26, 3.4],
  micro_sd: [13, 2.4],
  cf: [44, 4],
  fiber: [13, 10],
  terminals: [0, 8],
  header: [0, 5],
  board: [28, 9],
  stud: [8, 8],
  battery: [22, 14],
  switch: [10, 4.5],
  button: [4.2, 4.2],
  dial: [10, 10],
  antenna: [8, 8],
  outlet: [39, 39],
  mains_plug: [37, 37],
}

const ROW = 8
const longest = (c: Placed) => Math.max(1, ...c.rows.map((r) => r.length))
const strip = (s: Socket) => s === 'terminals' || s === 'header'

/** A small supply or battery plug of which no document names the contacts. Behind a cover of the back lies a wide one. */
const plain = (c: Placed) =>
  c.socket === 'header' &&
  !c.rows.length &&
  (c.is === 'power' || c.is === 'battery') &&
  !(c.face === 'back' && c.covered) &&
  c.face !== 'left' &&
  c.face !== 'right'
/** A connector of which no document names the contacts, such as the one to a rack. */
const unnamed = (c: Placed) =>
  c.socket === 'header' &&
  !c.rows.length &&
  (c.face === 'left' ||
    c.face === 'right' ||
    (c.face === 'back' && !!c.covered) ||
    (c.is !== 'power' && c.is !== 'battery' && (c.face !== 'front' || !!c.covered)))

/** The size on the drawing; a strip is squeezed to the `room` it has. */
function sizeOf(c: Placed, room: number): { w: number; h: number; pitch: number } {
  const [w, h] = SOCKET[c.socket]
  if (!strip(c.socket)) return { w, h, pitch: 0 }
  if (unnamed(c)) return { w: Math.min(16, room), h: 5.4, pitch: 0 }
  if (plain(c)) return { w: Math.min(9, room), h: 5.4, pitch: 0 }
  const usual = c.pitch ?? (c.socket === 'header' ? 2.54 : 5.08)
  const pitch = Math.min(usual, room / longest(c))
  // A plug with many rows, such as the front connector of a module, is as close downwards as it is across.
  const high = c.socket === 'header' ? 2.54 : c.rows.length > 12 ? pitch : Math.min(ROW, Math.max(3.4, pitch * 1.7))
  return { w: longest(c) * pitch, h: Math.max(1, c.rows.length) * high, pitch }
}

/** Round sockets are drawn with their contacts in place only where a document shows the rows. */
export const knowsPlaces = (c: { socket: Socket; rows: unknown[] }) =>
  c.socket !== 'm12' && (c.socket !== 'mini_din' || c.rows.length > 1)

/** Some sockets are only a few words: a hole in a metal frame. */
const hole = (w: number, h: number, inner: string) =>
  box(0, 0, w, h, { fill: '#B4BBC0', r: 0.6, stroke: '#000000', sw: 0.25 }) + inner

function art(c: Placed, w: number, h: number, pitch: number, ink: string): string {
  const name = (i: number) => c.rows.flat()[i]?.name ?? ''
  switch (c.socket) {
    case 'rj45':
      return rj45(0, 0, {})
    case 'rj11':
      return hole(
        w,
        h,
        box(1.4, 1.4, w - 2.8, h - 4, { fill: '#0C0F11' }) +
          each(6, (i) => contact(i, box(2.6 + i * 1.05, 1.6, 0.5, 2.2, { fill: '#C9A24A' }))),
      )
    case 'rj9':
      return hole(
        w,
        h,
        box(1, 1.4, w - 2, h - 4, { fill: '#0C0F11' }) +
          each(4, (i) => contact(i, box(2.45 + i * 1.2, 1.6, 0.5, 2.2, { fill: '#C9A24A' }))),
      )
    case 'm12':
      return (
        disc(7, 7, 7, { fill: '#AEB6BB', stroke: '#000000', sw: 0.25 }) +
        disc(7, 7, 5.2, { fill: '#1A1F23' }) +
        c.rows
          .flat()
          .map((_, i, all) => {
            // Where each number sits depends on the coding, so none of these is said to be contact 1.
            const a = (i / all.length) * 2 * Math.PI - Math.PI * 0.75
            return disc(7 + Math.cos(a) * 2.8, 7 + Math.sin(a) * 2.8, 0.75, { fill: '#D9C27A' })
          })
          .join('')
      )
    case 'db9_female':
    case 'db9_male':
      return dsub(0, 0, 9, { male: c.socket === 'db9_male' })
    case 'db15_female':
      return dsub(0, 0, 15)
    case 'vga':
      // Three rows of five, the first contact on the upper right.
      return (
        box(0, 0, w, h, { fill: '#AEB6BB', r: 0.8, stroke: '#000000', sw: 0.25 }) +
        path('M7.4 1.9H23.6L22 10.6H9Z', { fill: '#23292D', stroke: '#7E878D', sw: 0.5 }) +
        each(15, (i) =>
          contact(i, disc(19.9 - (i % 5) * 2.2, 3.9 + Math.floor(i / 5) * 2.35, 0.55, { fill: '#07090A' })),
        ) +
        each(2, (i) => disc(i ? w - 3.3 : 3.3, h / 2, 1.7, { fill: '#8C959B', stroke: '#000000', sw: 0.2 }))
      )
    case 'db25_female':
    case 'db25_male':
      return dsub(0, 0, 25, { male: c.socket === 'db25_male' })
    case 'mini_din': {
      const n = Math.max(1, c.rows.flat().length)
      const pin = (x: number, y: number) => disc(5.5 + x, 5.5 + y, 0.55, { fill: '#D9C27A' })
      let at = 0
      return (
        disc(5.5, 5.5, 5.5, { fill: '#8C959B', stroke: '#000000', sw: 0.25 }) +
        disc(5.5, 5.5, 4.4, { fill: '#15191C' }) +
        (knowsPlaces(c)
          ? c.rows
              .map((row, r) =>
                row
                  .map((_, i) =>
                    contact(at++, pin((i - (row.length - 1) / 2) * 1.9, (r - (c.rows.length - 1) / 2) * 1.9)),
                  )
                  .join(''),
              )
              .join('')
          : each(n, (i) => {
              const a = (i / n) * 2 * Math.PI + Math.PI / 2
              return pin(Math.cos(a) * 2.7, Math.sin(a) * 2.7)
            }))
      )
    }
    case 'usb_a':
      return usb(0, 0, 'a')
    case 'usb_b':
      return usb(0, 0, 'b')
    case 'usb_mini':
      return usb(0, 0, 'mini')
    case 'usb_micro':
      return usb(0, 0, 'micro')
    case 'usb_c':
      return usb(0, 0, 'c')
    case 'hdmi':
    case 'displayport':
      return hole(
        w,
        h,
        path(`M1 1H${w - 1}V${h * 0.55}L${w - 2.4} ${h - 1}H2.4L1 ${h * 0.55}Z`, { fill: '#0C0F11' }) +
          box(3, h * 0.42, w - 6, 0.8, { fill: '#DDE2E5' }),
      )
    case 'dvi':
      return hole(
        w,
        h,
        box(5, 1.6, w - 10, h - 3.2, { fill: '#F1F3F4', r: 1 }) +
          each(24, (i) => contact(i, disc(8 + (i % 8) * 2, 3 + Math.floor(i / 8) * 2.4, 0.45, { fill: '#30383D' }))) +
          // The contacts for an analog signal are only there where the list has them.
          (c.rows.flat().length > 24
            ? each(4, (i) =>
                contact(24 + i, disc(25.6 + (i % 2) * 3, 3.6 + Math.floor(i / 2) * 3.6, 0.45, { fill: '#30383D' })),
              ) + contact(28, box(25, 5.2, 4.4, 0.6, { fill: '#30383D' }))
            : ''),
      )
    case 'audio':
      return (
        disc(3.5, 3.5, 3.5, { fill: '#8C959B', stroke: '#000000', sw: 0.25 }) + disc(3.5, 3.5, 1.8, { fill: '#0A0D0E' })
      )
    case 'dc_jack':
      // The pin in the middle and the spring for the sleeve, in the order of the rows.
      return (
        disc(4.5, 4.5, 4.5, { fill: '#20262A', stroke: '#8C959B', sw: 0.3 }) +
        disc(4.5, 4.5, 2.9, { fill: '#07090A' }) +
        contact(1, box(3.2, 6.5, 2.6, 0.9, { fill: '#8C959B', r: 0.2 })) +
        contact(0, disc(4.5, 4.5, 1.05, { fill: '#D5DADD', stroke: '#000000', sw: 0.1 }))
      )
    case 'sd':
    case 'micro_sd':
    case 'cf':
      return (
        box(0, 0, w, h, { fill: '#0C0F11', r: 0.5, stroke: '#8A939A', sw: 0.3 }) +
        box(w * 0.34, h * 0.35, w * 0.32, h * 0.3, { fill: '#3B4349' })
      )
    case 'fiber':
      return hole(
        w,
        h,
        each(
          2,
          (i) =>
            box(1.4 + i * 5.4, 2, 4.6, h - 4, { fill: '#15191C', r: 0.3 }) +
            contact(i, disc(3.7 + i * 5.4, h / 2, 1, { fill: '#7FA3BA' })),
        ),
      )
    case 'terminals': {
      const high = h / Math.max(1, c.rows.length)
      const most = longest(c)
      let before = 0
      return c.rows
        .map((row, r) => {
          const from = before
          before += row.length
          // The numbers of the contacts go on from row to row.
          // Two rows of which one has a contact more are staggered by half a contact.
          return terminals(most - row.length === 1 ? pitch / 2 : 0, r * high, row.length, {
            pitch,
            height: high,
            type: pitch < 4 ? 'plug' : 'screw',
            // Between two rows there is no room for names.
            names: r && r < c.rows.length - 1 ? undefined : row.map((x) => x.name),
            nameSide: r ? 'bottom' : 'top',
            nameColor: ink,
            fitNames: true,
          }).replace(/data-contact="(\d+)"/g, (_, i) => `data-contact="${Number(i) + from}"`)
        })
        .join('')
    }
    case 'header': {
      if (plain(c))
        return (
          box(0, 0, w, h, { fill: '#1B2125', r: 0.7, stroke: '#7D868C', sw: 0.25 }) +
          box(1, 1.1, w - 2, h - 2.2, { fill: '#07090A', r: 0.4 }) +
          box(w / 2 - 1.1, h - 0.9, 2.2, 0.9, { fill: '#7D868C', r: 0.2 })
        )
      if (unnamed(c)) {
        const pins = Math.floor((w - 1) / 1.8)
        return (
          box(0, 0, w, h, { fill: '#0C0F11', r: 0.5, stroke: '#4A535A', sw: 0.25 }) +
          each(pins * 2, (i) =>
            box((w - pins * 1.8) / 2 + (i % pins) * 1.8 + 0.5, i < pins ? 1.3 : 3.3, 0.8, 0.8, { fill: '#C9A24A' }),
          )
        )
      }
      let before = 0
      return (
        box(-0.4, -0.4, w + 0.8, h + 0.8, { fill: '#15191C', r: 0.3, stroke: '#3A4145', sw: 0.2 }) +
        c.rows
          .map((row, r) => {
            const from = before
            before += row.length
            return each(row.length, (i) =>
              contact(from + i, box((i + 0.5) * pitch - 0.35, (r + 0.5) * 2.54 - 0.35, 0.7, 0.7, { fill: '#E0C06A' })),
            )
          })
          .join('')
      )
    }
    case 'board':
      return (
        recess(0, 0, w, h, '#1E2428', 1) +
        each(15, (i) => box((w - 14 * 1.65 - 0.8) / 2 + i * 1.65, h * 0.35, 0.8, h * 0.3, { fill: '#C9A24A' }))
      )
    case 'stud':
      return disc(4, 4, 4, { fill: '#8C959B', stroke: '#000000', sw: 0.25 }) + contact(0, screw(4, 4, 2.6))
    case 'battery':
      return (
        recess(0, 0, w, h, '#1E2428', 1) +
        disc(w / 2, h / 2, h * 0.4, { fill: '#C3C9CD', stroke: '#000000', sw: 0.2 }) +
        label(w / 2, h / 2 + 1.5, '+', { size: 4.5, anchor: 'middle', color: '#39424A' })
      )
    case 'switch':
      return (
        box(0, 0, w, h, { fill: '#0E1214', r: 0.4, stroke: '#8A939A', sw: 0.25 }) +
        box(0.4, 0.4, w * 0.42, h - 0.8, { fill: '#E3E6E8', r: 0.3 })
      )
    case 'button':
      return (
        disc(3, 3, 3, { fill: '#0E1214', stroke: '#8A939A', sw: 0.25 }) +
        disc(3, 3, 2.1, { fill: '#C9CED1', stroke: '#5B646B', sw: 0.2 })
      )
    case 'dial':
      return (
        disc(5, 5, 5, { fill: '#1B2024' }) +
        disc(5, 5, 4.3, { fill: '#D9DDE0', stroke: '#000000', sw: 0.2 }) +
        box(4.4, 1.2, 1.2, 7.6, { fill: '#2B3237', r: 0.2 })
      )
    case 'antenna':
      return (
        disc(4, 4, 4, { fill: '#C9A24A', stroke: '#000000', sw: 0.25 }) +
        disc(4, 4, 2.4, { fill: '#F1E3B4' }) +
        disc(4, 4, 0.8, { fill: '#15191C' })
      )
    case 'outlet':
      return (
        disc(19.5, 19.5, 19.5, { fill: '#DDE0E1', stroke: '#20272C', sw: 0.25 }) +
        disc(19.5, 19.5, 18, { fill: '#C6CCCF', stroke: '#20272C', sw: 0.2 }) +
        contact(0, disc(10, 19.5, 2.75, { fill: '#0C0F11', stroke: '#8C9499', sw: 0.35 })) +
        contact(
          1,
          each(2, (i) => box(18, i ? 33 : 1.8, 3, 4.2, { fill: '#8C959B', r: 0.3, stroke: '#000000', sw: 0.2 })),
        ) +
        contact(2, disc(29, 19.5, 2.75, { fill: '#0C0F11', stroke: '#8C9499', sw: 0.35 }))
      )
    case 'mains_plug':
      // Seen from the wall: two pins, the earth in the clips above and below and in the hole for a French socket.
      return (
        disc(18.5, 18.5, 18.5, { fill: '#E3E6E8', stroke: '#20272C', sw: 0.25 }) +
        disc(18.5, 18.5, 16.6, { fill: '#F3F4F5', stroke: '#A5AEB5', sw: 0.2 }) +
        contact(0, disc(9, 18.5, 2.4, { fill: '#D2D7DA', stroke: '#3C4549', sw: 0.3 })) +
        contact(
          1,
          each(2, (i) => box(15.5, i ? 32.4 : 0.6, 6, 4, { fill: '#B4A06A', r: 0.4, stroke: '#3C4549', sw: 0.2 })) +
            disc(18.5, 26.5, 2.5, { fill: '#30383D', stroke: '#8C9499', sw: 0.3 }),
        ) +
        contact(2, disc(28, 18.5, 2.4, { fill: '#D2D7DA', stroke: '#3C4549', sw: 0.3 }))
      )
    default:
      return name(0)
  }
}

/** Upright on the drawing, as a document says or because a slot for a card is too long for the side of a panel. */
const quarter = (c: Placed) => c.turned === true || c.turned === 'left'
const isUpright = (c: Placed, size: { w: number }) =>
  quarter(c) ||
  ((c.face === 'left' || c.face === 'right') &&
    (c.socket === 'sd' || c.socket === 'cf') &&
    !(c.at && 'edge' in c.at) &&
    SOCKET[c.socket][0] > size.w * 0.6)

/** The widest part of a side that is free from top to bottom: where it begins and how long it is. */
function clearing(taken: { x: number; w: number }[], size: { w: number }, waiting: Placed[]): [number, number] {
  let best: [number, number] = [0, 0]
  let from = 0
  for (const t of [...taken].sort((a, b) => a.x - b.x)) {
    if (t.x - from > best[1]) best = [from, t.x - from]
    from = Math.max(from, t.x + t.w)
  }
  if (size.w - from > best[1]) best = [from, size.w - from]
  const needed = Math.max(0, ...waiting.map((c) => (strip(c.socket) ? 20 : sizeOf(c, 20).w))) + 8
  return best[1] >= needed ? best : [0, size.w]
}

/** Where everything stands on a side: places that are known, edges, and the rest in rows. */
export function layout(
  list: Placed[],
  size: { w: number; h: number },
): Map<string, { x: number; y: number; w: number; h: number; pitch: number }> {
  const out = new Map<string, { x: number; y: number; w: number; h: number; pitch: number }>()
  const GAP = 6
  const room = size.w - 8
  const spread = (all: Placed[], at: 'row' | 'top' | 'bottom' | 'left' | 'right') => {
    const upright = at === 'left' || at === 'right'
    // What has no place of its own keeps clear of what has one.
    const [start, length] = at === 'row' ? clearing([...out.values()], size, all) : [0, upright ? size.h : size.w]
    const measured = all.map((c) => {
      const s = sizeOf(c, length - 8)
      return at === 'row' && isUpright(c, size) ? { c, w: s.h, h: s.w, pitch: s.pitch } : { c, ...s }
    })
    // Rows are filled one after the other, so nothing leaves the side.
    const rows: (typeof measured)[] = [[]]
    let used = 0
    for (const m of measured) {
      const long = m.w + GAP
      if (rows.at(-1)!.length && used + long > length - 2) {
        rows.push([])
        used = 0
      }
      rows.at(-1)!.push(m)
      used += long
    }
    const highs = rows.map((r) => Math.max(0, ...r.map((m) => m.h)) + 5)
    const total = highs.reduce((a, b) => a + b, 0)
    // Room for a name above, unless the side is so thin that the sockets would leave it.
    const spare = size.h - (total - 5)
    let across = at === 'row' ? Math.max(Math.min(4, Math.max(0.5, spare / 2)), (size.h - total) / 2 + 2) : 5
    for (const [i, r] of rows.entries()) {
      const wide = r.reduce((sum, m) => sum + m.w, 0)
      const gap = Math.max(2, Math.min(18, (length - wide) / (r.length + 1)))
      let along = start + (length - wide - gap * (r.length - 1)) / 2
      for (const m of r) {
        const y = at === 'bottom' ? size.h - across - m.h : across
        if (upright)
          out.set(m.c.id, {
            x: at === 'left' ? across : size.w - across - m.h,
            y: along,
            w: m.h,
            h: m.w,
            pitch: m.pitch,
          })
        else out.set(m.c.id, { x: along, y, w: m.w, h: m.h, pitch: m.pitch })
        along += m.w + gap
      }
      across += highs[i]!
    }
  }
  const free: Placed[] = []
  for (const c of list) {
    if (c.at && 'x' in c.at) {
      const upright = isUpright(c, size)
      const s = sizeOf(c, upright ? size.h - 8 : room)
      const [w, h] = upright ? [s.h, s.w] : [s.w, s.h]
      // A symbol may be larger than the real socket; it stays on the side all the same.
      const within = (middle: number, long: number, side: number) =>
        long + 1 > side ? (side - long) / 2 : Math.min(Math.max(middle - long / 2, 0.5), side - long - 0.5)
      out.set(c.id, { x: within(c.at.x, w, size.w), y: within(c.at.y, h, size.h), w, h, pitch: s.pitch })
    } else if (!c.at) free.push(c)
  }
  // Blocks of several rows are drawn flatter where the next one would lie under them.
  const blocks = list.filter((c) => strip(c.socket) && c.rows.length > 1 && !quarter(c) && c.at && 'x' in c.at)
  const usual = new Map(out)
  for (const c of blocks) {
    const p = usual.get(c.id)!
    const middle = p.y + p.h / 2
    let h = p.h
    for (const [id, o] of usual) {
      if (id === c.id || o.x >= p.x + p.w || p.x >= o.x + o.w) continue
      const apart = Math.abs(o.y + o.h / 2 - middle)
      const both = p.h + o.h
      // Between two blocks there are the names of both.
      if (both / 2 > apart - 7) h = Math.min(h, (p.h / both) * 2 * Math.max(0, apart - 7))
    }
    h = Math.max(h, c.rows.length * 2.6)
    out.set(c.id, { ...p, y: middle - h / 2, h })
  }
  for (const edge of ['top', 'bottom', 'left', 'right'] as const) {
    const own = list.filter((c) => c.at && 'edge' in c.at && c.at.edge === edge)
    if (own.length) spread(own, edge)
  }
  if (free.length) spread(free, 'row')
  return out
}

interface Spot {
  x: number
  y: number
  w: number
  h: number
}

const meet = (a: Spot, b: Spot) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h

/** How much of `a` lies on `b`, in square millimetres. */
const shared = (a: Spot, b: Spot) =>
  Math.max(0, Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)) *
  Math.max(0, Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y))

/** Where the names of the sockets are printed: above, or where that is free when another socket lies there. */
export function namesOf(
  list: Placed[],
  places: ReturnType<typeof layout>,
  size: { w: number; h: number },
): Map<string, { x: number; y: number; anchor: 'start' | 'middle' | 'end'; max: number; letters: number; spot: Spot }> {
  const out: ReturnType<typeof namesOf> = new Map()
  // The side of a small device has small print.
  const letters = Math.min(2.6, Math.max(1.2, Math.min(size.w, size.h) * 0.14))
  const k = letters / 2.6
  for (const c of list) {
    const p = places.get(c.id)
    if (!p || !c.label) continue
    // The names of terminals stand where the name of the strip would be; an upright strip has them at its sides.
    const off = c.socket === 'terminals' ? 2.8 : 0
    const aside = off && quarter(c) ? 2.8 : 0
    const long = c.label.length * 1.9 * k
    const max = Math.max(p.w + 8, 14)
    const wide = Math.min(long, max)
    // On the front, where names stay above or below, a long one at the edge moves inwards to stay on the device.
    const edge = c.face === 'front' ? Math.min(wide / 2 + 0.8, size.w / 2) : 0
    const middle = Math.min(Math.max(p.x + p.w / 2, edge), size.w - edge)
    const middleLine = p.y + p.h / 2 + 0.9 * k
    const over = (y: number) => ({
      x: middle,
      y,
      anchor: 'middle' as const,
      max,
      letters,
      spot: { x: middle - wide / 2, y: y - 2 * k, w: wide, h: 2.2 * k },
    })
    const beside = (x: number, anchor: 'start' | 'end', level = middleLine) => {
      // On a narrow side a name may be smaller.
      const part = ((anchor === 'start' ? size.w - x : x) - 0.5) / long
      const smaller = part < 1 && part > 0.55 ? part : 1
      const w = long * smaller
      const spot = { x: anchor === 'start' ? x : x - w, y: level - 2 * k, w, h: 2.2 * k }
      return { x, y: level, anchor, max: w, letters: letters * smaller, spot }
    }
    const above = over(p.y - 1.3 - off)
    const below = over(p.y + p.h + 1.2 + 1.8 * k + off)
    const right = beside(p.x + p.w + 1.6 + aside, 'start')
    const left = beside(p.x - 1.6 - aside, 'end')
    const others = list.flatMap((o) => {
      const at = o.id !== c.id && places.get(o.id)
      if (!at) return []
      // Above and below terminals stand the names of the contacts, beside them when the strip is upright.
      if (o.socket !== 'terminals') return at
      return quarter(o) ? { ...at, x: at.x - 2.6, w: at.w + 5.2 } : { ...at, y: at.y - 2.6, h: at.h + 5.2 }
    })
    // Sockets that stand close below each other carry their names on the same side.
    const reach = { x: p.x, y: p.y - 4 - off, w: p.w, h: p.h + 8 + 2 * off }
    // Beside what lies under a cover of the front there is more to see, so its name stays above or below.
    const order =
      c.face !== 'front' && others.some((o) => meet(reach, o))
        ? [right, left, above, below]
        : [above, below, right, left]
    // Along a tall one there is more than one height for it.
    for (let d = 2; d < p.h / 2 - k; d += 2)
      for (const level of [middleLine + d, middleLine - d])
        order.push(beside(p.x + p.w + 1.6 + aside, 'start', level), beside(p.x - 1.6 - aside, 'end', level))
    const taken = [...others, ...[...out.values()].map((n) => n.spot)]
    const isFree = ({ spot: s }: (typeof order)[number]) =>
      s.x >= 0.5 &&
      s.y >= 0.5 &&
      s.x + s.w <= size.w - 0.5 &&
      s.y + s.h <= size.h - 0.5 &&
      !taken.some((o) => meet(s, o))
    // Where nothing is free, the place that hides least.
    const hides = ({ spot: s }: (typeof order)[number]) =>
      s.w * s.h -
      shared(s, { x: 0.5, y: 0.5, w: size.w - 1, h: size.h - 1 }) +
      taken.reduce((sum, o) => sum + shared(s, o), 0)
    out.set(c.id, order.find(isFree) ?? order.reduce((best, o) => (hides(o) < hides(best) ? o : best)))
  }
  return out
}

/** Sockets and terminals as groups that carry the id of their connection. */
export function drawConnections(list: Placed[], size: { w: number; h: number }, ink = '#E6EAEC'): string {
  const places = layout(list, size)
  const names = namesOf(list, places, size)
  const grounds: string[] = []
  const sockets = list.map((c) => {
    const p = places.get(c.id)
    if (!p) return ''
    const stands = isUpright(c, size) || (c.at && 'edge' in c.at && (c.at.edge === 'left' || c.at.edge === 'right'))
    const [w, h] = stands ? [p.h, p.w] : [p.w, p.h]
    const socket = art(c, w, h, p.pitch, c.covered || (c.optional && c.face === 'front') ? '#E6EAEC' : ink)
    const off = c.socket === 'terminals' ? 2.8 : 0
    const name = names.get(c.id)
    const print = name?.spot ?? p
    // No larger than the socket, the names of its contacts and its own name, or it would hide what is beside it.
    const aside = 1.2 + (stands ? off : 0)
    const along = 1.2 + (stands ? 0 : off)
    const hole = {
      x: Math.max(Math.min(p.x - aside, print.x - 0.8), 0.4),
      y: Math.max(Math.min(p.y - along, print.y - 0.8), 0.4),
      right: Math.min(Math.max(p.x + p.w + aside, print.x + print.w + 0.8), size.w - 0.4),
      low: Math.min(Math.max(p.y + p.h + along, print.y + print.h + 0.8), size.h - 0.4),
    }
    // The front is as it is delivered, with its covers closed; the page shows the rest when it is asked for it.
    const hidden = c.face === 'front' && (!!c.covered || !!c.optional)
    const lid = (content: string) => (hidden ? `<g data-lid="${c.id}">${content}</g>` : content)
    // What lies under a cover is darker than the body. All of that comes first, or it would hide a socket beside it.
    if (c.covered || hidden)
      grounds.push(
        lid(box(hole.x, hole.y, hole.right - hole.x, hole.low - hole.y, { fill: '#171C1F', r: 1.2, opacity: 0.96 })),
      )
    const put = !stands
      ? c.turned === 'over'
        ? group(p.x + p.w, p.y + p.h, socket, 180)
        : group(p.x, p.y, socket)
      : c.turned === 'left'
        ? group(p.x, p.y + p.h, socket, -90)
        : group(p.x + p.w, p.y, socket, 90)
    return lid(
      `<g data-conn="${c.id}">${put}</g>` +
        (name
          ? label(name.x, name.y, c.label, {
              size: name.letters,
              anchor: name.anchor,
              color: c.covered || hidden ? '#E6EAEC' : ink,
              weight: 600,
              max: name.max,
            })
          : ''),
    )
  })
  return grounds.join('') + sockets.join('')
}

/** The area of the rectangle around an outline, whose commands all count from the corner of the drawing. */
function spread(outline: string): number {
  const x: number[] = []
  const y: number[] = []
  for (const [, way, rest] of outline.matchAll(/([A-Z])([^A-Z]*)/g)) {
    const all = rest!.match(/-?[\d.]+/g)?.map(Number) ?? []
    if (way === 'H') x.push(...all)
    else if (way === 'V') y.push(...all)
    // Of an arc only its end is a point.
    else for (const [i, at] of (way === 'A' ? all.slice(-2) : all).entries()) (i % 2 ? y : x).push(at)
  }
  return (Math.max(...x) - Math.min(...x)) * (Math.max(...y) - Math.min(...y))
}

/** The colour of the body: that of the largest part of the front. */
export function bodyColor(front: string): string {
  let most = 0
  let color = '#4A535A'
  for (const [all, w, h, fill] of front.matchAll(
    /<rect [^>]*?width="([\d.]+)" height="([\d.]+)"[^>]*? fill="(#[0-9A-Fa-f]{6})"[^>]*>/g,
  )) {
    // Shadows and shading
    if (/opacity="0/.test(all)) continue
    const area = Number(w) * Number(h)
    if (area > most) [most, color] = [area, fill!]
  }
  // Round devices
  for (const [, r, fill] of front.matchAll(/<circle [^>]*?r="([\d.]+)" fill="(#[0-9A-Fa-f]{6})"/g)) {
    const area = Math.PI * Number(r) ** 2
    if (area > most) [most, color] = [area, fill!]
  }
  // Circuit boards are outlines with holes in them.
  for (const [, outline, fill, more] of front.matchAll(/<path d="(M[^Z"]+)Z[^"]*" fill="(#[0-9A-Fa-f]{6})"([^>]*)>/g)) {
    // Reflections on glass
    if (more!.includes('opacity')) continue
    const area = spread(outline!)
    if (area > most) [most, color] = [area, fill!]
  }
  return color
}

/** Whether dark or light print can be read on a colour. */
export function inkOn(color: string): string {
  const [r, g, b] = [1, 3, 5].map((i) => Number.parseInt(color.slice(i, i + 2), 16)) as [number, number, number]
  return r * 0.299 + g * 0.587 + b * 0.114 > 140 ? '#20262B' : '#E6EAEC'
}

/** The box of a panel behind the door, in the same grey for all. */
const BOX = '#8A9399'

/** Dark or light names for the sockets of a side; those of a panel lie on its box and not on its frame. */
export const inkFor = (model: Model, color: string) => inkOn(inDoor(model) ? BOX : color)

const plateWidth = (w: number) => Math.min(w * 0.4, 90)

/** How far down a name plate is free of sockets, if there is such a place; `tall` is its height. */
function plateAt(list: Placed[], size: { w: number; h: number }, tall: number, usual: number): number | undefined {
  const reach = plateWidth(size.w) / 2 + 3
  const all = [...layout(list, size).values()].filter((p) => p.x < size.w / 2 + reach && p.x + p.w > size.w / 2 - reach)
  const isFree = (y: number) => y + tall < size.h * 0.95 && all.every((p) => p.y - 5 > y + tall || p.y + p.h + 5 < y)
  return [usual, 0.32, 0.5, 0.62, 0.74, 0.86].map((part) => part * size.h).find(isFree)
}

/** Slots for the air where no socket lies. */
function ventsIn(
  list: Placed[],
  size: { w: number; h: number },
  spot: { x: number; y: number; w: number; h: number },
  count: number,
  s?: Parameters<typeof vents>[5],
): string {
  const near = { x: spot.x - 2, y: spot.y - 4, w: spot.w + 4, h: spot.h + 8 }
  return [...layout(list, size).values()].some((p) => meet(near, p))
    ? ''
    : vents(spot.x, spot.y, spot.w, spot.h, count, s)
}

/** The body of a side without its sockets. */
export function drawSide(model: Model, face: Exclude<Face, 'front'>, color: string, list: Placed[] = []): string {
  const { w, h } = faceSize(model, face)
  // What goes into an outlet is as round as the outlet.
  if (face === 'back' && list.some((c) => c.socket === 'mains_plug'))
    return box(0, 0, w, h, { fill: '#D3D8DB', r: Math.min(w, h) * 0.32, stroke: '#20272C', sw: 0.3 })
  const ink = inkOn(color)
  if (inDoor(model)) {
    // A panel is a flat frame before the door and a box behind it that goes through the cut-out.
    const [frame, inset] = [Math.min(8, Math.min(w, h) * 0.18), 6]
    if (face === 'back') {
      const tall = Math.min(24, h * 0.18)
      const y = plateAt(list, { w, h }, tall, 0.32)
      return (
        housing(0, 0, w, h, color, 3) +
        box(inset - 2, inset - 2, w - 2 * inset + 4, h - 2 * inset + 4, {
          stroke: '#0B0F12',
          sw: 1.2,
          r: 2,
          opacity: 0.5,
        }) +
        housing(inset, inset, w - 2 * inset, h - 2 * inset, BOX, 2) +
        ventsIn(list, { w, h }, { x: w * 0.12, y: h * 0.12, w: w * 0.76, h: h * 0.12 }, 4) +
        (y === undefined
          ? ''
          : box((w - plateWidth(w)) / 2, y, plateWidth(w), tall, {
              fill: '#E6E9EA',
              r: 1,
              stroke: '#000000',
              sw: 0.15,
            }) +
            label(w / 2, y + tall * 0.62, model.name, {
              size: Math.min(5, h * 0.05),
              anchor: 'middle',
              color: '#20262B',
              weight: 700,
              max: plateWidth(w) * 0.9,
            }))
      )
    }
    if (face === 'top' || face === 'bottom') {
      const front = face === 'bottom' ? 0 : h - frame
      const rear = face === 'bottom' ? frame : 0
      return housing(inset, rear, w - 2 * inset, h - frame, BOX, 1.5) + housing(0, front, w, frame, color, 1.2)
    }
    const front = face === 'left' ? w - frame : 0
    const rear = face === 'left' ? 0 : frame
    return housing(rear, inset, w - frame, h - 2 * inset, BOX, 1.5) + housing(front, 0, frame, h, color, 1.2)
  }
  const isRound = face === 'back' && ROUND.test(model.id)
  const body = isRound
    ? box(0, 0, w, h, { fill: color, r: Math.min(w, h) / 2, stroke: '#20272C', sw: 0.3 })
    : housing(0, 0, w, h, color, 1.5)
  const rails = RAIL.test(model.id) && !RACKED.test(model.id)
  if (face === 'back') {
    const tall = Math.min(10, h * 0.1)
    const y = plateAt(list, { w, h }, tall, 0.08)
    return (
      body +
      // The groove for the DIN rail
      (rails
        ? box(0, h / 2 - 17.5, w, 35, { fill: '#000000', opacity: 0.28 }) +
          line(0, h / 2 - 17.5, w, h / 2 - 17.5, '#FFFFFF', 0.3, 0.25) +
          button(w / 2 - 5, h - 5, 10, 4, '#30383E')
        : '') +
      (y === undefined
        ? ''
        : box((w - plateWidth(w)) / 2, y, plateWidth(w), tall, { fill: '#E6E9EA', r: 0.6, opacity: 0.9 }) +
          label(w / 2, y + tall * 0.66, model.name, {
            size: Math.min(3.4, w * 0.06),
            anchor: 'middle',
            color: '#20262B',
            weight: 700,
            max: plateWidth(w) * 0.9,
          }))
    )
  }
  if (face === 'left' || face === 'right') {
    const rail = face === 'left' ? 0 : w - 7
    return (
      body +
      (rails ? box(rail, h / 2 - 17.5, 7, 35, { fill: '#000000', opacity: 0.4 }) : '') +
      ventsIn(list, { w, h }, { x: w * 0.3, y: h * 0.08, w: w * 0.4, h: h * 0.06 }, 3, {
        color: ink === '#20262B' ? '#000000' : '#0B0E10',
      })
    )
  }
  return (
    body + ventsIn(list, { w, h }, { x: w * 0.08, y: face === 'top' ? h * 0.1 : h * 0.78, w: w * 0.84, h: h * 0.12 }, 3)
  )
}
