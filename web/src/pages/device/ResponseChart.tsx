import { useMemo, useState } from 'react'
import { useSamples } from '../../api/queries'
import type { Condition, Sample } from '../../api/types'
import { useI18n } from '../../i18n'

const HOURS = 24
const W = 720
const PLOT = 110
const LEFT = 44
const RIBBON = 8

/** Fewer points than pixels: keeps the slowest answer and the worst state of each step. */
function reduce(list: Sample[], from: number, to: number, steps: number) {
  const out: (Sample | undefined)[] = Array(steps).fill(undefined)
  const rank: Condition[] = ['ok', 'reachable', 'unknown', 'warning', 'offline', 'fault']
  for (const s of list) {
    const i = Math.min(steps - 1, Math.floor(((s.at - from) / (to - from)) * steps))
    const old = out[i]
    if (!old) out[i] = { ...s }
    else {
      if ((s.latency_ms ?? -1) > (old.latency_ms ?? -1)) old.latency_ms = s.latency_ms
      if (rank.indexOf(s.condition) > rank.indexOf(old.condition)) old.condition = s.condition
    }
  }
  return out
}

const FILL: Record<Condition, string> = {
  ok: 'var(--rail)',
  reachable: 'var(--rail)',
  unknown: 'var(--line)',
  warning: 'var(--warn)',
  fault: 'var(--fault)',
  offline: 'var(--offline)',
}

/** Response time as a line, with the state of the device on a ribbon below it. */
export function ResponseChart({ device }: { device: string }) {
  const { t, locale } = useI18n()
  const { data, dataUpdatedAt } = useSamples(device, HOURS)
  const [hover, setHover] = useState<number>()

  const chart = useMemo(() => {
    if (!data || data.length < 3) return null
    const to = Math.max(dataUpdatedAt, data.at(-1)!.at)
    // A new device shows its short history at full width instead of a dot at the edge.
    const from = Math.max(to - HOURS * 3_600_000, Math.min(data[0]!.at, to - 600_000))
    const steps = Math.min(240, Math.max(20, Math.floor(data.length)))
    const points = reduce(data, from, to, steps)
    const peak = Math.max(10, ...points.map((p) => p?.latency_ms ?? 0))
    const unit = 10 ** Math.floor(Math.log10(peak))
    const max = [1, 2, 5, 10].map((k) => k * unit).find((v) => v >= peak)!
    return { from, to, steps, points, max }
  }, [data, dataUpdatedAt])

  if (!chart) return <p className="px-4 py-5 text-ink-2">{t('chart_none')}</p>
  const { from, to, steps, points, max } = chart
  const x = (i: number) => LEFT + ((i + 0.5) / steps) * (W - LEFT)
  const y = (ms: number) => 8 + (1 - ms / max) * (PLOT - 8)
  const segments: string[] = []
  let open = false
  points.forEach((p, i) => {
    if (p?.latency_ms == null) {
      // An empty step is only a gap in sampling; a failed check breaks the line.
      if (p) open = false
      return
    }
    segments.push(`${open ? 'L' : 'M'}${x(i).toFixed(1)} ${y(p.latency_ms).toFixed(1)}`)
    open = true
  })
  const clock = (at: number) => new Date(at).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })
  const at = hover === undefined ? undefined : points[hover]
  const cell = (W - LEFT) / steps

  return (
    <div className="relative px-4 pt-3 pb-3">
      <svg
        viewBox={`0 0 ${W} ${PLOT + RIBBON + 28}`}
        className="w-full"
        role="img"
        aria-label={`${t('response_time')}, ${t('last_24h')}`}
        onPointerMove={(e) => {
          const box = e.currentTarget.getBoundingClientRect()
          const i = Math.floor((((e.clientX - box.left) / box.width) * W - LEFT) / cell)
          setHover(i >= 0 && i < steps ? i : undefined)
        }}
        onPointerLeave={() => setHover(undefined)}
      >
        {[0, 0.5, 1].map((k) => (
          <g key={k}>
            <path d={`M${LEFT} ${y(max * k)}H${W}`} stroke="var(--line)" strokeWidth="1" />
            <text x={LEFT - 8} y={y(max * k) + 4} textAnchor="end" fontSize="11" fill="var(--ink-3)">
              {k === 1 ? `${max} ms` : max * k}
            </text>
          </g>
        ))}
        <path
          d={segments.join('')}
          fill="none"
          stroke="var(--accent)"
          strokeWidth="2"
          strokeLinejoin="round"
          strokeLinecap="round"
        />
        {points.map(
          (p, i) =>
            p && (
              <rect
                key={p.at}
                x={LEFT + i * cell}
                y={PLOT + 6}
                width={Math.max(cell - 0.5, 1) + 0.5}
                height={RIBBON}
                fill={FILL[p.condition]}
              />
            ),
        )}
        <text x={LEFT} y={PLOT + RIBBON + 22} fontSize="11" fill="var(--ink-3)">
          {clock(from)}
        </text>
        <text x={W} y={PLOT + RIBBON + 22} textAnchor="end" fontSize="11" fill="var(--ink-3)">
          {clock(to)}
        </text>
        {hover !== undefined && at && (
          <>
            <path d={`M${x(hover)} 4V${PLOT + 6 + RIBBON}`} stroke="var(--ink-3)" strokeWidth="1" />
            {at.latency_ms != null && (
              <circle
                cx={x(hover)}
                cy={y(at.latency_ms)}
                r="4"
                fill="var(--accent)"
                stroke="var(--panel)"
                strokeWidth="2"
              />
            )}
          </>
        )}
      </svg>
      {hover !== undefined && at && (
        <div
          className="pointer-events-none absolute top-2 z-10 rounded-md border border-line bg-panel px-2.5 py-1.5 text-[13px] shadow-md"
          style={
            hover > steps / 2 ? { right: `${100 - (x(hover) / W) * 96}%` } : { left: `${(x(hover) / W) * 96 + 4}%` }
          }
        >
          <p className="font-medium tabular-nums">
            {at.latency_ms != null ? `${at.latency_ms} ms` : t(`c_${at.condition}`)}
          </p>
          <p className="text-ink-3 tabular-nums">
            {new Date(at.at).toLocaleTimeString(locale)}
            {at.latency_ms != null && ` · ${t(`c_${at.condition}`)}`}
          </p>
        </div>
      )}
    </div>
  )
}
