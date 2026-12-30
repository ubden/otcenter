import type { UseQueryResult } from '@tanstack/react-query'
import { ArrowUpRight, ChevronLeft, ChevronRight } from 'lucide-react'
import { type FormEvent, type ReactNode, type RefObject, useEffect, useId, useRef, useState } from 'react'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote, IconButton, Loading } from '../../ui/base'
import { useMarkUnsaved } from './draft'
import type { Part } from './lists'
import type { PageId } from './pages'

/** Shows its content once the saved values are there. */
export function Ready<T>({ query, children }: { query: UseQueryResult<T>; children: (data: T) => ReactNode }) {
  if (query.data !== undefined) return children(query.data)
  if (query.error) return <ErrorNote error={query.error} onRetry={() => query.refetch()} />
  return <Loading className="px-0 py-0 sm:px-0" />
}

/** Settings below each other with hairlines between them. */
export const Rows = ({ children }: { children: ReactNode }) => (
  <div className="divide-y divide-line border-y border-line *:py-4">{children}</div>
)

/** One setting: what it is at the left, its control at the right, below it where there is no room. */
export function Setting({
  label,
  hint,
  children,
}: {
  label: string
  hint?: ReactNode
  /** Ties the control to its label and text. */
  children: (links: { id: string; 'aria-describedby'?: string }) => ReactNode
}) {
  const id = useId()
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-2.5">
      <div className="min-w-0 flex-1 basis-60">
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {hint && (
          <p id={`${id}note`} className="max-w-prose text-[13px] text-ink-3">
            {hint}
          </p>
        )}
      </div>
      {children({ id, 'aria-describedby': hint ? `${id}note` : undefined })}
    </div>
  )
}

/** Settings that are sent together. The buttons appear with the first change. */
export function DraftForm({
  changed,
  busy,
  error,
  onSave,
  onReset,
  children,
}: {
  changed: boolean
  busy: boolean
  error: unknown
  onSave: () => void
  onReset: () => void
  children: ReactNode
}) {
  const { t } = useI18n()
  const form = useRef<HTMLFormElement>(null)
  const used = useRef(false)
  // The buttons are locked while they work and gone afterwards. The keyboard then goes on in this form.
  useEffect(() => {
    if (changed) used.current = true
    if (used.current && !busy && document.activeElement === document.body) form.current?.focus({ preventScroll: true })
  }, [changed, busy])
  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (changed) onSave()
  }
  return (
    <form ref={form} tabIndex={-1} onSubmit={submit} className="max-w-3xl outline-none">
      <fieldset disabled={busy} className="flex min-w-0 flex-col gap-5">
        <Rows>{children}</Rows>
        <ErrorNote error={error} />
        {changed && (
          <div className="dock-in flex flex-wrap items-center gap-2">
            <Button type="submit" variant="primary" busy={busy}>
              {t('save')}
            </Button>
            <Button variant="quiet" onClick={onReset}>
              {t('undo_changes')}
            </Button>
            <span role="status" className="text-[13px] text-ink-2">
              {t('unsaved')}
            </span>
          </div>
        )}
      </fieldset>
    </form>
  )
}

/** Around a dialog that keeps its own values: leaving the page asks as soon as something was typed in it. */
export function Typed({ id, children }: { id: PageId; children: ReactNode }) {
  const [typed, setTyped] = useState(false)
  useMarkUnsaved(id, typed)
  return (
    <div className="contents" onInput={() => setTyped(true)}>
      {children}
    </div>
  )
}

/** Which rows of a long list are shown, and the way to the others. */
export function Pager({
  part,
  list,
  onGo,
}: {
  part: Part<unknown>
  /** What begins again at its top with another page. */
  list: RefObject<HTMLElement | null>
  onGo: (page: number) => void
}) {
  const { t } = useI18n()
  if (part.pages < 2) return null
  const go = (page: number) => {
    onGo(page)
    list.current?.focus({ preventScroll: true })
    list.current?.scrollIntoView({ block: 'nearest' })
  }
  return (
    <nav aria-label={t('part_pages')} className="mt-3 flex items-center justify-between gap-4 text-[13px] text-ink-2">
      <p role="status" className="tabular-nums">
        {t('part_of', { from: part.from, to: part.to, n: part.total })}
      </p>
      <div className="flex items-center gap-1">
        <IconButton label={t('part_before')} disabled={part.at === 1} onClick={() => go(part.at - 1)}>
          <ChevronLeft size={18} />
        </IconButton>
        <span className="min-w-12 text-center tabular-nums">
          {part.at} / {part.pages}
        </span>
        <IconButton label={t('part_next')} disabled={part.at === part.pages} onClick={() => go(part.at + 1)}>
          <ChevronRight size={18} />
        </IconButton>
      </div>
    </nav>
  )
}

/** A link that leaves OTCenter. It opens beside it and says so. */
export function External({ to, children, className }: { to: string; children: ReactNode; className?: string }) {
  const { t } = useI18n()
  return (
    <a
      href={to}
      target="_blank"
      rel="noopener noreferrer"
      title={t('opens_outside')}
      className={cx(
        'inline-flex max-w-full items-center gap-1 font-medium text-accent [overflow-wrap:anywhere] hover:underline',
        className,
      )}
    >
      {children}
      <ArrowUpRight size={15} className="shrink-0" aria-hidden="true" />
      <span className="sr-only">({t('opens_outside')})</span>
    </a>
  )
}

/** The first letters of somebody's name in a circle. */
export const Initials = ({ name, off, large }: { name: string; off?: boolean; large?: boolean }) => (
  <span
    aria-hidden="true"
    className={cx(
      'grid shrink-0 place-items-center rounded-full font-semibold',
      large ? 'size-14 text-lg' : 'size-9 text-[13px]',
      off ? 'border border-dashed border-line-strong text-ink-3' : 'bg-raised text-ink',
    )}
  >
    {name}
  </span>
)
