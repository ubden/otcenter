import { type KeyboardEvent, useState } from 'react'
import type { IoPoint } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { changes, curve, type Sample, type Stretch, stretches } from './trace'

const W = 1000
const H = 20

/** One terminal per line: its lamp now, and what it did in the last minutes. */
export function Rows({
  points,
  past,
  now,
  stale,
  dark = stale,
  only,
  nameOf,
  at,
  onAt,
  drawn,
}: {
  points: IoPoint[]
  past: Sample[]
  now: number
  /** The device no longer answers: nothing here is true any more. */
  stale: boolean
  /** Lights no lamp, because the values may be old. */
  dark?: boolean
  /** Shows only signals that changed. */
  only: boolean
  nameOf?: (address: string) => string | undefined
  /** Address that is being looked at, here or on the drawing. */
  at?: string
  onAt?: (address: string | undefined) => void
  /** The points are on a drawing as well: the arrow keys go through the rows to find them there. */
  drawn?: boolean
}) {
  const { t } = useI18n()
  const [last, setLast] = useState<string>()
  const rows = points
    .map((p) => ({ p, list: stretches(past, p.address, now) }))
    .filter((r) => !only || changes(r.list) > 0)
  if (!rows.length) return <p className="border-y border-line py-4 text-ink-2">{t('pins_quiet')}</p>
  const step = (e: KeyboardEvent<HTMLUListElement>) => {
    const row = (e.target as HTMLElement).closest('li')
    const next = e.key === 'ArrowDown' ? row?.nextElementSibling : e.key === 'ArrowUp' && row?.previousElementSibling
    if (!(next instanceof HTMLElement)) return
    e.preventDefault()
    next.focus()
  }
  // Tab reaches only the row that had the focus last, or a list would take dozens of steps.
  const entry = Math.max(
    0,
    rows.findIndex((r) => r.p.address === last),
  )
  return (
    <ul
      onKeyDown={drawn ? step : undefined}
      className={cx('divide-y divide-line border-y border-line transition-opacity duration-500', stale && 'opacity-45')}
    >
      {rows.map(({ p, list }, i) => (
        <Row
          key={p.address}
          point={p}
          list={list}
          dark={dark}
          name={nameOf?.(p.address)}
          active={p.address === at}
          onAt={onAt}
          onFocus={() => setLast(p.address)}
          tabIndex={drawn ? (i === entry ? 0 : -1) : undefined}
        />
      ))}
    </ul>
  )
}

function Row({
  point: p,
  list,
  dark,
  name,
  active,
  onAt,
  onFocus,
  tabIndex,
}: {
  point: IoPoint
  list: Stretch[]
  dark: boolean
  name?: string
  active: boolean
  onAt?: (address: string | undefined) => void
  onFocus: () => void
  tabIndex?: number
}) {
  const { t, locale } = useI18n()
  const on = !p.analog && p.value === 1
  const about = p.label || p.function || name
  const value =
    p.value == null
      ? '–'
      : p.analog
        ? [p.value.toLocaleString(locale), p.unit].filter(Boolean).join(' ')
        : p.value
          ? '1'
          : '0'
  const spoken = p.value == null ? t('pin_no_value') : p.analog ? value : t(p.value ? 'pin_on' : 'pin_off')
  return (
    <li
      className={cx(
        'grid h-7.5 grid-cols-[10px_minmax(4.5rem,auto)_minmax(0,1fr)_minmax(1.5rem,auto)] items-center gap-3 transition-colors',
        active && 'bg-ink/7',
      )}
      onPointerEnter={() => onAt?.(p.address)}
      onPointerLeave={() => onAt?.(undefined)}
      tabIndex={tabIndex}
      onFocus={() => {
        onFocus()
        onAt?.(p.address)
      }}
      onBlur={() => onAt?.(undefined)}
    >
      <span
        aria-hidden="true"
        className={cx(
          'size-2.5 rounded-full transition-[background-color,box-shadow] duration-150',
          on && !dark ? 'lamp-lit' : 'ring-1 ring-ink-3 ring-inset',
          p.analog && 'invisible',
        )}
      />
      <span className="flex items-baseline gap-2 whitespace-nowrap">
        <span className="font-mono text-[13px]">{p.address}</span>
        {about && (
          <span className="max-w-48 truncate text-[13px] text-ink-3" title={p.holder || undefined}>
            {about}
          </span>
        )}
        {p.forced && (
          <span className="rounded bg-warn-soft px-1.5 text-xs font-semibold text-warn">{t('pin_forced')}</span>
        )}
      </span>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        preserveAspectRatio="none"
        aria-hidden="true"
        className="h-4 w-full overflow-visible"
      >
        {p.analog ? (
          <path
            d={curve(list, W, H)}
            fill="none"
            stroke="var(--ink-2)"
            strokeWidth={1.5}
            vectorEffect="non-scaling-stroke"
          />
        ) : (
          list.map((s) => (
            <rect
              key={s.from}
              x={s.from * W}
              width={Math.max(1, (s.to - s.from) * W)}
              y={s.value ? 2 : H - 3}
              height={s.value ? H - 3 : 1}
              fill={s.value ? 'var(--ink-2)' : 'var(--line-strong)'}
            />
          ))
        )}
      </svg>
      <span className="text-right font-mono text-[13px] tabular-nums">
        <span aria-hidden="true">{value}</span>
        <span className="sr-only">{spoken}</span>
      </span>
    </li>
  )
}
