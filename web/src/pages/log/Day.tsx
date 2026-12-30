import type { ReactNode } from 'react'
import { useMoments } from './time'

/** Pixels of a usual line. Only guessed, for days that nobody has seen yet. */
const LINE = 42

/**
 * One day of a record. Its date stays in view while its lines pass by. The browser draws it only near the
 * view; `lines` tells it how high it will be, so that the scroll bar does not jump on the way there.
 */
export function Day({ at, lines, children }: { at: number; lines: number; children: ReactNode }) {
  const [name, rest] = useMoments().dayName(at)
  return (
    <section
      data-day={at}
      style={{ containIntrinsicBlockSize: `auto ${lines * LINE + 60}px` }}
      className="log-day grid scroll-mt-2 gap-x-8 border-t border-line lg:grid-cols-[184px_minmax(0,1fr)] lg:pt-6 lg:pb-9"
    >
      <h3 className="sticky top-0 z-10 flex items-baseline gap-2 self-start bg-sheet py-3 leading-tight lg:top-6 lg:block lg:py-0">
        <span className="block text-base font-semibold first-letter:uppercase">{name}</span>
        <span className="block text-[13px] font-normal tracking-normal text-ink-3 [font-stretch:100%] lg:mt-1">
          {rest}
        </span>
      </h3>
      <div className="min-w-0 max-lg:pb-6">{children}</div>
    </section>
  )
}
