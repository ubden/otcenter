import { type RefObject, useEffect, useRef, useState } from 'react'
import { Link, useLocation } from 'react-router'
import { type Key, useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { pageOf } from '../../ui/near'
import { still } from '../../ui/scroll'
import { useUnsaved } from './draft'

/** The section that is being read, and the way to another one. */
export function useSections(box: RefObject<HTMLElement | null>, ids: string[]) {
  const { hash } = useLocation()
  const [at, setAt] = useState(ids[0])
  /** After a click its section stays chosen, also when the page ends before it reaches the top. */
  const held = useRef(false)
  const list = ids.join()

  useEffect(() => {
    const page = pageOf(box.current)
    if (!page) return
    const look = () => {
      if (held.current) return
      // On the last screen the line moves down, so that also the short sections there get their turn.
      const height = page.clientHeight
      const below = page.scrollHeight - height - page.scrollTop
      const line = page.getBoundingClientRect().top + 120 + (height - 120) * Math.max(0, 1 - below / height)
      const passed = list
        .split(',')
        .filter((id) => (document.getElementById(id)?.getBoundingClientRect().top ?? 0) <= line)
      setAt(passed.at(-1) ?? list.split(',')[0])
    }
    const free = () => {
      held.current = false
    }
    page.addEventListener('scroll', look, { passive: true })
    // Without a way to go there is no end of scrolling; then the first turn of the wheel lets go.
    for (const kind of ['scrollend', 'wheel', 'touchmove']) page.addEventListener(kind, free, { passive: true })
    return () => {
      page.removeEventListener('scroll', look)
      for (const kind of ['scrollend', 'wheel', 'touchmove']) page.removeEventListener(kind, free)
    }
  }, [box, list])

  const show = (id: string, behavior: ScrollBehavior) => {
    held.current = true
    setAt(id)
    document.getElementById(id)?.scrollIntoView({ behavior })
  }
  const go = (id: string) => {
    show(id, still() ? 'instant' : 'smooth')
    // The next Tab goes on inside the section.
    document.getElementById(`${id}-h`)?.focus({ preventScroll: true })
  }
  // An address with a section opens there. The sections above get their height with the saved
  // values, so its place is kept until somebody uses the page.
  const first = useRef(hash.slice(1))
  useEffect(() => {
    const id = first.current
    if (!box.current || !list.split(',').includes(id)) return
    const watcher = new ResizeObserver(() => show(id, 'instant'))
    watcher.observe(box.current)
    const end = new AbortController()
    end.signal.addEventListener('abort', () => watcher.disconnect())
    for (const kind of ['wheel', 'touchmove', 'pointerdown', 'keydown'])
      addEventListener(kind, () => end.abort(), { signal: end.signal, passive: true })
    return () => end.abort()
  }, [box, list])
  return { at, go }
}

export function SectionNav({
  sections,
  at,
  onGo,
}: {
  sections: { id: string; title: Key }[]
  at: string | undefined
  onGo: (id: string) => void
}) {
  const { t } = useI18n()
  const unsaved = useUnsaved((s) => s.ids)
  const row = useRef<HTMLUListElement>(null)
  // On a phone the chosen chip moves into view; `scrollIntoView` would move the page as well.
  useEffect(() => {
    const chip = row.current?.querySelector<HTMLElement>('[aria-current]')
    if (chip) row.current?.scrollTo({ left: chip.offsetLeft - 20, behavior: still() ? 'instant' : 'smooth' })
  }, [at])
  return (
    <nav
      aria-label={t('nav_settings')}
      className="sticky top-0 z-10 bg-sheet max-lg:-mx-5 max-lg:border-b max-lg:border-line max-sm:w-screen sm:max-lg:-mx-8 lg:top-8 lg:self-start"
    >
      <ul
        ref={row}
        className="relative flex gap-1 max-lg:overflow-x-auto max-lg:px-5 max-lg:py-2.5 max-lg:[scrollbar-width:none] sm:max-lg:px-8 lg:flex-col"
      >
        {sections.map(({ id, title }) => (
          <li key={id} className="shrink-0">
            <Link
              to={{ hash: id }}
              replace
              aria-current={id === at ? 'true' : undefined}
              onClick={() => onGo(id)}
              className={cx(
                'flex h-8.5 items-center gap-2 rounded-[10px] px-3 whitespace-nowrap transition-colors lg:-ml-3',
                id === at ? 'bg-raised font-medium text-ink' : 'text-ink-2 hover:bg-raised hover:text-ink',
              )}
            >
              {t(title)}
              {unsaved.includes(id) && (
                <span className="ml-auto size-2 shrink-0 rounded-full bg-ink" title={t('unsaved')}>
                  <span className="sr-only">{t('unsaved')}</span>
                </span>
              )}
            </Link>
          </li>
        ))}
      </ul>
    </nav>
  )
}
