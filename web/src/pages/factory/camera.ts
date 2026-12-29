import { useReactFlow, useReactFlowStoreApi, type Viewport } from '@xyflow/react'
import { type RefObject, useLayoutEffect } from 'react'
import { still } from '../../ui/scroll'
import { SIDE } from './island'
import type { Direction, Rect } from './plan'
import { useStable } from './useStable'

/** From this distance a healthy device is only a speck. */
export const FAR = 0.12
/** From this distance there is room for more than names. */
const NEAR = 0.75
/** Pixels for a name on the plan. */
const NAME = 130
/** With more devices than this in view, names and marks get their size when the camera rests: 500 of them take 100 ms. */
const MANY = 60

export const WAY: Record<Direction, [number, number]> = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }

/** Duration of a camera move, or none for people who asked for less motion. */
export const calm = (ms: number) => (still() ? 0 : ms)

/** Follows the camera of the plan without rendering. `follow` has to be stable. */
export function useCamera(follow: (v: Viewport) => void) {
  const { viewportStore } = useReactFlowStoreApi()
  useLayoutEffect(() => {
    const run = () => {
      const [x, y, zoom] = viewportStore.getState().transform
      follow({ x, y, zoom })
    }
    run()
    return viewportStore.subscribe(run)
  }, [viewportStore, follow])
}

/** Where the camera stood in each area and how large the canvas was, for whoever comes back from the page of a device. */
const seen = new Map<string, Viewport & { w: number; h: number }>()
export const lastView = (area: string) => seen.get(area)
/** What was fitted last in each area, and the view that came out of it. */
const fitted = new Map<string, { r: Rect; aside: boolean; v: Viewport }>()

/** Moves the camera of an area and keeps names and marks readable at every zoom. */
export function usePlanCamera(canvas: RefObject<HTMLDivElement | null>, area: string, onRest: () => void) {
  const flow = useReactFlow()
  const { viewportStore } = useReactFlowStoreApi()
  const rested = useStable(onRest)

  useLayoutEffect(() => {
    const box = canvas.current
    // Not on the canvas itself, where the browser would look at every device on the small map too
    const world = box?.querySelector<HTMLElement>('.react-flow__viewport')
    if (!box || !world) return
    const floor = box.querySelector<HTMLElement>('.plan-floor')
    const inView = box.getElementsByClassName('react-flow__node')
    const adapt = (z: number) => {
      world.style.setProperty('--inv', String(Math.max(0.45, 1 / z)))
      world.dataset.far = String(z < FAR)
      world.dataset.near = String(z >= NEAR)
    }
    let zoom = 0
    let timer = 0
    let zoomed = false
    const follow = () => {
      const [x, y, z] = viewportStore.getState().transform
      if (floor) {
        // One dot every so many millimetres, always about equally far apart on the screen
        const gap = 20 * 2 ** Math.ceil(Math.log2(1 / z)) * z
        floor.style.backgroundSize = `${gap}px ${gap}px`
        floor.style.backgroundPosition = `${x}px ${y}px`
      }
      if (z !== zoom) {
        zoomed = true
        zoom = z
        if (inView.length <= MANY) adapt(z)
        // The picture that is there grows and shrinks; it gets sharp when the camera rests.
        else world.style.willChange = 'transform'
      }
      clearTimeout(timer)
      timer = window.setTimeout(() => {
        // A view of nothing is not worth coming back to.
        if (inView.length) seen.set(area, { x, y, zoom: z, w: box.clientWidth, h: box.clientHeight })
        if (!zoomed) return
        zoomed = false
        world.style.willChange = ''
        adapt(z)
        rested()
      }, 160)
    }
    follow()
    const stop = viewportStore.subscribe(follow)
    return () => {
      stop()
      clearTimeout(timer)
    }
  }, [canvas, viewportStore, area, rested])

  /** The part of the canvas that no island covers, in pixels. */
  const free = (aside: boolean) => {
    const { clientWidth: w, clientHeight: h } = canvas.current!
    return w >= 700
      ? { left: 48, right: w - (aside ? SIDE + 48 : 48), top: 92, bottom: h - 92 }
      : // On a phone the side view takes 58 % from below; the name of the device stands above it.
        { left: 24, right: w - 24, top: 172, bottom: aside ? h * 0.42 - 44 : h - 92 }
  }
  const look = (r: Rect, zoom: number, aside: boolean, ms: number) => {
    const f = free(aside)
    const v = {
      x: (f.left + f.right) / 2 - (r.x + r.w / 2) * zoom,
      y: (f.top + f.bottom) / 2 - (r.y + r.h / 2) * zoom,
      zoom,
    }
    flow.setViewport(v, { duration: calm(ms) })
    return v
  }

  /** Shows all of `r`. */
  const fit = (r: Rect, aside: boolean, ms = 280) => {
    const f = free(aside)
    const v = look(r, Math.min(1.4, (f.right - f.left) / r.w, (f.bottom - f.top) / r.h), aside, ms)
    fitted.set(area, { r, aside, v })
  }
  // A turned phone or a smaller window still shows all, or else keeps the middle in the middle.
  const resized = useStable((dw: number, dh: number) => {
    const now = flow.getViewport()
    const last = fitted.get(area)
    if (last && Math.hypot(now.x - last.v.x, now.y - last.v.y) < 2 && Math.abs(now.zoom - last.v.zoom) < 1e-3)
      return fit(last.r, last.aside, 0)
    flow.setViewport({ ...now, x: now.x + dw / 2, y: now.y + dh / 2 })
  })
  useLayoutEffect(() => {
    const box = canvas.current
    if (!box) return
    // Since the last visit the window may have changed.
    let [w, h] = [seen.get(area)?.w ?? box.clientWidth, seen.get(area)?.h ?? box.clientHeight]
    const watcher = new ResizeObserver(() => {
      const [dw, dh] = [box.clientWidth - w, box.clientHeight - h]
      if (!dw && !dh) return
      w += dw
      h += dh
      resized(dw, dh)
    })
    watcher.observe(box)
    return () => watcher.disconnect()
  }, [canvas, area, resized])

  /** Brings a chosen device to where its side view does not cover it, with as little movement as possible. */
  const reveal = (r: Rect, closer = false) => {
    const { x, y, zoom } = flow.getViewport()
    const f = free(true)
    if (closer) {
      const most = Math.min((f.right - f.left) / r.w, (f.bottom - f.top) / r.h)
      return look(r, Math.min(1.6, most, Math.max(0.9, zoom)), true, 620)
    }
    const way = (start: number, length: number, from: number, to: number) =>
      start < from ? from - start : start + length > to ? Math.max(from - start, to - start - length) : 0
    // With its name, which can be wider than the drawing
    const w = Math.max(r.w * zoom, NAME)
    const dx = way((r.x + r.w / 2) * zoom + x - w / 2, w, f.left - 24, f.right + 24)
    const dy = way(r.y * zoom + y, r.h * zoom, f.top - 16, f.bottom)
    if (dx || dy) flow.setViewport({ x: x + dx, y: y + dy, zoom }, { duration: calm(320) })
  }
  const pan = (to: Direction) => {
    const { x, y, zoom } = flow.getViewport()
    flow.setViewport({ x: x - WAY[to][0] * 90, y: y - WAY[to][1] * 90, zoom }, { duration: calm(120) })
  }
  const zoom = (by: 'in' | 'out') => (by === 'in' ? flow.zoomIn : flow.zoomOut)({ duration: calm(140) })
  return { fit, reveal, pan, zoom }
}
