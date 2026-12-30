import { type KeyboardEvent, type PointerEvent, useMemo, useRef, useState } from 'react'
import { useSamples } from '../../api/queries'
import type { Condition, Sample } from '../../api/types'
import { useI18n } from '../../i18n'
import { ErrorNote, Loading } from '../../ui/base'
import { Mark } from '../../ui/device'
import { useWidth } from '../../ui/scroll'
import { median, niceTop, type Series, type Slot, type Span, seriesOf } from './response'
import { tickLabel, ticks } from './time'

const HOURS = 24
const RIGHT = 8
const TOP = 26
const PLOT = 168
const LANE = TOP + PLOT + 8
const RIBBON = 6
const HEIGHT = LANE + RIBBON + 24
/** Width of one step, and how close two marks may stand. */
const STEP = 3
const MARK = 14
/** A gap is named from this width on. */
const NAMED = 92

const FILL: Record<Condition, string> = {
  ok: 'var(--rail)',
  reachable: 'var(--rail)',
  unknown: 'var(--line)',
  warning: 'var(--warn)',
  fault: 'var(--fault)',
  offline: 'var(--offline)',
}
const NOTABLE: Condition[] = ['fault', 'offline', 'warning', 'unknown']
/** Less than a millisecond is still not nothing. */
const shownMs = (ms: number) => Math.max(1, Math.round(ms))

/** How fast the device answered, what it did not answer, and its state on the ribbon below. */
export function ResponseChart({ device }: { device: string }) {
  const { t } = useI18n()
  const { data, dataUpdatedAt, error, refetch } = useSamples(device, HOURS)
  if (!data)
    return error ? (
      <ErrorNote error={error} onRetry={() => refetch()} />
    ) : (
      <Loading className="h-[250px] px-0 py-4 sm:px-0" />
    )
  if (data.length < 3) return <p className="text-ink-2">{t('chart_none')}</p>
  return <Chart samples={data} now={dataUpdatedAt} />
}

function Chart({ samples, now }: { samples: Sample[]; now: number }) {
  const { t, locale } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const width = useWidth(box)
  const top = niceTop(samples.reduce((n, s) => Math.max(n, s.latency_ms ?? 0), 4))
  // The scale stands on the left and needs room for its longest number.
  const left = 14 + 7 * `${top} ms`.length
  const plot = Math.max(1, width - left - RIGHT)
  const count = Math.max(1, Math.floor(plot / STEP))
  const to = Math.max(now, samples.at(-1)!.at)
  // A new device shows its short history at full width instead of a dot at the edge.
  const from = Math.max(to - HOURS * 3_600_000, Math.min(samples[0]!.at, to - 600_000))
  const series = useMemo(() => seriesOf(samples, from, to, count), [samples, from, to, count])
  const [picked, setPicked] = useState<number>()
  const slots = series.slots
  const at = picked === undefined ? undefined : slots.find((s) => s.index === picked)

  const pick = (e: PointerEvent) => {
    const index = (e.clientX - e.currentTarget.getBoundingClientRect().left - left) / (plot / count) - 0.5
    const near = slots.reduce((a, b) => (Math.abs(b.index - index) < Math.abs(a.index - index) ? b : a))
    // Nothing is known in the middle of a gap.
    setPicked(Math.abs(near.index - index) < 4 ? near.index : undefined)
  }
  const step = (e: KeyboardEvent) => {
    const here = at ? slots.indexOf(at) : slots.length
    const jump = e.shiftKey ? 10 : 1
    const next = { ArrowLeft: here - jump, ArrowRight: here + jump, Home: 0, End: slots.length - 1 }[e.key]
    if (e.key === 'Escape') setPicked(undefined)
    if (next === undefined) return
    e.preventDefault()
    setPicked(slots[Math.min(slots.length - 1, Math.max(0, next))]?.index)
  }
  const clock = (ms: number) => new Date(ms).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })
  const last = at ?? slots.at(-1)!
  const value = (s: Slot) => (s.mid == null ? t('chart_silent') : `${shownMs(s.mid)} ms`)

  return (
    <div>
      <Summary samples={samples} clock={clock} />
      <div ref={box} className="relative mt-3" style={{ height: HEIGHT }}>
        {!!width && (
          <div
            role="slider"
            tabIndex={0}
            aria-label={t('response_time')}
            aria-valuemin={0}
            aria-valuemax={slots.length - 1}
            aria-valuenow={slots.indexOf(last)}
            aria-valuetext={`${clock(last.at)}, ${value(last)}, ${t(`c_${last.condition}`)}`}
            className="touch-pan-y rounded-lg outline-offset-4"
            onKeyDown={step}
            onBlur={() => setPicked(undefined)}
            onPointerDown={pick}
            onPointerMove={pick}
            onPointerLeave={(e) => e.pointerType === 'mouse' && setPicked(undefined)}
          >
            <Drawing {...{ series, width, left, top, count, from, to, at }} />
          </div>
        )}
        {at && (
          <Tip at={at} x={left + ((at.index + 0.5) * plot) / count} width={width}>
            <p className="font-semibold tabular-nums">{value(at)}</p>
            {at.mid != null && shownMs(at.max) > shownMs(at.mid) && (
              <p className="text-ink-2 tabular-nums">{t('chart_slowest', { ms: shownMs(at.max) })}</p>
            )}
            {at.mid != null && at.failed > 0 && (
              <p className="text-ink-2">{t('chart_partly', { n: at.failed, all: at.checks })}</p>
            )}
            <p className="flex items-center gap-1.5 text-ink-2 tabular-nums">
              {clock(at.at)}
              <Mark c={at.condition} size={12} className="ml-1" />
              {t(`c_${at.condition}`)}
            </p>
          </Tip>
        )}
      </div>
      <Legend series={series} left={left} />
    </div>
  )
}

/** What the picture says, in one line. */
function Summary({ samples, clock }: { samples: Sample[]; clock: (at: number) => string }) {
  const { t } = useI18n()
  const answered = samples.filter((s) => s.latency_ms != null)
  // When somebody else answers for a device, its state can be unknown although nothing failed.
  const failed = samples.filter((s) => s.latency_ms == null && s.condition !== 'unknown').length
  if (!answered.length) return failed ? <p>{t('chart_all_silent', { n: failed })}</p> : null
  const slowest = answered.reduce((a, b) => (b.latency_ms! > a.latency_ms! ? b : a))
  return (
    <p className="max-w-prose text-ink-2">
      {t('chart_summary', {
        ms: shownMs(median(answered.map((s) => s.latency_ms!))),
        max: shownMs(slowest.latency_ms!),
        t: clock(slowest.at),
      })}{' '}
      {failed > 0 && (
        <span className="font-medium text-ink">{t('chart_failed', { n: failed, all: answered.length + failed })}</span>
      )}
    </p>
  )
}

/** Only the states that occur need a name. */
function Legend({ series, left }: { series: Series; left: number }) {
  const { t } = useI18n()
  const present = NOTABLE.filter((c) => series.states.some((s) => s.condition === c))
  if (!present.length) return null
  return (
    <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[13px] text-ink-2" style={{ paddingLeft: left }}>
      {present.map((c) => (
        <li key={c} className="inline-flex items-center gap-1.5">
          <Mark c={c} size={13} />
          {t(`c_${c}`)}
        </li>
      ))}
    </ul>
  )
}

function Tip({ at, x, width, children }: { at: Slot; x: number; width: number; children: React.ReactNode }) {
  return (
    <div
      key={at.index}
      className="pointer-events-none absolute top-7 z-10 rounded-xl border border-line bg-panel px-3 py-2 text-[13px] whitespace-nowrap shadow-pop"
      style={x > width / 2 ? { right: width - x + 12 } : { left: x + 12 }}
    >
      {children}
    </div>
  )
}

function Drawing({
  series,
  width,
  left,
  top,
  count,
  from,
  to,
  at,
}: {
  series: Series
  width: number
  /** Where the plot begins. */
  left: number
  /** The end of the scale in milliseconds. */
  top: number
  count: number
  from: number
  to: number
  at?: Slot
}) {
  const { t, locale } = useI18n()
  const plot = width - left - RIGHT
  const edge = (index: number) => left + (index * plot) / count
  const x = (index: number) => edge(index + 0.5)
  const time = (ms: number) => left + ((ms - from) / (to - from)) * plot
  const y = (ms: number) => TOP + (1 - ms / top) * PLOT
  const point = (i: number, ms: number) => `${x(i).toFixed(1)} ${y(ms).toFixed(1)}`
  const floor = TOP + PLOT

  return (
    <svg width={width} height={HEIGHT} aria-hidden="true" className="block" fontSize="12">
      <defs>
        <pattern id="no-checks" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
          <path d="M0 0V7" stroke="var(--line-strong)" strokeWidth="1.2" />
        </pattern>
      </defs>
      {[0, 0.5, 1].map((k) => (
        <g key={k}>
          <path d={`M${left} ${Math.round(y(top * k)) + 0.5}H${width - RIGHT}`} stroke="var(--line)" />
          <text x={left - 8} y={y(top * k) + 4} textAnchor="end" fill="var(--ink-3)">
            {k === 1 ? `${top} ms` : top * k}
          </text>
        </g>
      ))}
      {ticks(from, to, Math.max(2, Math.floor(plot / 72))).map((tick) => {
        const middle = time(tick.at)
        return (
          <g key={tick.at}>
            <path d={`M${Math.round(middle) + 0.5} ${LANE + RIBBON}v4`} stroke="var(--line-strong)" />
            {middle > left + 14 && middle < width - 22 && (
              <text x={middle} y={HEIGHT - 4} textAnchor="middle" fill="var(--ink-3)">
                {tickLabel(tick, locale)}
              </text>
            )}
          </g>
        )
      })}
      {series.gaps.map(([a, b]) => {
        const wide = time(b) - time(a)
        return (
          wide > 2 * STEP && (
            <g key={a}>
              <rect x={time(a) + 1} y={TOP} width={wide - 2} height={PLOT} fill="url(#no-checks)" opacity="0.55" />
              {wide > NAMED && (
                <text
                  x={time(a) + wide / 2}
                  y={floor - 10}
                  textAnchor="middle"
                  fill="var(--ink-2)"
                  stroke="var(--sheet)"
                  strokeWidth="5"
                  paintOrder="stroke"
                >
                  {t('chart_gap')}
                </text>
              )}
            </g>
          )
        )
      })}
      {series.failures.map((s) => (
        <rect
          key={s.from}
          x={edge(s.from)}
          y={TOP}
          width={Math.max(2, edge(s.to) - edge(s.from))}
          height={PLOT}
          fill="var(--offline)"
          opacity="0.24"
        />
      ))}
      {series.lines.map((line) => (
        <g key={line[0]!.index}>
          <path
            d={`M${line.map((s) => point(s.index, s.max)).join('L')}L${line
              .toReversed()
              .map((s) => point(s.index, s.min))
              .join('L')}Z`}
            fill="var(--accent)"
            stroke="var(--accent)"
            strokeWidth="1"
            strokeLinejoin="round"
            opacity="0.22"
          />
          <path
            d={`M${line.map((s) => point(s.index, s.mid!)).join('L')}${line.length < 2 ? 'h0.1' : ''}`}
            fill="none"
            stroke="var(--accent)"
            strokeWidth="2"
            strokeLinejoin="round"
            strokeLinecap="round"
          />
        </g>
      ))}
      {series.states.map((s) => (
        <rect
          key={s.from}
          x={edge(s.from)}
          y={LANE}
          width={Math.max(2, edge(s.to) - edge(s.from))}
          height={RIBBON}
          fill={FILL[s.condition]}
        />
      ))}
      {marksOf(series, (s) => (edge(s.from) + edge(s.to)) / 2).map((m) => (
        <g key={`${m.condition}${m.x}`}>
          <path d={`M${m.x} ${TOP - 6}V${floor}`} stroke={FILL[m.condition]} strokeDasharray="2 3" opacity="0.7" />
          <g transform={`translate(${m.x - 7} 2)`}>
            <Mark c={m.condition} size={14} />
          </g>
        </g>
      ))}
      {at && (
        <>
          <path d={`M${x(at.index)} ${TOP - 6}V${LANE + RIBBON}`} stroke="var(--ink)" />
          {at.mid != null && (
            <circle cx={x(at.index)} cy={y(at.mid)} r="5" fill="var(--accent)" stroke="var(--sheet)" strokeWidth="2" />
          )}
        </>
      )}
    </svg>
  )
}

/** Marks above the plot for faults, warnings and silence; the graver one where they would overlap. */
function marksOf(series: Series, middle: (s: Span) => number) {
  const out: { x: number; condition: Condition }[] = []
  for (const c of ['fault', 'offline', 'warning'] as const)
    for (const s of series.states) {
      const x = middle(s)
      if (s.condition === c && out.every((m) => Math.abs(m.x - x) >= MARK)) out.push({ x, condition: c })
    }
  return out
}
