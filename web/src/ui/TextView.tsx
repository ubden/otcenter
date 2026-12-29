import { memo, type Ref, useMemo } from 'react'
import type { LineRow, TextView as View } from '../api/types'
import { useI18n } from '../i18n'
import { cx } from './base'
import { changedWords, changeStarts, type Piece } from './diff'
import { Rungs } from './Rungs'
import { Gap, TONE } from './rows'

/** Height of one line of text. */
const LINE = 20
/** So many lines are laid out together, and only when they come into view. */
const TOGETHER = 300
const TAB = 2

const SIGN = { same: ' ', gap: ' ', changed: ' ', added: '+', removed: '−' }

interface Props {
  view: View
  /** Asks for the unchanged part before the change with this number, counted from 0. */
  onExpand: (before: number) => void
  /** Rungs are written as in Logix. */
  logix?: boolean
  /** A name that stays marked wherever it is used. */
  tag?: string
  onTag?: (tag: string | undefined) => void
  ref?: Ref<HTMLDivElement>
}

/**
 * A text of a version, alone or with what changed in it. Every changed stretch carries
 * `data-mark` and the first row of it `data-change`, for the map and for stepping through.
 */
export function TextView({ view, onExpand, logix, tag, onTag, ref }: Props) {
  const { t } = useI18n()
  return (
    <div ref={ref} className="overflow-x-auto">
      {view.type === 'lines' ? (
        <Lines rows={view.rows} onExpand={onExpand} />
      ) : (
        <Rungs rows={view.rows} onExpand={onExpand} logix={logix} tag={tag} onTag={onTag} />
      )}
      {view.truncated && (
        <p className="sticky left-0 border-t border-line px-4 py-3 text-[13px] text-ink-2">{t('diff_truncated')}</p>
      )}
    </div>
  )
}

interface Run {
  kind: LineRow['kind']
  rows: LineRow[]
  /** Number of the change that begins here. */
  start?: number
  /** Changes above this run. */
  before: number
}

/** Neighbouring lines of one kind: they need one element instead of one for each line. */
function runs(rows: LineRow[]) {
  const out: Run[] = []
  const starts = changeStarts(rows)
  rows.forEach((r, i) => {
    const last = out.at(-1)
    if (last?.kind === r.kind && r.kind !== 'gap' && last.rows.length < TOGETHER) last.rows.push(r)
    else out.push({ kind: r.kind, rows: [r], ...starts[i]! })
  })
  return out
}

const shownLength = (text: string) => text.length + (TAB - 1) * (text.split('\t').length - 1)

function Lines({ rows, onExpand }: { rows: LineRow[]; onExpand: (before: number) => void }) {
  const { t } = useI18n()
  const list = useMemo(() => runs(rows), [rows])
  const marked = useMemo(() => changedWords(rows), [rows])
  const compared = rows.some((r) => r.kind !== 'same')
  const digits = String(rows.reduce((n, r) => Math.max(n, r.new ?? 0, r.old ?? 0), 0)).length
  // Rows that are not laid out yet do not know their width, so it is said here.
  const longest = rows.reduce((n, r) => Math.max(n, shownLength(r.text)), 0)
  const beside = (compared ? 2 : 1) * (digits + 2) + 3
  return (
    <div
      className="font-mono text-[12.5px]"
      style={{ minWidth: `calc(${longest + beside}ch + 24px)`, lineHeight: `${LINE}px`, tabSize: TAB }}
    >
      {list.map((run, i) =>
        run.kind === 'gap' ? (
          <Gap key={i} label={t('diff_gap', { n: run.rows[0]!.count })} onClick={() => onExpand(run.before)} />
        ) : (
          <RunOfLines key={i} run={run} marked={marked} compared={compared} digits={digits} />
        ),
      )}
    </div>
  )
}

const RunOfLines = memo(function RunOfLines({
  run: { rows, kind, start },
  marked,
  compared,
  digits,
}: {
  run: Run
  marked: Map<LineRow, Piece[]>
  compared: boolean
  digits: number
}) {
  const { t } = useI18n()
  const numbers = (of: 'old' | 'new') => (
    <pre className="pr-[1ch] text-right" style={{ width: `${digits + 2}ch` }}>
      {rows.map((r) => r[of] ?? '').join('\n')}
    </pre>
  )
  return (
    <div
      className={cx('flex', TONE[kind])}
      data-mark={kind === 'same' ? undefined : kind}
      data-change={start}
      style={{ contentVisibility: 'auto', height: rows.length * LINE }}
    >
      <div aria-hidden="true" className="sticky left-0 flex shrink-0 bg-inherit text-ink-3 tabular-nums select-none">
        {compared && numbers('old')}
        {numbers('new')}
        <pre className={cx('w-[3ch] text-center font-medium', kind === 'added' ? 'text-add' : 'text-del')}>
          {rows.map(() => SIGN[kind]).join('\n')}
        </pre>
      </div>
      {(kind === 'added' || kind === 'removed') && <span className="sr-only">{t(`kind_${kind}`)}</span>}
      <pre className="pr-6">
        {kind === 'same'
          ? rows.map((r) => r.text).join('\n')
          : rows.map((r, k) => (
              <span key={k}>
                {marked.get(r)?.map((p, n) =>
                  p.changed ? (
                    <mark key={n} className="rounded-[3px] bg-(--mark) text-inherit">
                      {p.text}
                    </mark>
                  ) : (
                    p.text
                  ),
                ) ?? r.text}
                {k < rows.length - 1 && '\n'}
              </span>
            ))}
      </pre>
    </div>
  )
})
