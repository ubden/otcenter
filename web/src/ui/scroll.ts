import { type RefObject, useLayoutEffect, useRef, useState } from 'react'
import { useLocation, useNavigationType } from 'react-router'

/** Whether the person asked for no motion. */
export const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches

/** The element that scrolls `el`. */
export function scrollerOf(el: Element | null): HTMLElement | null {
  let at = el?.parentElement ?? null
  while (at && !/auto|scroll/.test(getComputedStyle(at).overflowY)) at = at.parentElement
  return at
}

/** A new page begins at its top, a step back returns to the place that was left. */
export function usePageScroll() {
  const scroller = useRef<HTMLElement>(null)
  const left = useRef(new Map<string, number>())
  const { pathname } = useLocation()
  const back = useNavigationType() === 'POP'
  // Only a new page counts, not another address of the same page.
  useLayoutEffect(() => {
    const el = scroller.current
    if (!el) return
    const place = (back && left.current.get(pathname)) || 0
    el.scrollTop = place
    // Some pages are only as long as before once they know their width.
    const frame = place ? requestAnimationFrame(() => el.scrollTo({ top: place })) : 0
    const note = () => left.current.set(pathname, el.scrollTop)
    el.addEventListener('scroll', note, { passive: true })
    return () => {
      cancelAnimationFrame(frame)
      el.removeEventListener('scroll', note)
    }
  }, [pathname])
  return scroller
}

/** The width an element has for its content, 0 until it is known. */
export function useWidth(ref: RefObject<HTMLElement | null>) {
  const [width, setWidth] = useState(0)
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    const measure = () => setWidth(el.clientWidth)
    measure()
    const watcher = new ResizeObserver(measure)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [ref])
  return width
}
