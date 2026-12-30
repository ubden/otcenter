import { type MouseEvent, memo, useMemo, useRef, useState } from 'react'
import type { Stream } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { useWidth } from '../../../ui/scroll'
import { tickLabel, ticks } from '../time'
import type { Moment } from './life'

const LANE = 74
/** Name of a lane, when there are two. */
const NAME = 18
const AXIS = 24
const SIDE = 14
/** A label needs this much room on each side. */
const LABEL = 15
/** Points nearer to each other than this get no label. */
const CROWD = 11
/** So close to a point, the pointer means it. */
const REACH = 40

/** Taller for more changed files; ten times as many add the same again. */
const stem = (m: Moment) => (m.nature === 'first' ? 16 : 14 + Math.min(24, 12 * Math.log10(m.v.changes.total + 0.6)))

const weight = (m: Moment) => (m.v.approved_by ? 100 : stem(m))

/**
 * The life of the program at its true pace: quiet months are long, a day of commissioning is
 * a dense group. Pressing a version goes to it in the story below, which holds the same for
 * the keyboard.
 */
export const LifeStrip = memo(function LifeStrip({
  moments,
  streams,
  chosen,
  onPick,
}: {
  moments: Moment[]
  streams: Stream[]
  chosen: string[]
  onPick: (m: Moment) => void
}) {
  const { t, when, locale } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const width = useWidth(box)
  const [over, setOver] = useState<Moment>()
  // Moves on once a minute, or every step of the pointer would shift and draw all points.
  const now = Math.ceil(Date.now() / 60_000) * 60_000
  const from = moments.at(-1)?.v.at ?? now
  const x = (at: number) => SIDE + ((at - from) / Math.max(1, now - from)) * (width - 2 * SIDE - 34)
  const lane = LANE + (streams.length > 1 ? NAME : 0)
  const base = (s: Stream) => streams.indexOf(s) * lane + lane - 12
  const height = streams.length * lane + AXIS
  const dense = moments.length > width / 14

  /**
   * Which points and numbers there is room for. Of versions on the same pixel only one could be seen:
   * an approved one, or else the largest change. Numbers must not touch: approved ones first, then newer ones.
   */
  const { drawn, labelled } = useMemo(() => {
    const drawn = new Set<string>()
    const out = new Set<string>()
    for (const s of streams) {
      const line = moments.filter((m) => m.v.stream === s)
      const best = new Map<number, Moment>()
      for (const m of line) {
        const other = best.get(Math.round(x(m.v.at)))
        if (!other || weight(m) > weight(other)) best.set(Math.round(x(m.v.at)), m)
      }
      for (const m of best.values()) drawn.add(m.v.id)
      const wanted = line.filter((m, i) => {
        const near = [line[i - 1], line[i + 1]].some((n) => n && Math.abs(x(n.v.at) - x(m.v.at)) <= CROWD)
        return !dense || !near || i === 0 || m.v.approved_by
      })
      const taken: number[] = []
      for (const m of wanted.toSorted((a, b) => Number(!!b.v.approved_by) - Number(!!a.v.approved_by))) {
        const at = x(m.v.at)
        if (taken.some((other) => Math.abs(other - at) < 2 * LABEL)) continue
        taken.push(at)
        out.add(m.v.id)
      }
    }
    return { drawn, labelled: out }
  }, [moments, streams, width])

  const find = (e: MouseEvent) => {
    const r = e.currentTarget.getBoundingClientRect()
    const [px, py] = [e.clientX - r.left, e.clientY - r.top]
    const s = streams[Math.min(streams.length - 1, Math.floor(py / lane))]
    let best: Moment | undefined
    for (const m of moments)
      if (m.v.stream === s && (!best || Math.abs(x(m.v.at) - px) < Math.abs(x(best.v.at) - px))) best = m
    return best && Math.abs(x(best.v.at) - px) <= REACH ? best : undefined
  }
  const pair = moments.filter((m) => chosen.includes(m.v.id))
  const end = width - SIDE - 34

  return (
    <div ref={box} className="relative" style={{ height }}>
      {!!width && (
        <svg
          width={width}
          height={height}
          aria-hidden="true"
          className={cx('block touch-manipulation', over && 'cursor-pointer')}
          onPointerMove={(e) => setOver(find(e))}
          onPointerLeave={() => setOver(undefined)}
          onClick={(e) => {
            // A finger has left before its click arrives, so the place is looked up again.
            const m = find(e)
            if (m) onPick(m)
          }}
        >
          {ticks(from, now, Math.max(2, Math.floor(width / 110))).map((tick) => (
            <g key={tick.at}>
              <path d={`M${Math.round(x(tick.at)) + 0.5} 8V${height - AXIS}`} stroke="var(--line)" />
              <text x={x(tick.at)} y={height - 5} textAnchor="middle" fontSize="12" fill="var(--ink-3)">
                {x(tick.at) > 20 && x(tick.at) < end - 24 ? tickLabel(tick, locale) : ''}
              </text>
            </g>
          ))}
          {pair.length === 2 && (
            <rect
              x={x(pair[1]!.v.at)}
              y={base(pair[0]!.v.stream) - 46}
              width={Math.max(2, x(pair[0]!.v.at) - x(pair[1]!.v.at))}
              height="46"
              fill="var(--accent-soft)"
            />
          )}
          {streams.map((s) => {
            const line = moments.filter((m) => m.v.stream === s)
            const y = base(s)
            // What runs in the device now is known; a project only has a last state.
            const until = s === 'device' ? end : x(line[0]!.v.at)
            return (
              <g key={s}>
                {streams.length > 1 && (
                  <text x="0" y={y - lane + 25} fontSize="12" fill="var(--ink-2)">
                    {t(`stream_${s}`)}
                  </text>
                )}
                <path d={`M${x(line.at(-1)!.v.at)} ${y}H${until}`} stroke="var(--ink)" strokeWidth="2" />
                {line.toReversed().map((m) => {
                  const on = chosen.includes(m.v.id) || over === m
                  const label = on || labelled.has(m.v.id)
                  if (!label && !drawn.has(m.v.id)) return null
                  return <Point key={m.v.id} m={m} x={x(m.v.at)} y={y} label={label} on={on} small={dense} />
                })}
              </g>
            )
          })}
          <text x={end + 7} y={height - 5} fontSize="12" fontWeight="600" fill="var(--ink)">
            {t('now')}
          </text>
          <path d={`M${end + 0.5} 8V${height - AXIS}`} stroke="var(--ink-3)" strokeDasharray="3 3" />
        </svg>
      )}
      {over && (
        <p
          className="pointer-events-none absolute z-10 w-max max-w-64 rounded-xl border border-line bg-panel px-3 py-2 text-[13px] shadow-pop"
          style={{
            bottom: height - base(over.v.stream) + stem(over) + 22,
            ...(x(over.v.at) > width / 2 ? { right: width - x(over.v.at) - 20 } : { left: x(over.v.at) - 20 }),
          }}
        >
          <span className="block font-semibold">
            v{over.v.number} · {t(`why_${over.v.reason}`)}
          </span>
          <span className="block text-ink-2 tabular-nums">{when(over.v.at)}</span>
        </p>
      )}
    </div>
  )
})

const Point = memo(function Point({
  m,
  x,
  y,
  label,
  on,
  small,
}: {
  m: Moment
  x: number
  y: number
  label: boolean
  on: boolean
  small: boolean
}) {
  const top = y - stem(m)
  const quiet = m.nature === 'same'
  const approved = !!m.v.approved_by
  const ink = on ? 'var(--accent)' : quiet ? 'var(--ink-3)' : 'var(--ink)'
  const r = small ? 2.6 : 4
  return (
    <g>
      <path d={`M${x} ${y}V${top}`} stroke={ink} strokeWidth={small ? 1 : 1.5} opacity={small && !on ? 0.5 : 1} />
      {m.nature === 'first' ? (
        <rect x={x - 4} y={top - 4} width="8" height="8" rx="1.5" fill={ink} />
      ) : (
        <circle
          cx={x}
          cy={top}
          r={r}
          fill={m.nature === 'logic' || on ? ink : 'var(--sheet)'}
          stroke={ink}
          strokeWidth={small ? 1.2 : 1.8}
        />
      )}
      {m.nature === 'open' && !on && <path d={`M${x} ${top - r}a${r} ${r} 0 0 0 0 ${2 * r}z`} fill={ink} />}
      {approved && <circle cx={x} cy={top} r="7.5" fill="none" stroke="var(--ok)" strokeWidth="1.8" />}
      {label && (
        <text
          x={x}
          y={top - (approved ? 12 : 9)}
          textAnchor="middle"
          fontSize="12"
          fontWeight="600"
          fill={on ? 'var(--accent)' : approved ? 'var(--ok)' : 'var(--ink)'}
          stroke="var(--sheet)"
          strokeWidth="4"
          paintOrder="stroke"
        >
          v{m.v.number}
        </text>
      )}
    </g>
  )
})
