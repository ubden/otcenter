import { ChevronsUpDown } from 'lucide-react'
import { type Ref, useImperativeHandle, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { changeStarts } from '../../../ui/diff'
import { TONE } from '../../../ui/rows'
import { still } from '../../../ui/scroll'
import { inSight, type Row, type Sheet } from './table'

const ROW = 34
const SIGN = { same: '', changed: '', added: '+', removed: '−' }

export interface SheetHandle {
  /** Goes to the change with this number, counted from 0. */
  go: (change: number) => void
}

/**
 * A table with its own scroll bars. Only the rows in sight are drawn, so twenty thousand
 * lines of a log move like twenty.
 */
export function SheetView({
  sheet,
  rows,
  compared,
  label,
  at,
  onExpand,
  ref,
}: {
  sheet: Sheet
  rows: Row[]
  compared: boolean
  label: string
  /** The change a person has stepped to. */
  at: number | undefined
  onExpand: () => void
  ref?: Ref<SheetHandle>
}) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const [seen, setSeen] = useState({ top: 0, height: 640 })
  const starts = useMemo(() => changeStarts(rows), [rows])
  const { columns } = sheet
  const digits = String(sheet.lines.reduce((n, l) => Math.max(n, l.new ?? 0, l.old ?? 0), 0)).length
  const [from, to] = inSight(seen.top, seen.height, ROW, rows.length)
  const look = () => {
    const el = box.current
    if (el) setSeen({ top: el.scrollTop, height: el.clientHeight })
  }
  useLayoutEffect(() => {
    const el = box.current
    if (!el) return
    const watcher = new ResizeObserver(look)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])
  useImperativeHandle(
    ref,
    () => ({
      go: (change) => {
        const row = starts.findIndex((s) => s.start === change)
        const el = box.current
        if (row < 0 || !el) return
        const top = Math.max(0, row * ROW - el.clientHeight / 3)
        // On a narrow screen the changed cell may stand far to the right.
        const r = rows[row]!
        const cell = r.kind === 'changed' ? Math.min(...r.before!.keys()) : 0
        const [first, ...heads] = el.querySelectorAll<HTMLElement>('th')
        const [x, width, fixed] = [heads[cell]!.offsetLeft, heads[cell]!.offsetWidth, first!.offsetWidth]
        const isSeen = x >= el.scrollLeft + fixed && x + width <= el.scrollLeft + el.clientWidth
        const left = isSeen ? el.scrollLeft : Math.max(0, x + width / 2 - (el.clientWidth + fixed) / 2)
        const far = Math.abs(top - el.scrollTop) > el.clientHeight * 2
        el.scrollTo({ top, left, behavior: far || still() ? 'instant' : 'smooth' })
        el.scrollIntoView({ block: 'nearest', behavior: still() ? 'instant' : 'smooth' })
      },
    }),
    [starts, rows],
  )
  const named = columns.some((c) => c.name)
  const span = columns.length + 1
  return (
    <section
      ref={box}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the keyboard scrolls the table
      tabIndex={0}
      aria-label={label}
      onScroll={look}
      className="relative max-h-[min(70vh,44rem)] overflow-auto rounded-2xl border border-line bg-panel shadow-panel"
    >
      <table
        className="min-w-full table-fixed border-separate border-spacing-0 text-[13px] tabular-nums"
        aria-rowcount={rows.length + 1}
      >
        <colgroup>
          <col style={{ width: `calc(${digits + 2}ch + 34px)` }} />
          {columns.map((c, i) => (
            <col key={i} style={{ width: `calc(${c.width + 1}ch + 28px)` }} />
          ))}
        </colgroup>
        <thead>
          <tr aria-rowindex={1}>
            <Head className="left-0 z-2 pl-4 text-left font-normal text-ink-3">
              <span className="sr-only">{t('data_line')}</span>
              <span aria-hidden="true">#</span>
            </Head>
            {columns.map((c, i) => (
              <Head
                key={i}
                className={cx(
                  'font-semibold',
                  c.number ? 'text-right' : 'text-left',
                  !named && 'font-normal text-ink-3',
                  c.kind === 'added' && 'text-add',
                  c.kind === 'removed' && 'text-del line-through',
                )}
              >
                <span title={c.name}>{c.name || (named ? '' : t('data_column', { n: i + 1 }))}</span>
                {c.kind !== 'same' && <span className="sr-only"> ({t(`kind_${c.kind}`)})</span>}
              </Head>
            ))}
          </tr>
        </thead>
        {from > 0 && <Space height={from * ROW} span={span} />}
        <tbody>
          {rows.slice(from, to).map((r, k) => {
            const index = from + k
            if (r.kind === 'gap')
              return (
                <tr key={index} aria-rowindex={index + 2} style={{ height: ROW }}>
                  <td colSpan={span} className="border-b border-line bg-raised p-0">
                    <button
                      type="button"
                      onClick={onExpand}
                      className="group sticky left-0 flex h-full items-center gap-2.5 px-4 text-ink-2 hover:text-ink focus-visible:-outline-offset-2"
                    >
                      <ChevronsUpDown size={14} className="text-ink-3 group-hover:text-ink" />
                      {t('data_same_lines', { n: r.count })}
                    </button>
                  </td>
                </tr>
              )
            const start = starts[index]!
            const here = at !== undefined && r.kind !== 'same' && (start.start ?? start.before - 1) === at
            return (
              <tr key={index} aria-rowindex={index + 2} className={TONE[r.kind]} style={{ height: ROW }}>
                <td
                  className={cx(
                    'sticky left-0 z-1 border-b border-line bg-inherit pl-4 text-ink-3 select-none',
                    here && 'shadow-[inset_3px_0_0_var(--accent)]',
                  )}
                >
                  {r.new ?? r.old}
                  {SIGN[r.kind] && (
                    <span
                      aria-hidden="true"
                      className={cx('ml-1.5 font-mono font-medium', r.kind === 'added' ? 'text-add' : 'text-del')}
                    >
                      {SIGN[r.kind]}
                    </span>
                  )}
                  {(r.kind === 'added' || r.kind === 'removed') && (
                    <span className="sr-only">{t(`kind_${r.kind}`)}</span>
                  )}
                </td>
                {columns.map((c, i) => {
                  const [cell, before] = [r.cells[i] ?? '', r.before?.get(i)]
                  const now = cell || (before === undefined ? '' : t('data_empty'))
                  return (
                    <td
                      key={i}
                      title={cell.length > c.width ? cell : undefined}
                      className={cx(
                        'truncate border-b border-line px-3.5',
                        c.number && 'text-right',
                        compared && c.kind === 'added' && r.kind !== 'removed' && 'bg-add-soft',
                        c.kind === 'removed' && 'bg-del-soft text-ink-2',
                        before !== undefined && 'bg-add-soft font-semibold',
                      )}
                    >
                      {before !== undefined && (
                        <>
                          <del className="mr-2 font-normal text-del decoration-del/60">{before || t('data_empty')}</del>
                          <span className="sr-only">{t('data_became')} </span>
                        </>
                      )}
                      {before === undefined ? now : <ins className="no-underline">{now}</ins>}
                    </td>
                  )
                })}
              </tr>
            )
          })}
        </tbody>
        {to < rows.length && <Space height={(rows.length - to) * ROW} span={span} />}
      </table>
    </section>
  )
}

const Head = ({ className, children }: { className: string; children: React.ReactNode }) => (
  <th
    scope="col"
    className={cx('sticky top-0 z-1 h-10 truncate border-b border-line-strong bg-panel px-3.5', className)}
  >
    {children}
  </th>
)

/** Keeps the room of the rows that are not drawn. */
const Space = ({ height, span }: { height: number; span: number }) => (
  <tbody aria-hidden="true">
    <tr>
      <td colSpan={span} className="p-0" style={{ height }} />
    </tr>
  </tbody>
)
