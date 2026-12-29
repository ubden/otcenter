import type { UseQueryResult } from '@tanstack/react-query'
import { type FormEvent, type ReactNode, useEffect, useRef } from 'react'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Loading } from '../../ui/base'

/** Shows its content once the saved values are there. */
export function Ready<T>({ query, children }: { query: UseQueryResult<T>; children: (data: T) => ReactNode }) {
  if (query.data !== undefined) return children(query.data)
  if (query.error) return <ErrorNote error={query.error} onRetry={() => query.refetch()} />
  return <Loading className="px-0" />
}

/** Fields that are sent together. The buttons appear with the first change. */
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
    <form ref={form} tabIndex={-1} onSubmit={submit} className="outline-none">
      <fieldset disabled={busy} className="flex min-w-0 flex-col gap-5">
        {children}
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

/** The first letters of somebody's name in a circle. */
export const Initials = ({ name, off }: { name: string; off?: boolean }) => (
  <span
    aria-hidden="true"
    className={
      off
        ? 'grid size-9 shrink-0 place-items-center rounded-full border border-dashed border-line-strong text-[13px] font-semibold text-ink-3'
        : 'grid size-9 shrink-0 place-items-center rounded-full bg-raised text-[13px] font-semibold text-ink'
    }
  >
    {name}
  </span>
)
