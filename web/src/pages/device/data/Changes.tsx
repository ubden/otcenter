import { ArrowRight } from 'lucide-react'
import { useI18n } from '../../../i18n'
import type { CellChange, Told } from './table'

/** "Limon, Sıcaklık (°C): 65 → 67" */
function Cell({ c }: { c: CellChange }) {
  const { t } = useI18n()
  const column = c.column || (c.only ? '' : t('data_column', { n: c.place }))
  // The name of the line may be what changed.
  const line = c.line === c.to ? '' : c.line
  const value = (x: string) => x || t('data_empty')
  return (
    <span className="wrap-anywhere">
      {[line, column].filter(Boolean).join(', ') || c.line}:{' '}
      <span className="text-ink-2 tabular-nums">{value(c.from)}</span>{' '}
      <ArrowRight size={13} aria-hidden="true" className="inline align-[-2px] text-ink-3" />
      <span className="sr-only">{t('data_became')}</span>{' '}
      <span className="font-semibold text-ink tabular-nums">{value(c.to)}</span>
    </span>
  )
}

/** The first differences in words, and how many more there are. */
export function Changes({ told, most, className }: { told: Told; most: number; className?: string }) {
  const { t } = useI18n()
  const { cells, added, removed, columns } = told
  const names = (list: string[]) => [...list.slice(0, 4), ...(list.length > 4 ? ['…'] : [])].join(', ')
  const lines = [
    ...columns.map((c) => <span key={c.name}>{t(`data_column_${c.kind as 'added'}`, { name: c.name })}</span>),
    ...cells.map((c, i) => <Cell key={i} c={c} />),
    ...(added.length ? [<span key="+">{t('data_lines_added', { n: added.length, list: names(added) })}</span>] : []),
    ...(removed.length
      ? [<span key="-">{t('data_lines_removed', { n: removed.length, list: names(removed) })}</span>]
      : []),
  ]
  if (!lines.length) return null
  const shown = lines.slice(0, lines.length === most + 1 ? most + 1 : most)
  return (
    <ul className={className}>
      {shown.map((line, i) => (
        <li key={i} className="py-0.5">
          {line}
        </li>
      ))}
      {lines.length > shown.length && (
        <li className="py-0.5 text-ink-3">{t('data_changes_more', { n: lines.length - shown.length })}</li>
      )}
    </ul>
  )
}
