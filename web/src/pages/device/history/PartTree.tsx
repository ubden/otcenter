import { type KeyboardEvent, useEffect, useMemo, useRef, useState } from 'react'
import { useVersionText } from '../../../api/queries'
import type { ChangeKind, TextView } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, SearchInput } from '../../../ui/base'
import { type Leaf, treeRows } from './parts'
import { fileSize } from './words'

const ROW = 32
/** Rows drawn above and below the visible ones. */
const SPARE = 6
/** From this many parts on they can be searched. */
const MANY = 12

const SIGN: Record<ChangeKind, [string, string]> = {
  added: ['+', 'text-add'],
  removed: ['−', 'text-del'],
  changed: ['~', 'text-ink-3'],
}

/** The parts of a version, each with the size of its change. Only the visible rows are drawn. */
export function PartTree({
  leaves,
  active,
  version,
  older,
  onPick,
}: {
  leaves: Leaf[]
  active: number
  version: string
  older?: string
  onPick: (index: number) => void
}) {
  const { t } = useI18n()
  const [q, setQ] = useState('')
  const [top, setTop] = useState(0)
  const [room, setRoom] = useState(600)
  const view = useRef<HTMLDivElement>(null)
  const rows = useMemo(() => treeRows(leaves, q), [leaves, q])
  const at = rows.findIndex((r) => r.type === 'leaf' && r.index === active)

  useEffect(() => {
    const el = view.current
    if (!el) return
    const watcher = new ResizeObserver(() => setRoom(el.clientHeight))
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [])
  // The opened part stays visible when it was reached by stepping through the changes.
  useEffect(() => {
    const el = view.current
    if (!el || at < 0) return
    const y = at * ROW
    if (y < el.scrollTop) el.scrollTop = Math.max(0, y - ROW)
    else if (y + ROW > el.scrollTop + el.clientHeight) el.scrollTop = y + 2 * ROW - el.clientHeight
    if (el.contains(document.activeElement))
      el.querySelector<HTMLElement>('[aria-current]')?.focus({ preventScroll: true })
  }, [at])

  const step = (e: KeyboardEvent) => {
    const by = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0
    if (!by) return
    e.preventDefault()
    let next = at + by
    while (rows[next] && rows[next]!.type !== 'leaf') next += by
    const row = rows[next]
    if (row?.type !== 'leaf') return
    onPick(row.index)
  }
  const from = Math.max(0, Math.floor(top / ROW) - SPARE)
  const to = Math.ceil((top + room) / ROW) + SPARE

  return (
    <nav
      aria-label={t('parts')}
      className="flex min-h-0 min-w-0 flex-col gap-2 lg:sticky lg:top-19 lg:max-h-[calc(100dvh-7.5rem)]"
    >
      {leaves.length > MANY && <SearchInput value={q} onChange={setQ} placeholder={t('parts_search')} />}
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the arrow keys move between the buttons inside */}
      <div
        ref={view}
        onScroll={(e) => setTop(e.currentTarget.scrollTop)}
        onKeyDown={step}
        className="min-h-0 overflow-y-auto max-lg:max-h-56"
      >
        <ul className="relative" style={{ height: rows.length * ROW }}>
          {rows.slice(from, to).map((row, i) => (
            <li key={from + i} className="absolute inset-x-0" style={{ top: (from + i) * ROW, height: ROW }}>
              {row.type === 'leaf' ? (
                <button
                  type="button"
                  tabIndex={row.index === active || (at < 0 && from + i === 0) ? 0 : -1}
                  aria-current={row.index === active || undefined}
                  title={[row.leaf.item.path, row.leaf.text].filter(Boolean).join('\n')}
                  onClick={() => onPick(row.index)}
                  // The sign of a change already sets a part off from its folder.
                  style={{ paddingLeft: (row.inner ? 20 : 10) + (row.leaf.folder && !row.leaf.kind ? 12 : 0) }}
                  className={cx(
                    'flex size-full items-center gap-2 rounded-lg pr-2.5 text-left text-[13px] focus-visible:-outline-offset-2',
                    row.index === active
                      ? 'bg-accent-soft font-medium text-ink'
                      : 'text-ink-2 hover:bg-ink/5 hover:text-ink',
                  )}
                >
                  {row.leaf.kind && (
                    <span
                      className={cx('w-3 shrink-0 text-center font-mono font-medium', SIGN[row.leaf.kind][1])}
                      role="img"
                      aria-label={t(`kind_${row.leaf.kind}`)}
                    >
                      {SIGN[row.leaf.kind][0]}
                    </span>
                  )}
                  <Name name={row.leaf.name} />
                  <Amount leaf={row.leaf} version={version} older={older} />
                </button>
              ) : (
                <p
                  className={cx(
                    'flex h-full items-center truncate text-[13px]',
                    row.type === 'file' ? 'pl-2.5 font-semibold' : 'text-ink-3',
                    row.type === 'folder' && (row.inner ? 'pl-5' : 'pl-2.5'),
                  )}
                >
                  <span className="truncate">
                    {row.type === 'file' ? row.item.path : row.name.replaceAll('/', ' / ')}
                  </span>
                </p>
              )}
            </li>
          ))}
        </ul>
        {!rows.length && <p className="px-2.5 py-2 text-ink-2">{t('search_empty', { q })}</p>}
      </div>
    </nav>
  )
}

function Name({ name }: { name: string }) {
  const dot = name.lastIndexOf('.')
  return (
    <span className="min-w-0 flex-1 truncate">
      {dot > 0 ? name.slice(0, dot) : name}
      {dot > 0 && <span className="font-normal text-ink-3">{name.slice(dot)}</span>}
    </span>
  )
}

/** Lines or rungs that came and went. */
export function amount(view: TextView) {
  const count = (kind: 'added' | 'removed') =>
    (view.rows as { kind: string }[]).filter((r) => r.kind === kind || r.kind === 'changed').length
  return { added: count('added'), removed: count('removed') }
}

/** How much of a part changed: counted where it can be read, otherwise in bytes. */
function Amount({ leaf, version, older }: { leaf: Leaf; version: string; older?: string }) {
  const { item, text } = leaf
  if (older && text) return <Counted version={version} older={older} file={item.path} path={text} />
  return (
    <Bytes size={item.size} old={older ? item.oldSize : undefined} show={!text || !!older || item.texts.length < 2} />
  )
}

function Bytes({ size, old, show }: { size: number | null; old?: number | null; show: boolean }) {
  const { locale } = useI18n()
  if (!show) return null
  const by = size != null && old != null ? size - old : 0
  const text = by ? `${by > 0 ? '+' : '−'}${fileSize(Math.abs(by), locale)}` : fileSize(size ?? old ?? 0, locale)
  return <span className="shrink-0 text-xs font-normal text-ink-3 tabular-nums">{text}</span>
}

function Counted(q: { version: string; older: string; file: string; path: string }) {
  const { t } = useI18n()
  const { data } = useVersionText(q.version, { file: q.file, path: q.path, older: q.older, full: false })
  if (!data) return null
  const { added, removed } = amount(data)
  const all = added + removed
  const long = Math.min(34, 5 + 4 * Math.log2(all + 1))
  return (
    <span
      className="flex shrink-0 items-center gap-1.5 font-mono text-xs font-normal tabular-nums"
      title={t(data.type === 'ladder' ? 'amount_rungs' : 'amount_lines', { a: added, r: removed })}
    >
      {added > 0 && <span className="text-add">+{added}</span>}
      {removed > 0 && <span className="text-del">−{removed}</span>}
      <span aria-hidden="true" className="flex h-2 gap-px" style={{ width: long }}>
        {added > 0 && <span className="rounded-[2px] bg-add" style={{ flex: added }} />}
        {removed > 0 && <span className="rounded-[2px] border border-del" style={{ flex: removed }} />}
      </span>
    </span>
  )
}
