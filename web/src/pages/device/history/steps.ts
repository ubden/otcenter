import { type RefObject, useCallback, useState } from 'react'
import { pageOf } from '../../../ui/near'
import { still } from '../../../ui/scroll'

/** Height of the line of the page head that stays on top. */
export const BAR = 60
/** Room between that line and what was jumped to. */
const AIR = 72

/** Scrolls the page to a row of the text. Rows far away jump, near ones glide. */
export function bringTo(el: HTMLElement) {
  const page = pageOf(el)
  if (!page) return
  const off = () => el.getBoundingClientRect().top - page.getBoundingClientRect().top - BAR - AIR
  const far = Math.abs(off()) > page.clientHeight * 1.5
  const jump = far || still()
  page.scrollBy({ top: off(), behavior: jump ? 'instant' : 'smooth' })
  // Rungs on the way get their true height only when they are drawn.
  if (jump) requestAnimationFrame(() => requestAnimationFrame(() => page.scrollBy({ top: off(), behavior: 'instant' })))
}

/** Goes back up to the beginning of a text when the page was further down in the last one. */
export function beginOf(el: HTMLElement | null) {
  const page = pageOf(el)
  if (!el || !page) return
  const off = el.getBoundingClientRect().top - page.getBoundingClientRect().top - BAR - 16
  if (off < 0) page.scrollBy({ top: off, behavior: 'instant' })
}

/**
 * Steps through the changes of the text `of`; `onLeave` is asked for the text before or
 * after it.
 */
export function useSteps(
  content: RefObject<HTMLElement | null>,
  of: string,
  count: number,
  onLeave: (by: 1 | -1) => void,
) {
  const [last, setLast] = useState<{ of: string; at: number }>()
  const at = last?.of === of ? last.at : undefined
  const go = useCallback(
    (to: number) => {
      const el = content.current?.querySelector<HTMLElement>(`[data-change="${to}"]`)
      if (!el) return
      setLast({ of, at: to })
      bringTo(el)
    },
    [content, of],
  )
  const step = (by: 1 | -1) => {
    const page = pageOf(content.current)?.getBoundingClientRect()
    if (!page) return onLeave(by)
    const marks = [...(content.current?.querySelectorAll('[data-change]') ?? [])].map((x) => x.getBoundingClientRect())
    const here = at === undefined ? undefined : marks[at]
    // Whoever scrolled on by hand goes on from what is on the screen.
    const line = page.top + BAR + AIR - 4
    const next =
      here && here.bottom > page.top && here.top < page.bottom
        ? at! + by
        : by > 0
          ? marks.findIndex((x) => x.top >= line)
          : marks.findLastIndex((x) => x.top < line)
    if (next < 0 || next >= count) onLeave(by)
    else go(next)
  }
  return { at, go, step }
}
