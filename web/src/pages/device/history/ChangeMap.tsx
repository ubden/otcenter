import { type PointerEvent, type RefObject, useEffect, useRef, useState } from 'react'
import { pageOf } from '../../../ui/near'

const WIDTH = 18

interface Drawn {
  height: number
  added: string
  removed: string
  uses: string
}

/**
 * The whole text at a glance: added stretches on the right half, removed ones on the left.
 * The frame shows the part on the screen; pressing anywhere goes there.
 */
export function ChangeMap({ content, of }: { content: RefObject<HTMLElement | null>; of: unknown }) {
  const map = useRef<HTMLDivElement>(null)
  const frame = useRef<HTMLSpanElement>(null)
  const [drawn, setDrawn] = useState<Drawn>()

  // `of` is what the content shows
  useEffect(() => {
    const text = content.current
    const own = map.current
    const page = pageOf(own)
    if (!text || !own || !page) return
    const measure = () => {
      const all = text.getBoundingClientRect()
      const height = Math.max(0, Math.min(all.height, page.clientHeight - 100))
      if (!height) return
      const k = height / all.height
      const lists: Record<string, Set<number>> = { added: new Set(), removed: new Set(), uses: new Set() }
      for (const el of text.querySelectorAll<HTMLElement>('[data-mark], [data-use]')) {
        const box = el.getBoundingClientRect()
        const from = Math.floor((box.top - all.top) * k)
        const to = Math.max(from + 2, Math.round((box.bottom - all.top) * k))
        const kind = el.dataset.mark
        // One entry for each pixel, however many changes fall on it.
        for (let y = from; y < to; y++) {
          if (kind && kind !== 'removed') lists.added!.add(y)
          if (kind && kind !== 'added') lists.removed!.add(y)
          if (el.dataset.use !== undefined) lists.uses!.add(y)
        }
      }
      const path = (list: Set<number>, x: number, w: number) =>
        [...list].map((y) => `M${x} ${y}h${w}v1h-${w}z`).join('')
      setDrawn({
        height,
        added: path(lists.added!, 10, 6),
        removed: path(lists.removed!, 2, 6),
        uses: path(lists.uses!, 0, WIDTH),
      })
      follow()
    }
    const follow = () => {
      const box = text.getBoundingClientRect()
      const view = page.getBoundingClientRect()
      const [from, to] = [Math.max(box.top, view.top), Math.min(box.bottom, view.bottom)]
      if (!frame.current) return
      frame.current.style.top = `${((from - box.top) / box.height) * 100}%`
      frame.current.style.height = `${(Math.max(0, to - from) / box.height) * 100}%`
    }
    measure()
    // While somebody scrolls, rungs are drawn and change their height all the time.
    let waiting = 0
    const watcher = new ResizeObserver(() => {
      clearTimeout(waiting)
      waiting = window.setTimeout(measure, 200)
    })
    watcher.observe(text)
    watcher.observe(page)
    page.addEventListener('scroll', follow, { passive: true })
    return () => {
      clearTimeout(waiting)
      watcher.disconnect()
      page.removeEventListener('scroll', follow)
    }
  }, [content, of])

  const go = (e: PointerEvent<HTMLDivElement>) => {
    const text = content.current?.getBoundingClientRect()
    const page = pageOf(map.current)
    if (!text || !page) return
    const box = e.currentTarget.getBoundingClientRect()
    const share = (e.clientY - box.top) / box.height
    const y = page.scrollTop + text.top - page.getBoundingClientRect().top + share * text.height
    page.scrollTo({ top: y - page.clientHeight / 2 })
  }

  return (
    <div
      ref={map}
      aria-hidden="true"
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId)
        go(e)
      }}
      onPointerMove={(e) => e.buttons && go(e)}
      className="sticky top-19 shrink-0 cursor-pointer touch-none self-start bg-raised"
      style={{ width: WIDTH, height: drawn?.height }}
    >
      {drawn && (
        <svg width={WIDTH} height={drawn.height} aria-hidden="true" className="block">
          <path d={drawn.uses} fill="var(--accent)" opacity="0.35" />
          <path d={drawn.removed} fill="var(--del)" />
          <path d={drawn.added} fill="var(--add)" />
        </svg>
      )}
      <span ref={frame} className="absolute inset-x-0 rounded-[3px] bg-ink/8 ring-1 ring-ink/35 ring-inset" />
    </div>
  )
}
