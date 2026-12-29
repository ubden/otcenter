import { useLayoutEffect, useRef, useState } from 'react'
import type { LineRow, NumberedRung, RungRow, TextView as View } from '../api/types'
import { useI18n } from '../i18n'
import { cx } from './base'
import { differing, RungDrawing } from './ladder'

const TONE = {
  same: '',
  gap: '',
  changed: '',
  added: 'bg-add-soft [--mark:color-mix(in_srgb,var(--add)_28%,transparent)]',
  removed: 'bg-del-soft [--mark:color-mix(in_srgb,var(--del)_26%,transparent)]',
}
const SIGN = { same: '', gap: '', changed: '', added: '+', removed: '−' }

/** Rows in groups that the browser only lays out when they come into view. */
function chunks<T>(rows: T[], size: number) {
  return Array.from({ length: Math.ceil(rows.length / size) }, (_, i) => rows.slice(i * size, (i + 1) * size))
}

/** The part in the middle in which two lines differ, as positions in the first one. */
export function middle(a: string, b: string): [number, number] {
  let start = 0
  while (start < a.length && start < b.length && a[start] === b[start]) start++
  let end = 0
  while (end < a.length - start && end < b.length - start && a.at(-1 - end) === b.at(-1 - end)) end++
  return [start, a.length - end]
}

/** For every removed line the added line that replaced it, and the other way round. */
export function partners(rows: LineRow[]) {
  const out = new Map<LineRow, LineRow>()
  for (let i = 0; i < rows.length; i++) {
    if (rows[i]!.kind !== 'removed') continue
    let added = i
    while (rows[added]?.kind === 'removed') added++
    let end = added
    while (rows[end]?.kind === 'added') end++
    if (added - i === end - added)
      for (let k = 0; i + k < added; k++) {
        out.set(rows[i + k]!, rows[added + k]!)
        out.set(rows[added + k]!, rows[i + k]!)
      }
    i = end - 1
  }
  return out
}

export function TextView({ view, onExpand }: { view: View; onExpand: () => void }) {
  const { t } = useI18n()
  return (
    <div className="overflow-x-auto">
      {view.type === 'lines' ? (
        <Lines rows={view.rows} onExpand={onExpand} />
      ) : (
        <Rungs rows={view.rows} onExpand={onExpand} />
      )}
      {view.truncated && <p className="border-t border-line px-4 py-2 text-[13px] text-ink-2">{t('diff_truncated')}</p>}
    </div>
  )
}

function Gap({ count, onExpand }: { count: number; onExpand: () => void }) {
  const { t } = useI18n()
  return (
    <button
      type="button"
      onClick={onExpand}
      className="sticky left-0 block w-full border-y border-line bg-raised px-4 py-1 text-left font-sans text-[13px] text-ink-3 hover:text-ink"
    >
      {t('diff_gap', { n: count })}
    </button>
  )
}

function Lines({ rows, onExpand }: { rows: LineRow[]; onExpand: () => void }) {
  const pairs = partners(rows)
  return (
    <div className="min-w-max py-1 font-mono text-[12.5px] leading-5">
      {chunks(rows, 200).map((part, i) => (
        <div key={i} style={{ contentVisibility: 'auto', containIntrinsicSize: `auto ${part.length * 20}px` }}>
          {part.map((r, k) =>
            r.kind === 'gap' ? (
              <Gap key={k} count={r.count} onExpand={onExpand} />
            ) : (
              <div key={k} className={cx('flex', TONE[r.kind])}>
                <LineNumber n={r.old} />
                <LineNumber n={r.new} />
                <span className="w-5 shrink-0 text-center select-none">{SIGN[r.kind]}</span>
                <span className="pr-4 whitespace-pre">
                  <Line text={r.text} other={pairs.get(r)?.text} />
                </span>
              </div>
            ),
          )}
        </div>
      ))}
    </div>
  )
}

const LineNumber = ({ n }: { n: number | null }) => (
  <span className="w-12 shrink-0 pr-2 text-right text-ink-3 tabular-nums select-none">{n}</span>
)

function Line({ text, other }: { text: string; other?: string }) {
  if (other === undefined) return text || ' '
  const [from, to] = middle(text, other)
  return (
    <>
      {text.slice(0, from)}
      <span className="rounded-[2px] bg-(--mark)">{text.slice(from, to)}</span>
      {text.slice(to)}
    </>
  )
}

/** What stands beside a rung: number, sign and padding. */
const BESIDE = 84

function Rungs({ rows, onExpand }: { rows: RungRow[]; onExpand: () => void }) {
  const frame = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState(0)
  useLayoutEffect(() => {
    // The scrolling frame has the width that can be seen; this list grows with its longest rung.
    const seen = frame.current?.parentElement
    if (!seen) return
    const measure = () => setRoom(Math.min(860, Math.max(300, seen.clientWidth - BESIDE)))
    measure()
    const watch = new ResizeObserver(measure)
    watch.observe(seen)
    return () => watch.disconnect()
  }, [])
  return (
    <div ref={frame} className="min-w-max">
      {rows.map((r, i) =>
        r.kind === 'gap' ? (
          <Gap key={i} count={r.count} onExpand={onExpand} />
        ) : (
          <div
            key={i}
            className="border-b border-line"
            style={{ contentVisibility: 'auto', containIntrinsicSize: 'auto 84px' }}
          >
            {r.kind === 'changed' && r.old && r.new ? (
              <>
                <RungBlock r={r.old} room={room} tone="removed" marks={differing(r.old.rung, r.new.rung)} />
                <RungBlock r={r.new} room={room} tone="added" marks={differing(r.new.rung, r.old.rung)} />
              </>
            ) : (
              <RungBlock r={(r.new ?? r.old)!} room={room} tone={r.kind} />
            )}
          </div>
        ),
      )}
    </div>
  )
}

interface BlockProps {
  r: NumberedRung
  room: number
  tone: RungRow['kind']
  marks?: Set<string>
}

function RungBlock({ r, room, tone, marks }: BlockProps) {
  return (
    <div className={cx('flex py-2 pr-4', TONE[tone])}>
      <span className="w-12 shrink-0 pt-1 pr-2 text-right font-mono text-[12.5px] text-ink-3 select-none">
        {r.number}
      </span>
      <span className="w-5 shrink-0 pt-0.5 text-center font-mono select-none">{SIGN[tone]}</span>
      <div>
        {r.rung.comment && (
          <p className="mb-1 whitespace-pre-line text-ink-2" style={{ maxWidth: room }}>
            {r.rung.comment}
          </p>
        )}
        <RungDrawing rung={r.rung} room={room} marks={marks} />
      </div>
    </div>
  )
}
