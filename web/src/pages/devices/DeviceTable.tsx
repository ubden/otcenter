import { ArrowDown, ArrowUp, HardDriveDownload, Monitor, RefreshCw } from 'lucide-react'
import { type KeyboardEvent, memo, type ReactNode, useEffect, useRef, useState } from 'react'
import { Link, useNavigate, useViewTransitionState } from 'react-router'
import { familyName, useCan } from '../../api/queries'
import { MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx, Select, Tick, working } from '../../ui/base'
import { alarming, DeviceArt, Mark, STATE_COLOR, useReason } from '../../ui/device'
import { hasScreen } from '../device/ScreenTab'
import { COLUMNS, type Column, type Row } from './rows'
import { keyOf, type Task } from './useBatch'

const ART = { w: 104, h: 58 }
/** One line per device where there is room for columns, a readable block where there is not. In
 *  between there is no column for the last contact, so that the names can be read. */
const GRID =
  'grid grid-cols-[72px_minmax(0,1fr)] gap-x-4 @4xl:gap-x-5 @4xl:grid-cols-[104px_minmax(0,1.45fr)_minmax(0,1.1fr)_minmax(0,1.15fr)_minmax(0,0.9fr)_minmax(138px,1fr)_84px] @6xl:grid-cols-[104px_minmax(0,1.25fr)_minmax(0,1.35fr)_minmax(0,1.15fr)_minmax(0,0.85fr)_minmax(126px,1fr)_82px_92px]'
const GRID_PICK =
  'grid grid-cols-[24px_72px_minmax(0,1fr)] gap-x-4 @4xl:gap-x-5 @4xl:grid-cols-[24px_104px_minmax(0,1.45fr)_minmax(0,1.1fr)_minmax(0,1.15fr)_minmax(0,0.9fr)_minmax(138px,1fr)_84px] @6xl:grid-cols-[24px_104px_minmax(0,1.25fr)_minmax(0,1.35fr)_minmax(0,1.15fr)_minmax(0,0.85fr)_minmax(126px,1fr)_82px_92px]'

interface Props {
  rows: Row[]
  sort: string
  onSort: (sort: string) => void
  picked: ReadonlySet<string>
  onPick: (ids: string[], on: boolean) => void
  busy: ReadonlySet<string>
  failed: ReadonlyMap<string, unknown>
  onRun: (task: Task, ids: string[]) => void
  /** Stands in the heading while devices are chosen. */
  selection: ReactNode
}

export function DeviceTable({ rows, sort, onSort, picked, onPick, busy, failed, onRun, selection }: Props) {
  const { t, error } = useI18n()
  const operator = useCan('operator')
  const by = sort.replace('-', '')
  const down = sort.startsWith('-')
  // A small device looks small beside a large one, but not so small that nobody knows it any more.
  const filling = (r: Row) => {
    const { width, height } = r.entry?.model.size ?? { width: 60, height: 60 }
    return Math.min(1, ART.w / (width + 2 * MARGIN), ART.h / (height + 2 * MARGIN))
  }
  const common = Math.min(0.42, ...rows.map(filling))
  const scaleOf = (r: Row) => common ** 0.35 * filling(r) ** 0.65
  const chosen = rows.filter((r) => picked.has(r.d.id)).length
  const grid = operator ? GRID_PICK : GRID
  // A short list is drawn whole, so that the browser can search in it.
  const size = rows.length > LONG ? PART : rows.length || 1
  const parts = Array.from({ length: Math.ceil(rows.length / size) }, (_, i) => rows.slice(i * size, (i + 1) * size))
  return (
    <div className="@container">
      <table className="block text-left" aria-rowcount={rows.length + 1}>
        <thead className="sticky top-0 z-10 block border-b border-line-strong bg-sheet text-[13px] text-ink-3">
          <tr className={cx(grid, 'relative min-h-12 items-center')}>
            {operator && (
              <th className="font-normal">
                <Tick
                  label={<span className="sr-only">{t('pick_all')}</span>}
                  className="-m-3 p-3"
                  checked={chosen > 0 && chosen === rows.length}
                  onChange={(e) =>
                    onPick(
                      rows.map((r) => r.d.id),
                      e.target.checked,
                    )
                  }
                />
              </th>
            )}
            <th className="col-span-2 font-normal @4xl:hidden">
              <Select
                value={sort}
                onChange={(e) => onSort(e.target.value)}
                aria-label={t('sort_by')}
                className="w-auto"
              >
                {COLUMNS.map((c) => (
                  <option key={c} value={c}>
                    {t('sort_by')}: {t(c)}
                  </option>
                ))}
                {down && (
                  <option value={sort}>
                    {t('sort_by')}: {t(by as Column)} ↓
                  </option>
                )}
              </Select>
            </th>
            <th className="hidden @4xl:block">
              <span className="sr-only">{t('drawing')}</span>
            </th>
            {COLUMNS.map((c) => (
              <th
                key={c}
                aria-sort={by === c ? (down ? 'descending' : 'ascending') : undefined}
                className={cx('hidden min-w-0 font-medium', c === 'last_seen' ? '@6xl:block' : '@4xl:block')}
              >
                <button
                  type="button"
                  onClick={() => onSort(by === c && !down ? `-${c}` : c)}
                  className={cx(
                    'group inline-flex min-h-8 max-w-full items-center gap-1 rounded text-left whitespace-nowrap hover:text-ink',
                    by === c && 'text-ink',
                  )}
                >
                  {t(c)}
                  {by === c && down ? (
                    <ArrowDown size={13} className="shrink-0" />
                  ) : (
                    <ArrowUp size={13} className={cx('shrink-0', by !== c && 'opacity-0 group-hover:opacity-50')} />
                  )}
                </button>
              </th>
            ))}
            {chosen > 0 && (
              <th className={cx('absolute inset-y-0 right-0 bg-sheet font-normal', operator ? 'left-10' : 'left-0')}>
                {selection}
              </th>
            )}
          </tr>
        </thead>
        {parts.map((list, i) => (
          <Part key={`${i} ${list.length}`} rows={list.length} lazy={parts.length > 1} near={i === 0}>
            {() =>
              list.map((r, n) => (
                <DeviceRow
                  key={r.d.id}
                  {...r}
                  // The heading is the first row.
                  index={i * PART + n + 2}
                  grid={grid}
                  scale={scaleOf(r)}
                  picked={operator ? picked.has(r.d.id) : undefined}
                  checking={busy.has(keyOf('check', r.d.id))}
                  fetching={busy.has(keyOf('backup', r.d.id)) || !!r.job}
                  failure={failed.has(r.d.id) ? error(failed.get(r.d.id)) : ''}
                  onPick={onPick}
                  onRun={onRun}
                />
              ))
            }
          </Part>
        ))}
      </table>
    </div>
  )
}

const LONG = 40
/** Rows that are drawn together. */
const PART = 8
/** Pixels: a row with its line, until the real height is known. */
const ROW = 85

/** A part of a long list. While it is far from the window only its height is there. */
function Part(p: { rows: number; lazy: boolean; near: boolean; children: () => ReactNode }) {
  const box = useRef<HTMLTableSectionElement>(null)
  const height = useRef(p.rows * ROW)
  const [near, setNear] = useState(p.near)
  useEffect(() => {
    const el = box.current
    if (!el || !p.lazy) return
    const watch = new IntersectionObserver(
      ([e]) => {
        if (!e) return
        // Whoever stands on a row with the keyboard keeps it.
        if (!e.isIntersecting && el.contains(document.activeElement)) return
        if (!e.isIntersecting && el.childElementCount) height.current = el.offsetHeight
        setNear(e.isIntersecting)
      },
      { root: el.closest('main'), rootMargin: '1000px 0px' },
    )
    watch.observe(el)
    return () => watch.disconnect()
  }, [p.lazy])
  const drawn = near || !p.lazy
  return (
    <tbody
      ref={box}
      className="block divide-y divide-line border-b border-line"
      style={drawn ? undefined : { height: height.current }}
      onKeyDown={walk}
    >
      {drawn && p.children()}
    </tbody>
  )
}

interface RowProps extends Row {
  index: number
  grid: string
  scale: number
  /** Not set for people who may not start anything. */
  picked: boolean | undefined
  checking: boolean
  /** Its backup is asked for, waiting or running. */
  fetching: boolean
  failure: string
  onPick: Props['onPick']
  onRun: Props['onRun']
}

const DeviceRow = memo(function DeviceRow(r: RowProps) {
  const { t, ago, duration } = useI18n()
  const go = useNavigate()
  const reason = useReason()
  const { d, s, c, entry, fetching, picked } = r
  const page = `/cihaz/${d.id}`
  // Its drawing flows to the page of the device and back.
  const leaving = useViewTransitionState(page)
  const bad = alarming(c)
  const why =
    r.failure ||
    reason(s) ||
    (bad && s ? duration(Date.now() - s.since) : s && s.mode !== 'unknown' ? t(`m_${s.mode}`) : '')
  const backup = r.backupAt ? ago(r.backupAt) : r.backupAt === 0 && !r.backupFailed ? t('none') : ''
  return (
    // The name is a link to the same page, for the keyboard.
    <tr
      aria-rowindex={r.index}
      onClick={(e) => {
        if ((e.target as HTMLElement).closest('a, button, label')) return
        // Somebody marked an address or a name to copy it.
        if (getSelection()?.toString()) return
        go(page, { viewTransition: true })
      }}
      className={cx(
        r.grid,
        'group relative cursor-pointer items-start py-3 transition-colors [contain-intrinsic-size:auto_84px] [content-visibility:auto] hover:bg-ink/4 focus-within:bg-ink/4 @4xl:-mx-3 @4xl:min-h-21 @4xl:px-3',
        picked && 'bg-accent-soft/60',
      )}
    >
      {picked !== undefined && (
        <td className="row-span-5 self-center @4xl:row-span-1">
          <Tick
            label={<span className="sr-only">{t('pick_one', { name: d.name })}</span>}
            // The whole start of the row, so that a near miss does not open the page.
            className="absolute inset-y-0 left-0 w-12 cursor-pointer *:my-auto @4xl:pl-3"
            checked={picked}
            onChange={(e) => r.onPick([d.id], e.target.checked)}
          />
        </td>
      )}
      <td className="row-span-5 grid h-14.5 place-items-center self-center @4xl:row-span-1">
        <span className="@max-4xl:scale-70" style={leaving ? { viewTransitionName: `device-${d.id}` } : undefined}>
          <DeviceArt model={entry?.model} status={s ?? null} scale={r.scale} className={entry ? '' : 'size-12'} />
        </span>
      </td>
      <td className="min-w-0 @max-4xl:flex @max-4xl:items-baseline @max-4xl:gap-2 @4xl:pt-2">
        <Link
          to={page}
          viewTransition
          data-row
          className="font-semibold wrap-anywhere group-hover:underline group-hover:decoration-ink/30 group-hover:underline-offset-3"
        >
          {d.name}
        </Link>
        {d.asset_tag && <span className="block shrink-0 truncate text-[13px] text-ink-3">{d.asset_tag}</span>}
      </td>
      <td className="min-w-0 @max-4xl:flex @max-4xl:items-baseline @max-4xl:gap-2 @4xl:pt-2">
        <span
          className={cx('flex shrink-0 items-center gap-1.5', bad ? cx('font-medium', STATE_COLOR[c]) : 'text-ink-2')}
        >
          <Mark c={c} />
          {t(`c_${c}`)}
        </span>
        {why && (
          <span
            className={cx('line-clamp-2 min-w-0 text-[13px] leading-snug', r.failure ? 'text-fault' : 'text-ink-3')}
            title={s?.error_text ?? why}
            role={r.failure ? 'alert' : undefined}
          >
            {why}
          </span>
        )}
      </td>
      <td className="min-w-0 @max-4xl:mt-1.5 @max-4xl:text-[13px] @max-4xl:text-ink-2 @4xl:pt-2">
        <span className="line-clamp-2" title={r.model}>
          <span className="@4xl:hidden">{r.model}</span>
          <span className="@max-4xl:hidden">{entry?.model.name ?? r.model}</span>
        </span>
        <span className="hidden truncate text-[13px] text-ink-3 @4xl:block">
          {entry && entry.vendor.id !== 'generic' && [entry.vendor.name, familyName(entry)].filter(Boolean).join(' · ')}
        </span>
      </td>
      <td
        title={r.area}
        className="min-w-0 @max-4xl:text-[13px] @max-4xl:wrap-anywhere @max-4xl:text-ink-2 @4xl:line-clamp-2 @4xl:pt-2"
      >
        {r.area}
        <span className="font-mono text-xs @4xl:hidden">{r.address && ` · ${r.address}`}</span>
      </td>
      <td className="hidden min-w-0 pt-2 @4xl:block">
        <span className="block truncate font-mono text-[13px] leading-5" title={r.address}>
          {r.address || '–'}
        </span>
        <span className="block truncate text-[13px] text-ink-3">{r.protocol}</span>
      </td>
      <td className="hidden pt-2 whitespace-nowrap text-ink-2 tabular-nums @6xl:block">
        <span key={s?.checked_at} className="fresh">
          {s?.last_seen ? ago(s.last_seen) : '–'}
        </span>
      </td>
      <td
        className={cx(
          'whitespace-nowrap text-ink-2 tabular-nums @4xl:block @4xl:pt-2',
          !r.backupAt && !r.backupFailed && !fetching && '@max-4xl:hidden',
          '@max-4xl:text-[13px]',
        )}
      >
        <span className="@4xl:hidden">{t('last_backup')}: </span>
        {fetching ? t('backup_running') : backup}
        {r.backupFailed && !fetching && (
          <span className={cx('inline-flex items-center gap-1.5 text-warn @4xl:flex', backup && 'ml-2 @4xl:ml-0')}>
            <Mark c="warning" />
            {t('backup_state_failed')}
          </span>
        )}
        {r.changed && !!r.backupAt && !r.backupFailed && !fetching && (
          <span className="ml-2 text-warn @4xl:ml-0 @4xl:block @4xl:text-[13px]">{t(`changed_${r.changed}`)}</span>
        )}
      </td>
      <RowActions {...r} />
    </tr>
  )
})

/** Shown on hover and focus in the free second line, so that nothing moves and nothing is covered. */
function RowActions({ d, c, entry, reads, picked, checking, fetching, onRun }: RowProps) {
  const { t } = useI18n()
  const operator = picked !== undefined
  const button =
    'grid size-8 place-items-center rounded-[9px] text-ink-2 hover:bg-ink/10 hover:text-ink aria-disabled:opacity-40'
  return (
    <td
      className={cx(
        'absolute right-3 bottom-1.5 hidden gap-0.5 transition-opacity @4xl:flex',
        !checking && !fetching && 'opacity-0 group-focus-within:opacity-100 group-hover:opacity-100',
      )}
    >
      {hasScreen(entry) && (
        <Link to={`/cihaz/${d.id}?sekme=screen`} viewTransition title={t('open_screen')} className={button}>
          <Monitor size={16} aria-label={t('open_screen')} />
        </Link>
      )}
      {operator && c !== 'none' && (
        <button
          type="button"
          title={t('check_now')}
          aria-label={t('check_now')}
          className={button}
          {...working(checking, () => onRun('check', [d.id]))}
        >
          <RefreshCw size={16} className={checking ? 'animate-spin' : ''} />
        </button>
      )}
      {operator && reads && (
        <button
          type="button"
          title={t(fetching ? 'backup_running' : 'backup_now')}
          aria-label={t(fetching ? 'backup_running' : 'backup_now')}
          className={button}
          {...working(fetching, () => onRun('backup', [d.id]))}
        >
          <HardDriveDownload size={16} className={fetching ? 'animate-pulse' : ''} />
        </button>
      )}
    </td>
  )
}

/** The arrow keys go from device to device. */
function walk(e: KeyboardEvent<HTMLElement>) {
  if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
  const row = (e.target as HTMLElement).closest('tr')
  const part = row?.parentElement
  const next =
    e.key === 'ArrowDown'
      ? (row?.nextElementSibling ?? part?.nextElementSibling?.firstElementChild)
      : (row?.previousElementSibling ?? part?.previousElementSibling?.lastElementChild)
  const link = next?.querySelector<HTMLElement>('[data-row]')
  if (!link) return
  e.preventDefault()
  link.focus()
}
