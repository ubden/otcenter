import { MAKER_LOGOS } from '../logos'

/** Pixels for a millimetre: small enough for 1351 devices, large enough to tell a panel from a module. */
export const scaleFor = (page: number) => (page < 700 ? 0.085 : 0.135)
const GAP = 3
const FAMILY_GAP = 11
/** A sensor would be a dot at this scale. */
const LEAST = 3

export interface Outline {
  x: number
  y: number
  w: number
  h: number
  /** Its place in the library: family and model. */
  family: number
  model: number
}

/** Stands the outlines of a maker in rows on their ground lines, as wide as the room is. */
export function skyline(families: number[][], room: number, scale: number) {
  const rowGap = 90 * scale
  const outlines: Outline[] = []
  const lines: number[] = []
  let row: Outline[] = []
  let [x, top] = [0, 0]
  const close = () => {
    if (!row.length) return
    const high = Math.max(...row.map((o) => o.h))
    for (const o of row) o.y = top + high - o.h
    lines.push(top + high)
    top += high + rowGap
    row = []
    x = 0
  }
  for (const [family, sizes] of families.entries()) {
    if (x) x += FAMILY_GAP - GAP
    for (let i = 0; i < sizes.length; i += 2) {
      const w = Math.max(LEAST, sizes[i]! * scale)
      const h = Math.max(LEAST, sizes[i + 1]! * scale)
      if (x && x + w > room) close()
      const outline = { x, y: 0, w, h, family, model: i / 2 }
      row.push(outline)
      outlines.push(outline)
      x += w + GAP
    }
  }
  close()
  const width = Math.max(0, ...outlines.map((o) => o.x + o.w))
  return { outlines, lines, width, height: lines.at(-1) ?? 0 }
}

const light = (hex: string) => {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = Number.parseInt(hex.slice(i, i + 2), 16) / 255
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
  }) as [number, number, number]
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

/** The own colour of a mark, or none where it could not be told from the ground. */
export function ownColour(maker: string, dark: boolean): string | undefined {
  const colour = MAKER_LOGOS[maker]?.colour
  if (!colour) return
  const [a, b] = [light(colour), dark ? 0.016 : 0.93]
  const contrast = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
  return contrast >= 2.4 ? colour : undefined
}
