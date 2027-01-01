import type { VendorFile } from '../../api/types'
import { drawDevice, MARGIN, SHOWCASE } from '../../drawings'
import type { Outline, skyline } from './skyline'

type City = ReturnType<typeof skyline>

/** Drawings between two pictures of the screen, so that scrolling stays smooth. */
const AT_ONCE = 5
/** Belongs to a device around its outline. */
const EDGE = 0.5

type Draw = () => Promise<void>
/** What is still to be drawn on each canvas. */
const waiting = new Map<HTMLCanvasElement, Draw[]>()
/** How many pixels a canvas is away from what the visitor sees. */
function away(canvas: HTMLCanvasElement) {
  const { top, bottom } = canvas.getBoundingClientRect()
  return Math.max(0, -bottom, top - innerHeight)
}
/** One device after the other, first those of the maker somebody looks at. */
let busy = false
async function work() {
  if (busy) return
  busy = true
  while (waiting.size) {
    const near = [...waiting.keys()].map((canvas) => ({ canvas, far: away(canvas) }))
    const { canvas } = near.reduce((a, b) => (b.far < a.far ? b : a))
    const draws = waiting.get(canvas)!
    const now = draws.splice(0, AT_ONCE)
    if (!draws.length) waiting.delete(canvas)
    await Promise.all(now.map((draw) => draw()))
    await new Promise(requestAnimationFrame)
  }
  busy = false
}

const nameOf = (o: Outline) => `${o.family}.${o.model}`
/** What stands on a canvas already: a window that changes its size moves the devices, it does not draw them again. */
const painted = new WeakMap<HTMLCanvasElement, { sharp: number; done: Map<string, Outline> }>()

function copyOf(canvas: HTMLCanvasElement) {
  const before = painted.get(canvas)
  if (!before?.done.size) return
  const old = document.createElement('canvas')
  old.width = canvas.width
  old.height = canvas.height
  old.getContext('2d')?.drawImage(canvas, 0, 0)
  return { ...before, old }
}

/**
 * Paints the outlines of a maker's devices, and each device over its own outline as soon as
 * the library file is there. On a canvas, because a page with 1353 drawings would be heavy.
 */
export function paint(canvas: HTMLCanvasElement, city: City, file: VendorFile | undefined) {
  const sharp = Math.min(2, Math.max(1, devicePixelRatio))
  const before = copyOf(canvas)
  canvas.width = Math.ceil(city.width * sharp)
  canvas.height = Math.ceil((city.height + 2) * sharp)
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  ctx.scale(sharp, sharp)
  ctx.imageSmoothingQuality = 'high'
  ctx.fillStyle = getComputedStyle(canvas).getPropertyValue('--line-strong')
  const done = new Map<string, Outline>()
  painted.set(canvas, { sharp, done })
  for (const o of city.outlines) {
    const was = before?.done.get(nameOf(o))
    if (before && was) {
      const [k, e] = [before.sharp, EDGE]
      ctx.drawImage(
        before.old,
        (was.x - e) * k,
        (was.y - e) * k,
        (was.w + 2 * e) * k,
        (was.h + 2 * e) * k,
        o.x - e,
        o.y - e,
        o.w + 2 * e,
        o.h + 2 * e,
      )
      done.set(nameOf(o), o)
    } else ctx.fillRect(o.x, o.y, o.w, o.h)
  }

  let left = false
  const draws: Draw[] = []
  for (const o of city.outlines) {
    const model = file?.families[o.family]?.models[o.model]
    if (!model || done.has(nameOf(o))) continue
    draws.push(async () => {
      if (left) return
      const url = URL.createObjectURL(new Blob([drawDevice(model, SHOWCASE)], { type: 'image/svg+xml' }))
      const image = new Image()
      image.src = url
      try {
        await image.decode()
        if (left) return
        const [m, kx, ky] = [MARGIN, o.w / model.size.width, o.h / model.size.height]
        ctx.clearRect(o.x - EDGE, o.y - EDGE, o.w + 2 * EDGE, o.h + 2 * EDGE)
        ctx.drawImage(
          image,
          o.x - m * kx,
          o.y - m * ky,
          (model.size.width + 2 * m) * kx,
          (model.size.height + 2 * m) * ky,
        )
        done.set(nameOf(o), o)
      } catch {
        // Its outline stays.
      } finally {
        URL.revokeObjectURL(url)
      }
    })
  }
  if (draws.length) waiting.set(canvas, draws)
  work()
  return () => {
    left = true
    waiting.delete(canvas)
  }
}
