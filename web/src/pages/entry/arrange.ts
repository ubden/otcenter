import type { Model } from '../../api/types'
import { MARGIN } from '../../drawings'

export interface Rail {
  key: string
  name?: string
  devices: { model: Model; name?: string }[]
}

/** Between two devices, in millimetres. */
export const GAP = 22
/** A rail without devices: as low as it may get, and as high as it looks right. */
const BARE = [54, 120] as const
/** Smaller drawings show nothing any more, in pixels per millimetre. */
const LEAST = 0.4
const MOST = 1.75

const total = (list: number[]) => list.reduce((a, b) => a + b, 0)
const wide = (r: Rail) => total(r.devices.map((d) => d.model.size.width + 2 * MARGIN + GAP)) - GAP
const tall = (r: Rail) => Math.max(...r.devices.map((d) => d.model.size.height + 2 * MARGIN))
/** Room for the name of the area above the devices and for their own below, in pixels. */
const words = (r: Rail) => (r.name ? 58 : 24)

/** Fits the rails into the room of the wall: which are shown, how high each is, and at what scale. */
export function arrange(
  rails: Rail[],
  room: { w: number; h: number },
): { rails: { rail: Rail; height: number }[]; hidden: number; scale: number } {
  const full = rails.filter((r) => r.devices.length)
  // Bare rails may take what is left beside the devices, and the whole wall without them.
  const free = room.h * (full.length ? 0.4 : 0.9)
  const bare = rails.filter((r) => !r.devices.length).slice(0, Math.max(1, Math.floor(free / BARE[0])))
  const low = full.length ? BARE[0] : Math.min(BARE[1], Math.max(BARE[0], free / bare.length))
  const left = room.h - bare.length * low - total(full.map(words))
  const scale = Math.min(
    MOST,
    (room.w - 64) / Math.max(1, ...full.map(wide)),
    left / Math.max(1, total(full.map(tall))),
  )
  // On a phone there is one rail for all devices, because the drawings matter more than the areas.
  if (scale < LEAST && full.length && rails.length > 1)
    return arrange([{ key: 'all', devices: full.flatMap((r) => r.devices) }], room)
  const shown = rails.filter((r) => r.devices.length || bare.includes(r))
  return {
    rails: shown.map((rail) => ({ rail, height: rail.devices.length ? tall(rail) * scale + words(rail) : low })),
    hidden: rails.length - shown.length,
    scale: Math.max(0, scale),
  }
}
