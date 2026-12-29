import {
  type DragEvent,
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react'
import type { Device } from '../../api/types'
import { useStable } from './useStable'

/** Pixels from the edge of the page where it begins to scroll by itself. */
const EDGE = 72

/**
 * Drags a drawing from one area to another. The areas carry `data-area`. A finger scrolls
 * the page instead; there the menu of the device moves it.
 */
export function useDragging(page: RefObject<HTMLElement | null>, onDrop: (d: Device, area: string) => void) {
  const ghost = useRef<HTMLDivElement>(null)
  const [dragged, setDragged] = useState<Device>()
  const [over, setOver] = useState<string>()
  const drop = useStable(onDrop)
  const stop = useRef(() => {})
  useEffect(() => () => stop.current(), [])

  const grip = useCallback(
    (device: Device) => ({
      // Selected text would be dragged by the browser instead of the device.
      onDragStart: (e: DragEvent) => e.preventDefault(),
      onPointerDown: (e: ReactPointerEvent<HTMLElement>) => {
        if (e.button !== 0 || e.pointerType === 'touch') return
        const from = { x: e.clientX, y: e.clientY }
        const at = { ...from }
        const art = e.currentTarget.querySelector('img')
        const box = art?.getBoundingClientRect()
        let on = false
        let target: string | undefined
        let frame = 0
        let last = 0

        const look = () => {
          const el = ghost.current
          if (el && box) el.style.transform = `translate(${box.x + at.x - from.x}px,${box.y + at.y - from.y}px)`
          target = document.elementFromPoint(at.x, at.y)?.closest<HTMLElement>('[data-area]')?.dataset.area
          setOver(target)
        }
        const scroll = (now: number) => {
          const el = page.current
          if (el) {
            const { top, bottom } = el.getBoundingClientRect()
            const by = at.y < top + EDGE ? at.y - top - EDGE : at.y > bottom - EDGE ? at.y - bottom + EDGE : 0
            if (by) {
              // By the time that went by, so that a slow computer scrolls as fast
              el.scrollTop += (by * Math.min(now - last, 200)) / 80
              look()
            }
          }
          last = now
          frame = requestAnimationFrame(scroll)
        }
        const move = (e: PointerEvent) => {
          at.x = e.clientX
          at.y = e.clientY
          if (!on) {
            if (Math.hypot(at.x - from.x, at.y - from.y) < 6) return
            on = true
            const el = ghost.current
            if (el && art) {
              el.replaceChildren(art.cloneNode())
              el.hidden = false
            }
            setDragged(device)
            last = performance.now()
            frame = requestAnimationFrame(scroll)
          }
          look()
        }
        const end = (dropped: boolean) => {
          removeEventListener('pointermove', move)
          removeEventListener('pointerup', up)
          removeEventListener('pointercancel', cancel)
          removeEventListener('keydown', key, true)
          cancelAnimationFrame(frame)
          stop.current = () => {}
          if (!on) return
          // Letting go must not open the page of the device.
          const swallow = (e: MouseEvent) => {
            e.preventDefault()
            e.stopPropagation()
          }
          addEventListener('click', swallow, true)
          setTimeout(() => removeEventListener('click', swallow, true))
          ghost.current?.replaceChildren()
          if (ghost.current) ghost.current.hidden = true
          setDragged(undefined)
          setOver(undefined)
          if (dropped && target) drop(device, target)
        }
        const up = () => end(true)
        const cancel = () => end(false)
        const key = (e: KeyboardEvent) => e.key === 'Escape' && end(false)
        addEventListener('pointermove', move)
        addEventListener('pointerup', up)
        addEventListener('pointercancel', cancel)
        addEventListener('keydown', key, true)
        stop.current = cancel
      },
    }),
    [page, drop],
  )
  return { ghost, dragged, over, grip }
}
