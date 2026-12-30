import type { Signal } from '../../drawings'
import data from '../data/wall.json'

export interface WallDevice {
  id: string
  name: string
  maker: string
  w: number
  h: number
  signals: Signal[][]
  /** The drawing while the device answers, and while it does not. */
  lit: string
  dark: string
}

export const DEVICES = data as WallDevice[]
/** The panel hangs beside the words, not on the rail. */
export const PANEL = DEVICES.length - 1
/** Air around a drawing, the same as `MARGIN` of the drawings. */
const AIR = 3
export const width = (d: WallDevice) => d.w + 2 * AIR
export const height = (d: WallDevice) => d.h + 2 * AIR

/** Which devices stand on the rail, by the room there is. The first ones are the most telling. */
const NARROW = [
  [0, 1, 2],
  [4, 5, 6],
]
const MIDDLE = [[0, 1, 2, 3, 4, 5, 6]]
const WIDE = [[0, 1, 2, 3, 4, 5, 6, 7, 8]]

export interface Place {
  /** Position in `DEVICES`. */
  at: number
  /** Left edge and width of the room it has. */
  x: number
  room: number
}
export interface Cabinet {
  /** Pixels per millimetre, the same for everything on the wall. */
  scale: number
  rows: Place[][]
  /** Height of the tallest device of each row, in pixels. */
  tall: number[]
}

/** All devices at one scale, as large as the longest row and the height of the window allow. */
export function arrange(room: number, high: number): Cabinet {
  const rows = room < 640 ? NARROW : room < 1180 ? MIDDLE : WIDE
  const label = room < 640 ? 86 : 100
  const gap = room < 640 ? 8 : 12
  const wide = (row: number[], k: number) => row.map((i) => Math.max(label, width(DEVICES[i]!) * k))
  const fits = (k: number) =>
    rows.every((row) => wide(row, k).reduce((a, b) => a + b, 0) + gap * (row.length - 1) <= room) &&
    width(DEVICES[PANEL]!) * k <= room
  // On a wide screen the whole cabinet with what OTCenter says about it should be in sight.
  let scale = room < 1180 ? 1.6 : Math.max(1.16, Math.min(1.6, 1.3 + (high - 900) / 420))
  while (scale > 0.5 && !fits(scale)) scale -= 0.01
  return {
    scale,
    rows: rows.map((row) => {
      const rooms = wide(row, scale)
      const free = (room - rooms.reduce((a, b) => a + b, 0)) / Math.max(1, row.length - 1)
      let x = 0
      return row.map((at, i) => {
        const place = { at, x, room: rooms[i]! }
        x += rooms[i]! + free
        return place
      })
    }),
    tall: rows.map((row) => Math.max(...row.map((i) => height(DEVICES[i]!))) * scale),
  }
}
