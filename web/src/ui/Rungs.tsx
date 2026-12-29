import { memo, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { NumberedRung, RungRow } from '../api/types'
import { useI18n } from '../i18n'
import { cx } from './base'
import { changeStarts, leaves, type Marks, type Piece, rungMarks, words } from './diff'
import { layout, RungDrawing, type Tone } from './ladder'
import { useNear } from './near'
import { Gap, TONE } from './rows'

/** Number and sign beside a rung, and its two rails. */
const GUTTER = 54
const RAILS = 6
/** From this width on, the two states of a rung stand side by side. */
const PAIR = 820
const WIDEST = 1240
/** Rungs that are drawn together, this many pixels before they come into view. */
const TOGETHER = 8
const AHEAD = 1200

interface Item {
  row: RungRow
  /** See `changeStarts`. */
  start?: number
  before: number
}

/** Whether a rung uses this name. */
const uses = (r: NumberedRung | null, tag: string) =>
  !!r && [...leaves(r.rung.series)].some((e) => e.args.includes(tag))

export function Rungs({
  rows,
  onExpand,
  logix,
  tag,
  onTag,
}: {
  rows: RungRow[]
  onExpand: (before: number) => void
  logix?: boolean
  tag?: string
  onTag?: (tag: string | undefined) => void
}) {
  const frame = useRef<HTMLDivElement>(null)
  const [seen, setSeen] = useState(0)
  const [over, setOver] = useState<string>()
  useLayoutEffect(() => {
    // The scrolling frame has the width that can be seen; this list grows with its longest rung.
    const view = frame.current?.parentElement
    if (!view) return
    const measure = () => setSeen(Math.min(WIDEST, view.clientWidth))
    measure()
    const watcher = new ResizeObserver(measure)
    watcher.observe(view)
    return () => watcher.disconnect()
  }, [])
  const chunks = useMemo(() => {
    const starts = changeStarts(rows)
    const items = rows.map((row, i): Item => ({ row, ...starts[i]! }))
    return Array.from({ length: Math.ceil(items.length / TOGETHER) }, (_, i) =>
      items.slice(i * TOGETHER, (i + 1) * TOGETHER),
    )
  }, [rows])
  const shown = over ?? tag
  const at = (e: React.SyntheticEvent) => (e.target as Element).closest<SVGElement>('[data-tag]')?.dataset.tag

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: pointing marks a name; the search above does it by keyboard
    // biome-ignore lint/a11y/useKeyWithClickEvents: see above
    <div
      ref={frame}
      className="ladder min-w-max pb-1"
      onPointerOver={(e) => e.pointerType === 'mouse' && setOver(at(e))}
      onPointerLeave={() => setOver(undefined)}
      onClick={(e) => {
        const name = at(e)
        if (name) onTag?.(name === tag ? undefined : name)
      }}
    >
      {shown && (
        <style>{`.ladder [data-tag="${CSS.escape(shown)}"] .tag-back { fill: var(--accent-soft); stroke: var(--accent); }`}</style>
      )}
      {!!seen &&
        chunks.map((items, i) => (
          <Chunk key={i} items={items} seen={seen} logix={logix} tag={tag} onExpand={onExpand} />
        ))}
    </div>
  )
}

const singleRoom = (seen: number) => Math.max(240, seen - GUTTER - RAILS)
const halfRoom = (seen: number) => Math.floor(seen / 2) - GUTTER - RAILS

/** About as high as the drawing will be, so that the page does not jump. */
function height(r: RungRow, seen: number) {
  if (r.kind === 'gap') return 32
  const one = (n: NumberedRung | null, room: number) =>
    n ? layout(n.rung, room).h + (n.rung.comment ? 12 + 20 * n.rung.comment.split('\n').length : 6) : 0
  if (r.kind !== 'changed') return one(r.new ?? r.old, singleRoom(seen))
  return seen >= PAIR
    ? Math.max(one(r.old, halfRoom(seen)), one(r.new, halfRoom(seen)))
    : one(r.old, singleRoom(seen)) + one(r.new, singleRoom(seen))
}

const Chunk = memo(function Chunk({
  items,
  seen,
  logix,
  tag,
  onExpand,
}: {
  items: Item[]
  seen: number
  logix?: boolean
  tag?: string
  onExpand: (before: number) => void
}) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const near = useNear(box, AHEAD)
  const heights = useMemo(() => items.map((x) => height(x.row, seen)), [items, seen])
  const used = (row: RungRow) => row.kind !== 'gap' && !!tag && (uses(row.new, tag) || uses(row.old, tag))
  // Far away only the marks count, so unchanged rungs share one empty element.
  const blocks: { first: number; height: number }[] = []
  items.forEach(({ row }, i) => {
    const last = blocks.at(-1)
    const plain = (r: RungRow) => r.kind === 'same' && !used(r)
    if (!near && last && plain(row) && plain(items[last.first]!.row)) last.height += heights[i]!
    else blocks.push({ first: i, height: heights[i]! })
  })
  return (
    <div ref={box}>
      {blocks.map(({ first, height }) => {
        const { row, start, before } = items[first]!
        if (row.kind === 'gap')
          return <Gap key={first} label={t('diff_gap_rungs', { n: row.count })} onClick={() => onExpand(before)} />
        return (
          <div
            key={first}
            data-mark={row.kind === 'same' ? undefined : row.kind}
            data-change={start}
            data-use={used(row) ? '' : undefined}
            // Heights must be right at once, because jumps are measured by them.
            className="transition-none"
            style={near ? undefined : { height }}
          >
            {near && <RungView row={row} seen={seen} logix={logix} />}
          </div>
        )
      })}
    </div>
  )
})

const RungView = memo(function RungView({ row, seen, logix }: { row: RungRow; seen: number; logix?: boolean }) {
  const { t } = useI18n()
  const { old, new: now, kind } = row
  if (kind !== 'changed' || !old || !now) {
    const tone = kind === 'added' || kind === 'removed' ? kind : undefined
    return <Rung r={(now ?? old)!} room={singleRoom(seen)} tone={tone} whole logix={logix} />
  }
  const [gone, come] = rungMarks(old.rung, now.rung)
  const comments = words(old.rung.comment, now.rung.comment)
  const sameLogic = JSON.stringify(old.rung.series) === JSON.stringify(now.rung.series)
  const note = gone.size || come.size ? undefined : sameLogic ? 'rung_comment' : 'rung_wiring'
  const pair = seen >= PAIR
  const room = pair ? halfRoom(seen) : singleRoom(seen)
  return (
    <>
      {note && <p className="border-t border-line bg-raised px-4 py-1.5 text-[13px] text-ink-2">{t(note)}</p>}
      <div className={cx(pair && 'grid grid-cols-2')}>
        <Rung r={old} room={room} tone="removed" marks={gone} comment={comments?.[0]} logix={logix} />
        <Rung r={now} room={room} tone="added" marks={come} comment={comments?.[1]} logix={logix} />
      </div>
    </>
  )
})

/** One rung with its number, its comment and the two rails it hangs between. */
function Rung({
  r,
  room,
  tone,
  whole,
  marks,
  comment,
  logix,
}: {
  r: NumberedRung
  room: number
  tone?: Tone
  /** All of it is new or gone, instead of a part. */
  whole?: boolean
  marks?: Marks
  comment?: Piece[]
  logix?: boolean
}) {
  const { t } = useI18n()
  return (
    <div className={cx('flex', TONE[tone ?? 'same'], tone && !whole && 'rung-half')} data-tone={tone}>
      <div
        className="flex shrink-0 justify-end gap-1.5 pt-2 pr-2 font-mono text-[12.5px] text-ink-3 tabular-nums select-none"
        style={{ width: GUTTER }}
      >
        {tone && (
          <span
            role="img"
            aria-label={t(`kind_${tone}`)}
            className={cx('font-medium', tone === 'added' ? 'text-add' : 'text-del')}
          >
            {tone === 'added' ? '+' : '−'}
          </span>
        )}
        {r.number}
      </div>
      <div className="border-x-[3px] border-ink-2">
        {r.rung.comment && (
          <p className="px-3 pt-2 leading-5 whitespace-pre-line text-ink-2" style={{ maxWidth: room }}>
            {comment?.map((p, i) =>
              p.changed ? (
                <mark key={i} className="rounded-[3px] bg-(--mark) text-ink">
                  {p.text}
                </mark>
              ) : (
                p.text
              ),
            ) ?? r.rung.comment}
          </p>
        )}
        <div className={r.rung.comment ? 'pt-1' : 'pt-1.5'}>
          <RungDrawing rung={r.rung} room={room} marks={marks} tone={tone} logix={logix} />
        </div>
      </div>
    </div>
  )
}
