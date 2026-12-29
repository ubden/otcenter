import { useReactFlow, useReactFlowStoreApi } from '@xyflow/react'
import { type RefObject, useEffect, useRef } from 'react'
import type { Entry } from '../../api/queries'
import type { Device } from '../../api/types'
import { DeviceArt } from '../../ui/device'
import { WAY } from './camera'
import { sizeOf } from './PlanNodes'
import type { Direction, Rect } from './plan'

interface Point {
  x: number
  y: number
}

/** A device or a model on its way to the plan. */
export interface Load {
  entry: Entry | undefined
  device?: Device
  /**
   * `drag` ends when the button is let go, `point` with a click on the plan, and `keys`
   * starts in the middle of the plan and is steered with the arrow keys.
   */
  how: 'drag' | 'point' | 'keys'
  from: Point
}

/** Shows the load at its real size on the plan, lined up like a device that is moved. */
export function Carry({
  canvas,
  load,
  align,
  onDone,
}: {
  canvas: RefObject<HTMLElement | null>
  load: Load
  align: (r: Rect) => { dx: number; dy: number }
  /** Without a place the load goes back to where it came from. */
  onDone: (at?: Point) => void
}) {
  const flow = useReactFlow()
  const { viewportStore } = useReactFlowStoreApi()
  const ghost = useRef<HTMLDivElement>(null)
  const now = useRef({ align, onDone })
  useEffect(() => {
    now.current = { align, onDone }
  })

  useEffect(() => {
    const box = canvas.current
    const el = ghost.current
    if (!box || !el) return
    const { w, h } = sizeOf(load.entry?.model)
    const area = box.getBoundingClientRect()
    let pointer = load.how === 'keys' ? { x: area.x + area.width / 2, y: area.y + area.height / 2 } : load.from
    let at: Point = { x: 0, y: 0 }

    const covered = () => {
      const top = document.elementFromPoint(pointer.x, pointer.y)
      return !top || !box.contains(top) || !!top.closest('[data-island]')
    }
    const draw = (snapped: boolean) => {
      const zoom = flow.getZoom()
      const free = flow.screenToFlowPosition(pointer)
      const place = { x: free.x - w / 2, y: free.y - h / 2 }
      const off = snapped && !covered() ? now.current.align({ ...place, w, h }) : { dx: 0, dy: 0 }
      at = { x: place.x + off.dx, y: place.y + off.dy }
      const p = flow.flowToScreenPosition(at)
      el.style.transform = `translate(${p.x}px,${p.y}px) scale(${zoom})`
      el.dataset.covered = String(load.how !== 'keys' && covered())
    }
    draw(false)

    const move = (e: PointerEvent) => {
      pointer = { x: e.clientX, y: e.clientY }
      draw(true)
    }
    const up = (e: PointerEvent) => {
      if (load.how !== 'drag') return
      pointer = { x: e.clientX, y: e.clientY }
      draw(true)
      now.current.onDone(covered() ? undefined : at)
    }
    const click = (e: MouseEvent) => {
      if (load.how === 'drag') return
      pointer = { x: e.clientX, y: e.clientY }
      if (covered()) return
      // The plan must not take this click for choosing a device.
      e.preventDefault()
      e.stopPropagation()
      draw(true)
      now.current.onDone(at)
    }
    const cancel = () => load.how === 'drag' && now.current.onDone()
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation()
        return now.current.onDone()
      }
      const to = /^Arrow(Left|Right|Up|Down)$/.exec(e.key)?.[1]?.toLowerCase() as Direction | undefined
      if (to) {
        e.preventDefault()
        // Steps on the grid of 10 mm; far out at least as much as one can see.
        const step = Math.max(10, Math.ceil(4 / flow.getZoom() / 10) * 10) * (e.shiftKey ? 10 : 1) * flow.getZoom()
        pointer = { x: pointer.x + WAY[to][0] * step, y: pointer.y + WAY[to][1] * step }
        draw(false)
      } else if (
        e.key === 'Enter' &&
        !e.repeat &&
        load.how !== 'drag' &&
        !(e.target as HTMLElement).closest('button')
      ) {
        e.preventDefault()
        now.current.onDone(at)
      }
    }
    addEventListener('pointermove', move)
    addEventListener('pointerup', up)
    addEventListener('pointercancel', cancel)
    addEventListener('keydown', key, true)
    box.addEventListener('click', click, true)
    const stop = viewportStore.subscribe(() => draw(false))
    return () => {
      removeEventListener('pointermove', move)
      removeEventListener('pointerup', up)
      removeEventListener('pointercancel', cancel)
      removeEventListener('keydown', key, true)
      box.removeEventListener('click', click, true)
      stop()
    }
  }, [canvas, load, flow, viewportStore])

  return (
    <div ref={ghost} aria-hidden="true" className="plan-ghost">
      <DeviceArt model={load.entry?.model} status={load.device ? null : undefined} />
    </div>
  )
}
