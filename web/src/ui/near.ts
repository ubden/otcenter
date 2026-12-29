import { type RefObject, useEffect, useState } from 'react'

/** The part of the window in which every page scrolls. */
export const pageOf = (el: Element | null | undefined) => el?.closest<HTMLElement>('main') ?? null

/** Whether an element is this close to the visible part of the page; with `once` it stays true. */
export function useNear(ref: RefObject<HTMLElement | null>, ahead: number, once = false) {
  const [near, setNear] = useState(false)
  const done = near && once
  useEffect(() => {
    if (done || !ref.current) return
    const watcher = new IntersectionObserver((list) => setNear(list.at(-1)!.isIntersecting), {
      root: pageOf(ref.current),
      rootMargin: `${ahead}px 0px`,
    })
    watcher.observe(ref.current)
    return () => watcher.disconnect()
  }, [ref, ahead, done])
  return near
}
