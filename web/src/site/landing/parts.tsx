import { type ReactNode, type RefObject, useEffect, useLayoutEffect, useState } from 'react'
import type { Model } from '../../api/types'
import { deviceImage, type Lamps, MARGIN, SHOWCASE } from '../../drawings'
import story from '../data/story.json'
import { cx, EDGE, LEAD, TITLE } from '../ui'

export interface Piece {
  maker: string
  /** Only for the stand-ins, which have a word in place of a brand. */
  maker_en?: string
  family: string
  model: Model
}
export const PIECES = story as unknown as Record<string, Piece>
export const piece = (id: string) => PIECES[id]!

/** One part of the story: its words stand first, in the shape the part needs. */
export function Section({
  id,
  title,
  lead,
  aside,
  children,
  className,
}: {
  id?: string
  title: ReactNode
  lead?: ReactNode
  /** Beside the words on a wide screen. */
  aside?: ReactNode
  children?: ReactNode
  className?: string
}) {
  return (
    <section id={id} className={cx('scroll-mt-6 py-20 sm:py-28 xl:py-32', className)}>
      <div className={EDGE}>
        <div className="grid items-end gap-x-14 gap-y-5 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
          <h2 className={TITLE}>{title}</h2>
          <div className="max-w-[58ch] lg:pb-1.5">
            {lead && <p className={LEAD}>{lead}</p>}
            {aside}
          </div>
        </div>
        {children}
      </div>
    </section>
  )
}

/** A drawing at the scale of its neighbours. */
export function Art({
  model,
  scale,
  lamps = SHOWCASE,
  className,
}: {
  model: Model
  scale: number
  lamps?: Lamps
  className?: string
}) {
  return (
    <img
      src={deviceImage(model, lamps)}
      width={(model.size.width + 2 * MARGIN) * scale}
      height={(model.size.height + 2 * MARGIN) * scale}
      alt={model.name}
      draggable={false}
      className={cx('block max-w-none shrink-0', className)}
    />
  )
}

/** Whether an element is in sight. */
export function useSeen(ref: RefObject<HTMLElement | null>, margin = '0px') {
  const [seen, setSeen] = useState(false)
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const sight = new IntersectionObserver(([e]) => setSeen(!!e?.isIntersecting), { rootMargin: margin })
    sight.observe(el)
    return () => sight.disconnect()
  }, [ref, margin])
  return seen
}

/** The width an element has for its content, 0 until it is known. */
export function useRoom(ref: RefObject<HTMLElement | null>) {
  const [room, setRoom] = useState(0)
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    const measure = () => setRoom(el.clientWidth)
    measure()
    const size = new ResizeObserver(measure)
    size.observe(el)
    return () => size.disconnect()
  }, [ref])
  return room
}
