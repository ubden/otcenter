import type { ReactNode } from 'react'
import { useMoments } from './time'

/** One day of a record. Its date stays in view while its lines pass by. */
export function Day({ at, children }: { at: number; children: ReactNode }) {
  const [name, rest] = useMoments().dayName(at)
  return (
    <section
      data-day={at}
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
